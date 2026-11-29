use super::*;

impl Renderer {
    /// Reset derived GPU resources after a device loss.
    ///
    /// The old device cannot be reused, so this only tears state down and marks
    /// the renderer as lost. The host must call [`Renderer::initialize_with_device`]
    /// and re-upload the scene; batches are *not* silently recreated here.
    pub fn rebuild_device(&mut self, _target: &RenderTarget) -> CadResult<()> {
        self.pipelines.line_pipeline = None;
        self.pipelines.line_instanced_pipeline = None;
        self.pipelines.arc_pipeline = None;
        self.pipelines.unit_quad_buffer = None;
        self.pipelines.ui_geometry = None;
        self.pipelines.mesh_pipeline = None;
        self.pipelines.mesh_pipeline_mirrored = None;
        self.pipelines.mesh_pipeline_transparent = None;
        self.pipelines.mesh_pipeline_mirrored_transparent = None;
        self.pipelines.mesh_pipeline_merged = None;
        self.pipelines.mesh_pipeline_merged_mirrored = None;
        self.pipelines.mesh_pipeline_textured = None;
        self.pipelines.mesh_pipeline_textured_mirrored = None;
        self.pipelines.mesh_pipeline_textured_transparent = None;
        self.pipelines.mesh_pipeline_textured_mirrored_transparent = None;
        self.pipelines.image_pipeline = None;
        self.pipelines.image_texture_layout = None;
        self.pipelines.image_sampler = None;
        self.pipelines.mesh_sampler = None;
        self.pipelines.layout = None;
        self.targets.target = None;
        self.targets.target_view = None;
        self.targets.depth_view = None;
        self.targets.overlay_target = None;
        self.targets.overlay_view = None;
        self.targets.overlay_depth = None;
        self.targets.overlay_depth_view = None;
        self.targets.target_samples = 0;
        self.scene.base_end = 0;
        self.scene.batches.clear();
        self.scene.images.clear();
        self.scene.image_textures.clear();
        self.scene.mesh_textures.clear();
        self.scene.mesh_texture_fallbacks.clear();
        // Drop only the transient cursor's device buffer; the CPU cursor/packed
        // bytes survive and are re-uploaded after the host re-initializes.
        self.scene.cursor_transient_buffer = None;
        self.scene.cursor_transient_dirty = self.scene.cursor_transient.is_some();
        self.arena.uniforms.reset();
        self.arena.frame_slots.clear();
        self.arena.image_slots.clear();
        self.scene.lineweight_not_drawn.clear();
        self.gpu.device = None;
        self.gpu.queue = None;
        self.gpu.active_backend = None;
        // The VRAM answer belonged to the dropped device generation: forget it and
        // fall back to the explicit/estimate policy until a new device is attached.
        self.gpu
            .gpu_vram
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .reset();
        self.refresh_gpu_budget_from_probe();
        // Measurement resources belong to the dropped device generation.
        self.gpu.gpu_time = None;
        self.gpu.gpu_time_state = gpu_time::GpuTimeState::Disabled;
        self.state.device_lost = true;
        self.drop_derived_base_state();
        self.scene.instance_streams.clear();
        self.scene.arc_streams.clear();
        self.scene.mesh_chunks.clear();
        self.targets.pick_target = None;
        self.targets.pick_view = None;
        self.targets.pick_depth_view = None;
        self.targets.pick_size = (0, 0);
        self.pipelines.pick_line_pipeline = None;
        self.pipelines.pick_line_instanced_pipeline = None;
        self.pipelines.pick_mesh_pipeline = None;
        self.pipelines.pick_mesh_pipeline_mirrored = None;
        self.pipelines.pick_mesh_merged_pipeline = None;
        self.pipelines.pick_mesh_merged_pipeline_mirrored = None;
        self.pipelines.pick_image_pipeline = None;
        self.pipelines.flags_layout = None;
        self.targets.flags_texture = None;
        self.targets.flags_view = None;
        self.targets.flags_bind_group = None;
        self.targets.flags_ctl_buffer = None;
        self.scene.pulled_lines = None;
        self.scene.pulled_mesh = None;
        self.pipelines.pulled_camera_bind_group = None;
        self.invalidate_pulled_prefix();
        // The pulled organisation is gone with the device: report it as
        // unavailable rather than leaving a stale `Active`.
        self.scene.pulled_state = PulledState::Unavailable;
        self.pipelines.line_pulled_pipeline = None;
        self.pipelines.mesh_pulled_pipeline = None;
        self.pipelines.mesh_pulled_mirrored_pipeline = None;
        self.state.last_projection = None;
        self.state.last_camera_position = None;
        // The device's resources are gone, so their charges go with them (cluster
        // owned charges released themselves when their clusters were cleared).
        self.clear_standalone_charges();
        // A device rebuild is a new device generation: retire the request too.
        self.reset_pick_keys_and_drop_request();
        Err(CadError::GpuFailure(
            "device rebuild requires a new shared device from the host".into(),
        ))
    }

