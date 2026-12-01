//! The native cast-shadow pass: one 2048² light-space depth map, built from the
//! accepted mesh batches/chunks, sampled by the visible mesh shaders.
//!
//! The pure light/box math lives in [`crate::plan::shadow`]. This module owns the
//! GPU resources (map, comparison sampler, per-object uniform buffer, depth-only
//! pipelines) and the per-frame planner/encoder. It is deliberately **native
//! wgpu only**: no wasm path reaches it (the host refuses `CAST ON` in
//! `dom-canvas`), and the accelerated pulled pipelines are bypassed while cast
//! shadows are live (see [`plan::resolve_use_pulled`]).
//!
//! With cast shadows off the visible mesh shaders bind the disabled group (a 1×1
//! dummy depth texture and `params.z == 0`), whose `shadow_factor` returns
//! exactly `1.0`; the rendered pixels are unchanged.

use super::render_plan::FramePlan;
use super::*;

impl Renderer {
    /// Enable or disable hard-edged cast shadows for the next frames.
    ///
    /// Per-frame state, like [`Self::set_sun`]: the next render either builds a
    /// shadow map and plans the 3D pass or binds the disabled group. A toggle
    /// restarts a finished progressive walk without dropping the plan, so the
    /// change is visible immediately instead of only after a camera move.
    pub fn set_cast_shadows(&mut self, enabled: bool) {
        if self.state.cast_shadows == enabled {
            return;
        }
        self.state.cast_shadows = enabled;
        if let Some(frame) = self.scene.progressive_frame.as_mut() {
            frame.cursor = 0;
            self.scene.preserve_color_on_restart = true;
        }
    }

    /// Whether the last requested cast-shadow flag is live.
    pub fn cast_shadows_enabled(&self) -> bool {
        self.state.cast_shadows
    }

    /// Build this page's cast-shadow plan, map and per-object uniform slots.
    ///
    /// `None` (and no GPU work) when cast shadows are off, the frame is not a 3D
    /// perspective, there is no document sun, or the accepted page has no mesh.
    pub(super) fn prepare_shadow_plan(
        &mut self,
        projection: FrameProjection,
        _opaque: &[usize],
        _transparent: &[usize],
        cull: &ChunkCull,
    ) -> Result<Option<ShadowPlan>, RenderError> {
        let is_3d = matches!(projection, FrameProjection::Perspective { .. });
        let sun = self.state.sun;
        if !self.state.cast_shadows || !is_3d || sun.is_none() {
            return Ok(None);
        }
        // The map covers **all** resident base geometry, not just this page's
        // accepted prefix: the progressive walk draws different pages of one
        // frame, and a per-page map would shadow later pages from a different
        // occluder set. Overlay batches are UI and never cast.
        let has_mesh = (0..self.scene.base_end).any(|index| self.batch_casts_shadow(index, cull));
        if !plan::shadow_pass_enabled(self.state.cast_shadows, is_3d, sun, has_mesh) {
            return Ok(None);
        }
        let Some(sun) = sun else {
            return Ok(None);
        };

        let mut batch_slots = vec![u32::MAX; self.scene.batches.len()];
        let mut chunk_slots = vec![u32::MAX; self.scene.mesh_chunks.len()];
        // `(slot, origin)`: the slot assignment plus the object origin whose
        // translation is folded into the shared light matrix.
        let mut objects: Vec<(u32, [f64; 3])> = Vec::new();
        let mut bounds: Option<WorldAabb> = None;
        for (index, batch) in self
            .scene
            .batches
            .iter()
            .enumerate()
            .take(self.scene.base_end)
        {
            if !batch.casts_shadow(cull) {
                continue;
            }
            if !batch.mesh_runs.is_empty() {
                for run in &batch.mesh_runs {
                    let chunk = run.chunk as usize;
                    if !cull.mesh_visible(chunk) || chunk_slots[chunk] != u32::MAX {
                        continue;
                    }
                    let Some(data) = self.scene.mesh_chunks.get(chunk) else {
                        continue;
                    };
                    let slot = objects.len() as u32 + 1;
                    chunk_slots[chunk] = slot;
                    objects.push((slot, data.origin));
                    bounds = plan::union_aabb(bounds, data.aabb);
                }
            } else if batch.vertices.is_some() && batch.indices.is_some() && batch.index_count > 0 {
                let slot = objects.len() as u32 + 1;
                batch_slots[index] = slot;
                objects.push((
                    slot,
                    [
                        f64::from(batch.origin[0]),
                        f64::from(batch.origin[1]),
                        f64::from(batch.origin[2]),
                    ],
                ));
                bounds = plan::union_aabb(bounds, batch.aabb);
            }
        }
        let Some(bounds) = bounds else {
            return Ok(None);
        };
        let Some(light_view_proj) = plan::shadow_light_matrix(bounds, sun) else {
            return Ok(None);
        };
        self.ensure_shadow_map()?;
        // Slot 0 is permanently the disabled uniform (`params.z == 0`, zero
        // matrix); object slots start at 1. This keeps the disabled bind group
        // neutral even after the buffer is recreated or cast shadows are turned
        // off, without a second uniform buffer.
        self.ensure_shadow_capacity(objects.len() + 1)?;
        if self.pipelines.shadow_map_view.is_none() || self.pipelines.shadow_uniform.is_none() {
            return Ok(None);
        }
        let Some(buffer) = self.pipelines.shadow_uniform.as_ref() else {
            return Ok(None);
        };
        let Some(queue) = self.gpu.queue.as_ref() else {
            return Ok(None);
        };
        let slot_size = self.pipelines.shadow_slot_size as usize;
        let mut bytes = vec![0u8; (objects.len() + 1) * slot_size];
        for (slot, origin) in &objects {
            let matrix = plan::shadow_object_matrix(&light_view_proj, *origin);
            let uniform = plan::shadow_uniform_bytes(&matrix, plan::SHADOW_TEXEL, true);
            let at = *slot as usize * slot_size;
            bytes[at..at + uniform.len()].copy_from_slice(&uniform);
        }
        queue.write_buffer(buffer, 0, &bytes);
        Ok(Some(ShadowPlan {
            batch_slots,
            chunk_slots,
        }))
    }

