use super::pipeline_init::DevicePipelines;
use super::*;

impl Renderer {
    /// Initialize from a host-provided shared device/queue.
    ///
    /// The host owns the `Device`/`Queue` (from its windowing/UI runtime or a
    /// headless device) and hands them in; the renderer never creates or owns
    /// them.
    pub fn initialize_with_device(
        &mut self,
        device: wgpu::Device,
        queue: wgpu::Queue,
    ) -> CadResult<BackendCapabilities> {
        let caps = Self::caps_for(&device);
        // Resolve the host's requested MSAA count against what this adapter
        // guarantees/reports *before* any pipeline is created. A clamp is
        // labelled, never silent; the overlay/mask passes stay at 1×.
        self.targets.msaa_samples = msaa::effective_samples(
            self.targets.requested_msaa_samples,
            &self.targets.supported_msaa_samples,
        );
        self.targets.msaa_diagnostic = msaa::clamp_diagnostic(
            self.targets.requested_msaa_samples,
            self.targets.msaa_samples,
        );
        if let Some(diagnostic) = self.targets.msaa_diagnostic.as_deref() {
            eprintln!("[render] {diagnostic}");
            self.targets.last_msaa_diagnostic = Some(diagnostic.to_string());
        }
        // Choose the draw tier once per device from the device's own
        // backend/limits. Storage buffers in the vertex stage are core WebGPU but
        // absent on WebGL2, so this is capability-gated rather than assumed; a
        // host-provided device is never asked for a feature. A device that fails
        // the gate downgrades to the universal per-run path, labelled by
        // `render_tier()` / `FrameStats::tier`. The user's explicit opt-out wins
        // over the capability: no pulled copy is allocated at all.
        self.scene.render_tier = tier_for_policy(
            self.scene.gpu_storage_disabled,
            caps.storage_buffers,
            &device.limits(),
            self.scene.storage_support_override,
        );
        // The flags layout exists on every tier and is a precondition of the
        // pulled pipelines, so create it first and let the tier be finalised
        // before any pipeline picks a vertex layout from it.
        let flags_layout = Self::create_flags_layout(&device);
        self.pipelines.flags_layout = Some(flags_layout.clone());
        // The tier is accelerated only if its pulled resources can actually be
        // created. If they cannot, downgrade **here**, before the
        // line-instanced pipeline chooses its 56- vs 64-byte stride, so the
        // universal path is used consistently instead of drawing a placeholder
        // buffer through an accelerated pipeline (the tier must never stay
        // labelled Accelerated with a silently missing pulled path).
        let pulled_ready = self.create_pulled_resources(&device);
        self.scene.render_tier = finalize_tier(self.scene.render_tier, pulled_ready);
        let accelerated = self.scene.render_tier == RenderTier::Accelerated;
        let DevicePipelines {
            layout,
            line_pipeline,
            mesh_cluster_cull_pipeline,
            mesh_cluster_cull_layout,
            mesh_cluster_planes,
            line_instanced_pipeline,
            arc_pipeline,
            unit_quad_buffer,
            mesh_pipeline,
            mesh_pipeline_mirrored,
            mesh_pipeline_transparent,
            mesh_pipeline_mirrored_transparent,
            mesh_pipeline_merged,
            mesh_pipeline_merged_mirrored,
            mesh_pipeline_textured,
            mesh_pipeline_textured_mirrored,
            mesh_pipeline_textured_transparent,
            mesh_pipeline_textured_mirrored_transparent,
            image_pipeline,
            mesh_pbr_pipelines,
            mesh_pbr_uv_pipelines,
            mesh_pbr_flat_pipelines,
            pbr_texture_layout,
            pbr_identities,
            pbr_identity_bind_group,
            mask_pipeline,
            mask_frame_pipeline,
            image_texture_layout,
            image_sampler,
            mesh_sampler,
            ui_geometry,
            shadow_layout,
            shadow_depth_layout,
            shadow_depth_bind_group,
            shadow_sampler,
            shadow_dummy_texture,
            shadow_dummy_view,
            shadow_uniform,
            shadow_disabled_bind_group,
            shadow_slot_size,
            shadow_pipeline_batch,
            shadow_pipeline_merged,
        } = self.build_device_pipelines(&device, &queue, &flags_layout, accelerated);

        // A successful attachment establishes a new device generation. No
        // batch/attachment from the previous generation may survive, even if
        // the new target later has exactly the same dimensions.
        self.scene.batches.clear();
        self.scene.images.clear();
        self.scene.masks.clear();
        self.scene.mask_skips.clear();
        self.scene.image_textures.clear();
        // Mesh textures belong to the dropped device generation too; the host
        // re-uploads them on its next base change like every other GPU resource.
        self.scene.mesh_textures.clear();
        self.scene.mesh_texture_fallbacks.clear();
        // PBR residency is derived from the dropped batches too: keep the identity
        // textures (device-agnostic content) but retire the per-set bind groups and
        // the linear data textures, which belong to the old generation.
        self.pipelines.pbr_data_textures.clear();
        self.pipelines.pbr_bind_groups.clear();
        self.scene.instance_streams.clear();
        self.scene.arc_streams.clear();
        self.scene.mesh_chunks.clear();
        // The transient cursor is CPU-owned input, not scene state: keep it across
        // the device generation change and only drop/recreate its GPU buffer on the
        // next render (dirty forces the re-upload of the retained packed bytes).
        self.scene.cursor_transient_buffer = None;
        self.scene.cursor_transient_dirty = self.scene.cursor_transient.is_some();
        self.scene.pulled_lines = None;
        self.scene.pulled_mesh = None;
        self.invalidate_pulled_prefix();
        // A fresh device has no converted geometry yet; the pulled organisation
        // is decidable, not skipped for capacity.
        self.scene.pulled_state = if accelerated {
            PulledState::SkippedNoConvertedGeometry
        } else {
            PulledState::Unavailable
        };
        self.arena.uniforms = UniformArena::new(&device.limits());
        self.arena.frame_slots.clear();
        self.arena.image_slots.clear();
        self.targets.target = None;
        self.targets.target_view = None;
        self.targets.depth_view = None;
        self.targets.overlay_target = None;
        self.targets.overlay_view = None;
        self.targets.overlay_depth = None;
        self.targets.overlay_depth_view = None;
        self.targets.target_samples = 0;
        self.scene.base_end = 0;
        self.targets.target_size = (0, 0);
        // A fresh device generation has no resident base: drop derived state.
        self.drop_derived_base_state();
        self.gpu.device = Some(device);
        self.gpu.queue = Some(queue);
        // A fresh device generation re-probes VRAM exactly once, so the budget is a
        // share of *this* card rather than the previous device's (or no cap when the
        // new backend cannot be probed). See `Renderer::refresh_gpu_budget_from_probe`.
        self.gpu
            .gpu_vram
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .reset();
        self.refresh_gpu_budget_from_probe();
        self.pipelines.layout = Some(layout);
        self.pipelines.ui_geometry = ui_geometry;
        self.pipelines.line_pipeline = Some(line_pipeline);
        self.pipelines.mesh_cluster_cull_pipeline = mesh_cluster_cull_pipeline;
        self.pipelines.mesh_cluster_cull_layout = mesh_cluster_cull_layout;
        self.pipelines.mesh_cluster_planes_charge = mesh_cluster_planes
            .as_ref()
            .map(|buffer| self.gpu_charge(GpuMemoryCategory::Other, buffer.size()));
        self.pipelines.mesh_cluster_planes = mesh_cluster_planes;
        self.pipelines.line_instanced_pipeline = Some(line_instanced_pipeline);
        self.pipelines.arc_pipeline = Some(arc_pipeline);
        self.targets.unit_quad_charge =
            Some(self.gpu_charge(GpuMemoryCategory::Vertex, unit_quad_buffer.size()));
        self.pipelines.unit_quad_buffer = Some(unit_quad_buffer);
        self.pipelines.mesh_pipeline = Some(mesh_pipeline);
        self.pipelines.mesh_pipeline_mirrored = Some(mesh_pipeline_mirrored);
        self.pipelines.mesh_pipeline_transparent = Some(mesh_pipeline_transparent);
        self.pipelines.mesh_pipeline_mirrored_transparent =
            Some(mesh_pipeline_mirrored_transparent);
        self.pipelines.mesh_pipeline_merged = Some(mesh_pipeline_merged);
        self.pipelines.mesh_pipeline_merged_mirrored = Some(mesh_pipeline_merged_mirrored);
        self.pipelines.mesh_pipeline_textured = Some(mesh_pipeline_textured);
        self.pipelines.mesh_pipeline_textured_mirrored = Some(mesh_pipeline_textured_mirrored);
        self.pipelines.mesh_pipeline_textured_transparent =
            Some(mesh_pipeline_textured_transparent);
        self.pipelines.mesh_pipeline_textured_mirrored_transparent =
            Some(mesh_pipeline_textured_mirrored_transparent);
        self.install_pbr_resources(
            mesh_pbr_pipelines,
            mesh_pbr_uv_pipelines,
            mesh_pbr_flat_pipelines,
            pbr_texture_layout,
            pbr_identities,
            pbr_identity_bind_group,
        );
        self.pipelines.image_pipeline = Some(image_pipeline);
        self.pipelines.mask_pipeline = Some(mask_pipeline);
        self.pipelines.mask_frame_pipeline = Some(mask_frame_pipeline);
        self.pipelines.image_texture_layout = Some(image_texture_layout);
        self.pipelines.image_sampler = Some(image_sampler);
        self.pipelines.mesh_sampler = Some(mesh_sampler);
        // Cast-shadow resources (group 2). The 2048² map is lazy: a new device
        // starts with no map and the disabled 1x1 group only.
        let shadow_dummy_charge = self.gpu_charge(
            GpuMemoryCategory::DepthTarget,
            gpu_memory::texture_bytes(&shadow_dummy_texture),
        );
        let shadow_uniform_charge =
            self.gpu_charge(GpuMemoryCategory::Uniform, shadow_uniform.size());
        self.pipelines.shadow_layout = Some(shadow_layout);
        self.pipelines.shadow_depth_layout = Some(shadow_depth_layout);
        self.pipelines.shadow_depth_bind_group = Some(shadow_depth_bind_group);
        self.pipelines.shadow_sampler = Some(shadow_sampler);
        self.pipelines.shadow_dummy_texture = Some(shadow_dummy_texture);
        self.pipelines.shadow_dummy_view = Some(shadow_dummy_view);
        self.pipelines.shadow_uniform = Some(shadow_uniform);
        self.pipelines.shadow_disabled_bind_group = Some(shadow_disabled_bind_group);
        self.pipelines.shadow_slot_size = shadow_slot_size;
        self.pipelines.shadow_capacity = 1;
        self.pipelines.shadow_pipeline_batch = Some(shadow_pipeline_batch);
        self.pipelines.shadow_pipeline_merged = Some(shadow_pipeline_merged);
        self.pipelines.shadow_dummy_charge = Some(shadow_dummy_charge);
        self.pipelines.shadow_uniform_charge = Some(shadow_uniform_charge);
        self.pipelines.shadow_map = None;
        self.pipelines.shadow_map_view = None;
        self.pipelines.shadow_map_bind_group = None;
        self.pipelines.shadow_map_charge = None;
        self.gpu.active_backend = Some(caps.actual);
        self.state.device_generation += 1;
        // A new device generation invalidates any page-cost knowledge.
        self.reset_pacing();
        self.state.device_lost = false;
        // Selection flags: the group layout and a 1x1 table (grown on demand).
        self.pipelines.flags_layout = Some(flags_layout);
        self.state.flags_enabled = false;
        // A new device generation restarts the key space **and** retires the
        // retained entity-flag request: the old device's keys are gone and a
        // later request would otherwise re-tint on the rebuilt scene.
        self.reset_pick_keys_and_drop_request();
        let device_ref = self.gpu.device.as_ref().expect("device just set").clone();
        let queue_ref = self.gpu.queue.as_ref().expect("queue just set").clone();
        self.ensure_flags(&device_ref, &queue_ref, 1);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.targets.id_format = self
                .targets
                .id_format_override
                .unwrap_or_else(|| Self::probe_id_format(&device_ref));
            self.create_pick_pipelines(&device_ref);
        }
        Ok(caps)
    }

    /// Decide the id-target format from the device's own format features.
    ///
    /// `R32Uint` is preferred: the WebGPU spec's guaranteed features list it as a
    /// render attachment, and wgpu's GL backend advertises `COLOR_ATTACHMENT` for
    /// it too, so one 32-bit integer channel carries the whole key. A device that
    /// does not report it renderable falls back to the packed RGBA8 encoding,
    /// which every tier can render to. Pure decision, so it is unit-testable
    /// without a GPU.
    pub fn id_format_for_features(features: wgpu::Features) -> IdTargetFormat {
        let renderable = wgpu::TextureFormat::R32Uint
            .guaranteed_format_features(features)
            .allowed_usages
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT);
        if renderable {
            IdTargetFormat::R32Uint
        } else {
            IdTargetFormat::PackedRgba8
        }
    }

    pub(super) fn probe_id_format(device: &wgpu::Device) -> IdTargetFormat {
        Self::id_format_for_features(device.features())
    }

    /// The active device's enabled features, or `Features::empty()` before a
    /// device exists. Exposed so a caller can reproduce the id-target probe.
    pub fn device_features(&self) -> wgpu::Features {
        self.gpu
            .device
            .as_ref()
            .map_or(wgpu::Features::empty(), |device| device.features())
    }

    /// The active id-target format, or `None` before a device exists.
    pub fn id_target_format(&self) -> Option<IdTargetFormat> {
        self.gpu.device.as_ref().map(|_| self.targets.id_format)
    }

    /// Test hook: force the id-target format regardless of the adapter probe.
    ///
    /// Exists so the packed-RGBA8 fallback (the path a device without a
    /// renderable `R32Uint` takes) is exercised on hardware that has `R32Uint`.
    /// Takes effect on the next device initialization.
    pub fn set_id_format_override(&mut self, format: Option<IdTargetFormat>) {
        self.targets.id_format_override = format;
    }
}