    pub fn switch_backend(&mut self, preference: BackendPreference) -> CadResult<()> {
        self.preference = preference;
        self.clear_batches();
        Ok(())
    }

    /// Mark the device as lost after the host's device-lost callback fires.
    ///
    /// The renderer cannot own the lost callback itself because the device is
    /// shared with the host. The host calls this when wgpu reports
    /// `DeviceLostReason`, or when a backend/surface failure is observed. All
    /// derived GPU resources are dropped; the host must re-initialize and
    /// re-upload the scene. Batches are never silently recreated.
    pub fn note_device_lost(&mut self, detail: impl Into<String>) -> RenderError {
        let detail = detail.into();
        self.pipelines.line_pipeline = None;
        self.pipelines.line_instanced_pipeline = None;
        self.pipelines.arc_pipeline = None;
        self.pipelines.unit_quad_buffer = None;
        self.pipelines.ui_geometry = None;
        self.pipelines.mesh_pipeline = None;
        self.pipelines.mesh_pipeline_mirrored = None;
        self.pipelines.mesh_pipeline_transparent = None;
        self.pipelines.mesh_pipeline_mirrored_transparent = None;
        self.pipelines.mesh_pipeline_merged = None;
        self.pipelines.mesh_pipeline_merged_mirrored = None;
        self.pipelines.mesh_pipeline_textured = None;
        self.pipelines.mesh_pipeline_textured_mirrored = None;
        self.pipelines.mesh_pipeline_textured_transparent = None;
        self.pipelines.mesh_pipeline_textured_mirrored_transparent = None;
        self.pipelines.image_pipeline = None;
        self.pipelines.image_texture_layout = None;
        self.pipelines.image_sampler = None;
        self.pipelines.mesh_sampler = None;
        self.pipelines.layout = None;
        self.targets.target = None;
        self.targets.target_view = None;
        self.targets.depth_view = None;
        self.targets.overlay_target = None;
        self.targets.overlay_view = None;
        self.targets.overlay_depth = None;
        self.targets.overlay_depth_view = None;
        self.targets.target_samples = 0;
        self.scene.base_end = 0;
        self.scene.batches.clear();
        self.scene.images.clear();
        self.scene.image_textures.clear();
        self.scene.mesh_textures.clear();
        self.scene.mesh_texture_fallbacks.clear();
        // The transient cursor survives a device loss as CPU input; only its
        // buffer belonged to the lost device.
        self.scene.cursor_transient_buffer = None;
        self.scene.cursor_transient_dirty = self.scene.cursor_transient.is_some();
        self.arena.uniforms.reset();
        self.arena.frame_slots.clear();
        self.arena.image_slots.clear();
        self.scene.lineweight_not_drawn.clear();
        self.gpu.active_backend = None;
        self.state.device_lost = true;
        self.drop_derived_base_state();
        self.scene.instance_streams.clear();
        self.scene.arc_streams.clear();
        self.scene.mesh_chunks.clear();
        self.targets.pick_target = None;
        self.targets.pick_view = None;
        self.targets.pick_depth_view = None;
        self.targets.pick_size = (0, 0);
        self.pipelines.flags_layout = None;
        self.targets.flags_texture = None;
        self.targets.flags_view = None;
        self.targets.flags_bind_group = None;
        self.targets.flags_ctl_buffer = None;
        self.state.last_projection = None;
        self.state.last_camera_position = None;
        // Everything the lost device held is gone: release the standalone charges
        // (cluster owned charges went with their clusters above).
        self.clear_standalone_charges();
        // Device loss is a new device generation: the key space and the retained
        // entity-flag request are both retired with the old device.
        self.reset_pick_keys_and_drop_request();
        // The resident scene is gone with the device; drop its cost knowledge too.
        self.reset_pacing();
        // Derived GPU resources are torn down by the loss; the pulled organisation
        // is no longer active. Reported so a reader never sees a stale `Active`.
        self.scene.pulled_state = PulledState::Unavailable;
        self.state.last_device_lost = Some(detail.clone());
        RenderError::DeviceLost(detail)
    }
}