    /// The disabled/active group-2 binding for one frame.
    pub(super) fn shadow_frame<'a>(&'a self, plan: Option<&'a ShadowPlan>) -> ShadowFrame<'a> {
        let disabled = self
            .pipelines
            .shadow_disabled_bind_group
            .as_ref()
            .expect("shadow disabled bind group");
        let active = if plan.is_some() {
            self.pipelines
                .shadow_map_bind_group
                .as_ref()
                .expect("shadow map bind group")
        } else {
            disabled
        };
        ShadowFrame {
            plan,
            active,
            disabled,
            slot_size: self.pipelines.shadow_slot_size,
        }
    }

    /// Encode the depth-only pass into its own command buffer. It is submitted
    /// before the visible pass, so queue order makes the map visible to every
    /// shaded mesh draw in the same frame.
    pub(super) fn encode_shadow_pass(&self, frame: &FramePlan) -> Option<wgpu::CommandEncoder> {
        let plan = frame.shadow.as_ref()?;
        let device = self.gpu.device.as_ref()?;
        let view = self.pipelines.shadow_map_view.as_ref()?;
        let bind_group = self.pipelines.shadow_depth_bind_group.as_ref()?;
        let batch_pipeline = self.pipelines.shadow_pipeline_batch.as_ref()?;
        let merged_pipeline = self.pipelines.shadow_pipeline_merged.as_ref()?;
        let slot_size = self.pipelines.shadow_slot_size;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cad-shadow-encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cad-shadow-pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, bind_group, &[0]);
            for index in 0..self.scene.base_end {
                if let Some(slot) = plan.batch_slot(index) {
                    let batch = &self.scene.batches[index];
                    if let (Some(vertices), Some(indices)) =
                        (batch.vertices.as_ref(), batch.indices.as_ref())
                    {
                        pass.set_pipeline(batch_pipeline);
                        pass.set_bind_group(0, bind_group, &[slot * slot_size]);
                        pass.set_vertex_buffer(0, vertices.slice(..));
                        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..batch.index_count, 0, 0..1);
                    }
                }
                let batch = &self.scene.batches[index];
                for run in &batch.mesh_runs {
                    let chunk = run.chunk as usize;
                    let Some(slot) = plan.chunk_slot(chunk) else {
                        continue;
                    };
                    let Some(chunk_data) = self.scene.mesh_chunks.get(chunk) else {
                        continue;
                    };
                    pass.set_pipeline(merged_pipeline);
                    pass.set_bind_group(0, bind_group, &[slot * slot_size]);
                    pass.set_vertex_buffer(0, chunk_data.vertex_buffer.slice(..));
                    pass.set_index_buffer(
                        chunk_data.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    pass.draw_indexed(
                        run.index_offset..run.index_offset + run.index_count,
                        0,
                        0..1,
                    );
                }
            }
        }
        Some(encoder)
    }

    fn batch_casts_shadow(&self, index: usize, cull: &ChunkCull) -> bool {
        self.scene
            .batches
            .get(index)
            .is_some_and(|batch| batch.casts_shadow(cull))
    }

    /// Allocate the single 2048² `Depth32Float` map on first use.
    fn ensure_shadow_map(&mut self) -> Result<(), RenderError> {
        if self.pipelines.shadow_map.is_some() {
            return Ok(());
        }
        let Some(device) = self.gpu.device.as_ref() else {
            return Ok(());
        };
        let extent = wgpu::Extent3d {
            width: plan::SHADOW_MAP_SIZE,
            height: plan::SHADOW_MAP_SIZE,
            depth_or_array_layers: 1,
        };
        let requested = gpu_memory::texture_alloc_bytes(DEPTH_FORMAT, extent, 1, 1);
        self.try_admit_gpu_memory(&[(GpuMemoryCategory::DepthTarget, requested)])?;
        let texture = self.create_texture_checked(
            device,
            &wgpu::TextureDescriptor {
                label: Some("cad-shadow-map"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            GpuMemoryCategory::DepthTarget,
            requested,
        )?;
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            aspect: wgpu::TextureAspect::DepthOnly,
            ..Default::default()
        });
        let charge = self.gpu_charge(
            GpuMemoryCategory::DepthTarget,
            gpu_memory::texture_bytes(&texture),
        );
        self.pipelines.shadow_map = Some(texture);
        self.pipelines.shadow_map_view = Some(view);
        self.pipelines.shadow_map_charge = Some(charge);
        self.rebuild_shadow_map_bind_group();
        Ok(())
    }

    /// Grow the per-object shadow uniform buffer to hold `needed` slots.
    fn ensure_shadow_capacity(&mut self, needed: usize) -> Result<(), RenderError> {
        let needed = needed.max(1);
        if self.pipelines.shadow_uniform.is_some() && self.pipelines.shadow_capacity >= needed {
            return Ok(());
        }
        let Some(device) = self.gpu.device.as_ref() else {
            return Ok(());
        };
        let slot_size = self.pipelines.shadow_slot_size.max(16);
        let size = needed as u64 * u64::from(slot_size);
        self.try_admit_gpu_memory(&[(GpuMemoryCategory::Uniform, size)])?;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cad-shadow-uniforms"),
            size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let charge = self.gpu_charge(GpuMemoryCategory::Uniform, buffer.size());
        self.pipelines.shadow_uniform = Some(buffer);
        self.pipelines.shadow_capacity = needed;
        self.pipelines.shadow_uniform_charge = Some(charge);
        self.rebuild_shadow_disabled_bind_group();
        self.rebuild_shadow_map_bind_group();
        self.rebuild_shadow_depth_bind_group();
        Ok(())
    }

    fn rebuild_shadow_depth_bind_group(&mut self) {
        let (Some(layout), Some(uniform), Some(device)) = (
            self.pipelines.shadow_depth_layout.as_ref(),
            self.pipelines.shadow_uniform.as_ref(),
            self.gpu.device.as_ref(),
        ) else {
            self.pipelines.shadow_depth_bind_group = None;
            return;
        };
        self.pipelines.shadow_depth_bind_group =
            Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cad-shadow-depth-bind"),
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniform,
                        offset: 0,
                        size: wgpu::BufferSize::new(u64::from(plan::SHADOW_UNIFORM_BYTES)),
                    }),
                }],
            }));
    }

    fn rebuild_shadow_disabled_bind_group(&mut self) {
        let (Some(layout), Some(uniform), Some(view), Some(sampler), Some(device)) = (
            self.pipelines.shadow_layout.as_ref(),
            self.pipelines.shadow_uniform.as_ref(),
            self.pipelines.shadow_dummy_view.as_ref(),
            self.pipelines.shadow_sampler.as_ref(),
            self.gpu.device.as_ref(),
        ) else {
            self.pipelines.shadow_disabled_bind_group = None;
            return;
        };
        self.pipelines.shadow_disabled_bind_group =
            Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cad-shadow-disabled"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: uniform,
                            offset: 0,
                            size: wgpu::BufferSize::new(u64::from(plan::SHADOW_UNIFORM_BYTES)),
                        }),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            }));
    }

    fn rebuild_shadow_map_bind_group(&mut self) {
        let (Some(layout), Some(uniform), Some(view), Some(sampler), Some(device)) = (
            self.pipelines.shadow_layout.as_ref(),
            self.pipelines.shadow_uniform.as_ref(),
            self.pipelines.shadow_map_view.as_ref(),
            self.pipelines.shadow_sampler.as_ref(),
            self.gpu.device.as_ref(),
        ) else {
            self.pipelines.shadow_map_bind_group = None;
            return;
        };
        self.pipelines.shadow_map_bind_group =
            Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cad-shadow-map-bind"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: uniform,
                            offset: 0,
                            size: wgpu::BufferSize::new(u64::from(plan::SHADOW_UNIFORM_BYTES)),
                        }),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            }));
    }
}

impl GpuBatch {
    /// Whether this resident batch contributes triangles to the shadow map.
    ///
    /// Shadows follow the visible geometry: a converted mesh casts through its
    /// merged chunk runs (a culled chunk contributes nothing), a text glyph is
    /// skipped while the navigation LOD hides glyphs, and line/conic/image
    /// batches never cast.
    fn casts_shadow(&self, cull: &ChunkCull) -> bool {
        if self.topology != RenderTopology::Mesh {
            return false;
        }
        if cull.hide_text && self.text_glyph {
            return false;
        }
        if !self.mesh_runs.is_empty() {
            return self
                .mesh_runs
                .iter()
                .any(|run| cull.mesh_visible(run.chunk as usize));
        }
        self.vertices.is_some() && self.indices.is_some() && self.index_count > 0
    }
}
