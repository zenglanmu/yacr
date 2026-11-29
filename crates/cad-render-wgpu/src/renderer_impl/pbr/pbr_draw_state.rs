#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// The pipeline, group-2 bind group and vertex-layout variant a PBR batch
    /// draws with, plus the fallback report for declared-but-unresolved channels.
    ///
    /// A channel whose key is not resident is drawn with its **identity** texture
    /// (channel disabled) and named in `fallbacks` — never with a placeholder
    /// image. A normal map additionally requires a CPU-generated tangent frame; if
    /// the material declared one the pack step records
    /// `render.pbr.tangent_unavailable`, and the shader disables that channel.
    pub(crate) fn pbr_draw_state<'a>(
        &'a self,
        batch: &GpuBatch,
        transparent: bool,
        fallbacks: &mut Vec<ResourceKey>,
    ) -> Option<(
        &'a wgpu::RenderPipeline,
        &'a wgpu::BindGroup,
        PbrVertexLayout,
    )> {
        let pbr = batch.pbr.as_ref()?;
        let layout = PbrVertexLayout::of(batch.uvs.is_some(), batch.has_tangents);
        let pipeline = self.pbr_mesh_pipeline(batch.mirrored, transparent, layout)?;
        let mut resolve = |key: Option<&ResourceKey>, resident: &dyn Fn(&ResourceKey) -> bool| {
            if let Some(key) = key {
                if !resident(key) && !fallbacks.contains(key) {
                    fallbacks.push(key.clone());
                }
            }
        };
        let colour_resident = |key: &ResourceKey| self.scene.mesh_textures.contains_key(key);
        let data_resident = |key: &ResourceKey| self.pipelines.pbr_data_textures.contains_key(key);
        resolve(batch.texture.as_ref(), &colour_resident);
        resolve(pbr.metallic_roughness.as_ref(), &data_resident);
        resolve(pbr.emissive_texture.as_ref(), &colour_resident);
        resolve(pbr.occlusion.as_ref(), &data_resident);
        if layout == PbrVertexLayout::Full {
            resolve(pbr.normal.as_ref(), &data_resident);
        }
        let set = PbrTextureSet::of(batch);
        let bind_group = self
            .pipelines
            .pbr_bind_groups
            .get(&set)
            .or(self.pipelines.pbr_identity_bind_group.as_ref())?;
        Some((pipeline, bind_group, layout))
    }

    /// This frame's per-batch uniform: the frame-constant light and camera
    /// position come from the renderer (`last_light`/`last_camera_position`, set at
    /// the top of the frame), so the draw loop passes only the batch's own values.
    ///
    /// `ibl_enabled` is renderer-level frame state (ADR-0044), not per batch: it
    /// rides the shared uniform and needs no pipeline change, so toggling it
    /// only affects the next frame's uniform data.
    pub(crate) fn batch_uniform(
        &self,
        batch: &GpuBatch,
        matrix: &[f32; 16],
        tint: [f32; 4],
        key_flags: [u32; 4],
    ) -> [u8; UNIFORM_STRUCT_BYTES as usize] {
        batch_uniform(
            batch,
            matrix,
            tint,
            key_flags,
            self.state.last_light,
            self.state.last_camera_position.unwrap_or([0.0; 3]),
            self.state.ibl_enabled,
            self.fog_words(),
        )
    }

    /// Enable or disable the procedural analytic IBL in the PBR channel
    /// (ADR-0044).
    ///
    /// This only stores the flag: the value travels as per-frame uniform data
    /// (`Camera.pbr_eye.w`), so the next frame picks it up without a pipeline
    /// rebuild, a plan invalidation or a re-upload. `false` restores the legacy
    /// `AMBIENT` floor exactly.
    ///
    /// Storing the flag is not enough on its own: once a progressive walk has
    /// completed it keeps `cursor == ordered.len()`, and the frame key
    /// (`frame_key`) deliberately excludes the IBL flag (it is not a
    /// camera/attachment change). The next render with an unchanged key would
    /// then accept no page, draw nothing into the retained colour target and
    /// present the **pre-toggle** shading — the toggle was invisible after the
    /// first settled frame. The geometry and camera are unchanged, so this
    /// restarts the walk at cursor 0 over the loaded colour (clear depth only),
    /// exactly like a selection-flag toggle (`set_selection_flags_enabled`),
    /// instead of dropping the plan (which would clear the background) or doing a
    /// full scene rebuild.
    /// SketchUp "Shadows": use `sun` (a unit vector toward the sun) instead of
    /// the camera-relative key light for the next frames. `None` restores the
    /// camera key light.
    ///
    /// Per-frame uniform data only; the frame light the id pass reuses is the
    /// same value. A non-finite vector is refused (the previous light stays).
    pub fn set_sun(&mut self, sun: Option<[f32; 3]>) {
        let sun = sun.and_then(|sun| {
            let length = sun[0].hypot(sun[1]).hypot(sun[2]);
            (length.is_finite() && length > 1e-9)
                .then(|| [sun[0] / length, sun[1] / length, sun[2] / length])
        });
        if self.state.sun == sun {
            return;
        }
        self.state.sun = sun;
        // A shading change is uniform data, but a progressive frame mid-walk
        // would keep the old light in its retained colour half.
        if let Some(frame) = self.scene.progressive_frame.as_mut() {
            frame.cursor = 0;
            self.scene.preserve_color_on_restart = true;
        }
    }

    /// The frame's distance fog, or `None` to draw unfogged geometry.
    pub fn set_fog(&mut self, fog: Option<FrameFog>) {
        if self.state.fog == fog {
            return;
        }
        self.state.fog = fog;
        if let Some(frame) = self.scene.progressive_frame.as_mut() {
            frame.cursor = 0;
            self.scene.preserve_color_on_restart = true;
        }
    }

    /// The shared uniform's fog words for this frame.
    pub(crate) fn fog_words(&self) -> [f32; 8] {
        self.state.fog.map_or([0.0; 8], FrameFog::words)
    }

    /// The shared uniform for one stream/chunk draw: opaque white tint, zero
    /// key, and the frame's fog words plus the eye in that stream's fixed-point
    /// space (the stream origin is already folded into `matrix`).
    pub(crate) fn stream_uniform(
        &self,
        matrix: &[f32; 16],
        key_flags: [u32; 4],
        light: [f32; 4],
        origin: [f64; 3],
    ) -> [u8; UNIFORM_STRUCT_BYTES as usize] {
        uniform_bytes_fog(
            matrix,
            [1.0; 4],
            key_flags,
            light,
            self.fog_words(),
            self.eye_local(origin),
        )
    }

    /// The eye position in one stream's fixed-point space (the fog distance
    /// reference; the stream's origin is already folded into its matrix).
    pub(super) fn eye_local(&self, origin: [f64; 3]) -> [f32; 3] {
        let eye = self.state.last_camera_position.unwrap_or([0.0; 3]);
        [
            eye[0] - origin[0] as f32,
            eye[1] - origin[1] as f32,
            eye[2] - origin[2] as f32,
        ]
    }

    pub fn set_ibl_enabled(&mut self, enabled: bool) {
        if self.state.ibl_enabled == enabled {
            return;
        }
        self.state.ibl_enabled = enabled;
        if let Some(frame) = self.scene.progressive_frame.as_mut() {
            frame.cursor = 0;
            self.scene.preserve_color_on_restart = true;
        }
    }
}
