#![allow(unused_imports, unused_macros)]
use super::*;

impl RenderSessionHandle {
    /// Poll asynchronous native preparation and publish only the latest input.
    pub fn poll_preparation(&self) -> CadResult<bool> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut state = self.0.borrow_mut();
            if state.stopped {
                return Ok(false);
            }
            state.observe_drawing();
            let now = Instant::now();
            state.settle_camera_if_due(now);
            state.settle_navigation_if_due(now);
            let input = preparation_input(&state);
            match state.preparation.update(input) {
                Ok(Some((token, controller))) => {
                    publish_controller(&mut state, controller, token);
                }
                Ok(None) => {}
                Err(error) => state.controller.diagnostic = Some(error.to_string()),
            }
            Ok(state.preparation.busy())
        }
        #[cfg(target_arch = "wasm32")]
        {
            Ok(false)
        }
    }

    pub fn incoming_document(&self) -> IncomingDocument {
        self.0.borrow().incoming.clone()
    }
    pub fn view_snapshot(&self) -> ViewSnapshot {
        self.0.borrow().view.clone()
    }
    pub fn camera(&self) -> Camera {
        self.0.borrow().view.camera
    }
    pub fn space(&self) -> SpaceSelection {
        self.0.borrow().view.space
    }
    pub fn view_mode(&self) -> ProjectionKind {
        self.0.borrow().view.mode
    }
    pub fn view_diagnostic(&self) -> Option<String> {
        let state = self.0.borrow();
        state
            .view_diagnostic
            .clone()
            .or_else(|| state.controller.diagnostic.clone())
            .or_else(|| state.runtime.diagnostic.clone())
            .or_else(|| {
                state
                    .controller
                    .ready
                    .as_ref()
                    .and_then(host_error::highlight_failure_message)
            })
            // Lowest priority: the sticky pulled-copy warning, so `cad_status.error`
            // can carry the `gpu.pulled.insufficient-vram` token (the React notice)
            // when no real failure exists. It never masks a real diagnostic.
            .or_else(|| state.runtime.gpu_warning())
    }
    pub fn scene_error(&self) -> Option<String> {
        let state = self.0.borrow();
        state
            .controller
            .diagnostic
            .clone()
            .or_else(|| state.runtime.diagnostic.clone())
    }
    pub fn set_view_diagnostic(&self, value: Option<String>) {
        self.0.borrow_mut().view_diagnostic = value;
    }
    pub fn set_runtime_diagnostic(&self, value: Option<String>) {
        self.0.borrow_mut().runtime.diagnostic = value;
    }
    pub fn fonts(&self) -> Option<Arc<FontEngine>> {
        self.0.borrow().fonts.clone()
    }
    pub fn overlays(&self) -> OverlayInputs {
        self.0.borrow().overlays.clone()
    }
    pub fn overlay_revision(&self) -> u64 {
        self.0.borrow().overlay_revision
    }
    pub fn cad_frame_dirty(&self) -> bool {
        self.0.borrow().runtime.dirty.dirty()
    }
    /// The scene revision baked into the **retained/presented texture**.
    ///
    /// `None` until a complete render has been presented (a progressive frame
    /// that is still pending has no single baked revision). This is bookkeeping
    /// the runtime already holds (`presented_revision`); it is exposed so a host
    /// can distinguish "the texture contains commit N" from "the scene reached
    /// commit N but the texture is older" without inventing state.
    pub fn rendered_revision(&self) -> Option<u64> {
        self.0.borrow().runtime.presented_revision
    }
    /// The scene revision the GPU has **committed** (the latest commit),
    /// regardless of whether it has been rendered into a texture yet.
    pub fn committed_revision(&self) -> Option<u64> {
        self.0.borrow().runtime.committed_revision()
    }
    pub fn current_drawing_presented(&self) -> bool {
        let mut state = self.0.borrow_mut();
        state.observe_drawing();
        if !Self::preparation_current_state(&state) {
            return false;
        }
        state.runtime.presented_revision.is_some_and(|revision| {
            state
                .controller
                .ready
                .as_ref()
                .is_some_and(|scene| scene.revision == revision)
        }) && !state.runtime.uploading()
    }
    pub(crate) fn preparation_current_state(state: &State) -> bool {
        current_ready_scene(state).is_some()
    }
    pub fn preparation_current(&self) -> bool {
        let mut state = self.0.borrow_mut();
        state.observe_drawing();
        current_ready_scene(&state).is_some()
    }
    pub fn input_revision(&self) -> u64 {
        self.0.borrow().input_revision
    }
    /// Monotonic revision of the authoritative view (camera/space). Advances only
    /// on an actual view change; presented frames are tagged with it.
    pub fn view_revision(&self) -> u64 {
        self.0.borrow().view_revision
    }
    /// Whether a camera-only (pan/zoom/rotate) reference-grid refresh is deferred
    /// until the navigation settles. Honest: it is `true` only while the current
    /// bounds have **not** been re-prepared yet, and it clears exactly when the
    /// content revision advances (settle commit, or any immediate input).
    pub fn grid_refresh_pending(&self) -> bool {
        self.0.borrow().grid_refresh_pending
    }
    /// Human-readable companion for [`Self::grid_refresh_pending`]; never a fake
    /// final-commit claim.
    pub fn grid_refresh_diagnostic(&self) -> &'static str {
        grid_refresh_label(self.grid_refresh_pending())
    }
    /// The camera-settle timeout currently in force.
    pub fn grid_settle_timeout(&self) -> Duration {
        self.0.borrow().settle_timeout
    }
    /// Test hook: set the camera-settle timeout. `Duration::ZERO` disables the
    /// deferral (today's immediate behaviour) and flushes any pending refresh on
    /// the next pump.
    pub fn set_grid_settle_timeout(&self, timeout: Duration) {
        self.0.borrow_mut().settle_timeout = timeout;
    }
    /// Whether the progressive walk is paused for an active camera gesture.
    /// Honest: it is `true` only between a camera change and the navigation
    /// settle; a non-camera input or the settle clears it.
    pub fn navigation_pause_pending(&self) -> bool {
        self.0.borrow().navigation_pause_pending
    }
    /// The navigation-pause timeout currently in force.
    pub fn navigation_settle_timeout(&self) -> Duration {
        self.0.borrow().navigation_settle_timeout
    }
    /// Test hook: set the navigation-pause timeout. `Duration::ZERO` disables the
    /// pause (immediate continuation) and is the kill-switch.
    pub fn set_navigation_settle_timeout(&self, timeout: Duration) {
        self.0.borrow_mut().navigation_settle_timeout = timeout;
    }
    /// Cumulative overlay-suffix commits (uploads or truncations) the runtime has
    /// performed. A camera-only navigation step must not advance this: it is the
    /// cheap churn signal for the "camera never invalidates the scene" contract.
    pub fn overlay_suffix_commits(&self) -> u64 {
        self.0.borrow().runtime.overlay_suffix_commits()
    }
    pub fn current_prepared_scene(&self) -> Option<controller::PreparedScene> {
        let mut state = self.0.borrow_mut();
        state.observe_drawing();
        current_ready_scene(&state).cloned()
    }
    pub fn active_backend(&self) -> Option<ActiveBackend> {
        self.0
            .borrow()
            .runtime
            .caps
            .as_ref()
            .map(|caps| caps.actual)
    }
    pub fn capabilities(&self) -> Option<(ActiveBackend, bool, u32)> {
        self.0
            .borrow()
            .runtime
            .caps
            .as_ref()
            .map(|caps| (caps.actual, caps.compute, caps.max_texture_dimension))
    }
    pub fn backend_label(&self) -> Option<String> {
        self.0
            .borrow()
            .runtime
            .caps
            .as_ref()
            .map(|caps| caps.api.into())
    }
    pub fn preparation_busy(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.0.borrow().preparation.busy()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }
    pub fn drawing_progress(&self) -> Option<(usize, usize)> {
        self.0.borrow().runtime.drawing_progress()
    }
    pub fn uploading(&self) -> bool {
        self.0.borrow().runtime.uploading()
    }
    pub fn drawing_pages(&self) -> bool {
        self.0.borrow().runtime.drawing_pages()
    }
    pub fn preference(&self) -> BackendPreference {
        self.0.borrow().preference
    }
    pub fn backend_outcome(&self) -> Option<BackendOutcome> {
        self.0.borrow().runtime.outcome.clone()
    }
    pub fn controller_ready(&self) -> Option<controller::PreparedScene> {
        self.0.borrow().controller.ready.clone()
    }
    pub fn set_overlay_visibility(&self, visibility: OverlayVisibility) -> bool {
        let mut overlays = self.overlays();
        if overlays.visibility == visibility {
            return false;
        }
        overlays.visibility = visibility;
        self.set_overlays(overlays)
    }
    pub fn overlay_visibility(&self) -> OverlayVisibility {
        self.0.borrow().overlays.visibility
    }
    pub fn set_selection(&self, selection: SelectionSet) -> bool {
        let mut overlays = self.overlays();
        if overlays.selection == selection {
            return false;
        }
        overlays.selection = selection;
        self.set_overlays(overlays)
    }
    pub fn selection(&self) -> SelectionSet {
        self.0.borrow().overlays.selection.clone()
    }
    pub fn set_measurement_preview(&self, preview: Option<MeasurementPreview>) -> bool {
        let mut overlays = self.overlays();
        if overlays.measurement == preview {
            return false;
        }
        overlays.measurement = preview;
        self.set_overlays(overlays)
    }
    pub fn set_snap_hints(&self, hints: Vec<SnapHint>) -> bool {
        let mut overlays = self.overlays();
        if overlays.snap_hints_input == hints {
            return false;
        }
        overlays.snap_hints_input = hints;
        self.set_overlays(overlays)
    }
    pub fn snap_hints(&self) -> Vec<SnapHint> {
        self.0.borrow().overlays.snap_hints_input.clone()
    }
    pub fn set_draw_preview(&self, preview: Option<cad_app::DrawPreview>) -> bool {
        let mut overlays = self.overlays();
        if overlays.draw_preview == preview {
            return false;
        }
        overlays.draw_preview = preview;
        self.set_overlays(overlays)
    }
    pub fn draw_preview(&self) -> Option<cad_app::DrawPreview> {
        self.0.borrow().overlays.draw_preview.clone()
    }
    pub fn set_viewport_bounds(&self, bounds: Option<(Point3, Point3)>) {
        let mut overlays = self.overlays();
        if overlays.viewport_bounds == bounds {
            return;
        }
        overlays.viewport_bounds = bounds;
        self.set_overlays(overlays);
    }

    pub fn attach_device(&self, device: wgpu::Device, queue: wgpu::Queue) -> Result<(), String> {
        self.attach_device_with_gpu_time(
            device,
            queue,
            cad_render_wgpu::gpu_time::GpuTimeConfig::disabled(),
        )
    }

    /// [`RenderSessionHandle::attach_device`] with the measurement-only GPU
    /// frame-time opt-in (ADR 0013 class 1). The config is threaded to the
    /// renderer through [`CadRenderRuntime::attach_with_gpu_time`]; the engine
    /// never reads the environment.
    pub fn attach_device_with_gpu_time(
        &self,
        device: wgpu::Device,
        queue: wgpu::Queue,
        gpu_time: cad_render_wgpu::gpu_time::GpuTimeConfig,
    ) -> Result<(), String> {
        let mut state = self.0.borrow_mut();
        let preference = state.preference;
        let msaa_samples = state.msaa_samples;
        let msaa_supported_samples = state.msaa_supported_samples.clone();
        let gpu_storage_enabled = state.gpu_storage_enabled;
        state.runtime.attach_with_gpu_time(
            device,
            queue,
            preference,
            gpu_time,
            AttachPolicies {
                msaa_samples,
                msaa_supported_samples,
                gpu_storage_enabled,
            },
        );
        // A device attach constructs a fresh renderer, so the host's policy (if
        // any) is re-applied here instead of being dropped with the old device.
        if let Some(config) = state.gpu_budget_config {
            if let Some(renderer) = state.runtime.renderer.as_mut() {
                let installed = compose_gpu_budget(renderer.gpu_budget_config(), config);
                renderer.set_gpu_budget_config(installed);
                state.gpu_budget_config = Some(installed);
            }
        }
        match &state.runtime.lifecycle {
            RenderLifecycle::Ready { .. } => Ok(()),
            RenderLifecycle::Failed { reason } | RenderLifecycle::Lost { reason } => {
                Err(reason.clone())
            }
            RenderLifecycle::Detached => {
                Err("renderer remained detached after device attach".into())
            }
        }
    }

    pub fn detach_device(&self) {
        self.0.borrow_mut().runtime.detach();
    }

    /// The GPU memory budget policy behind the next/current staging request.
    ///
    /// With a device attached this is the renderer's own policy (the percentage
    /// resolved against the probed device-local VRAM **by the renderer**); before
    /// an attach it is the policy the next attach will install, or
    /// [`GpuBudgetConfig::default`] when the host never set one.
    pub fn gpu_budget_config(&self) -> GpuBudgetConfig {
        let state = self.0.borrow();
        state
            .runtime
            .renderer
            .as_ref()
            .map(cad_render_wgpu::Renderer::gpu_budget_config)
            .or(state.gpu_budget_config)
            .unwrap_or_default()
    }

    /// Replace the GPU memory budget policy, now and after every device attach.
    ///
    /// The percentage and refusal fraction are taken as requested; an explicit
    /// byte cap already chosen by the renderer's environment
    /// (`YACR_GPU_BUDGET_MB`) is preserved when `config.explicit_bytes` is `None`,
    /// because [`cad_render_wgpu::GpuBudgetConfig::resolve`] documents
    /// `explicit_bytes > percent_of_vram > estimate`. No byte arithmetic happens
    /// here — the renderer resolves the policy against the card.
    pub fn set_gpu_budget_config(&self, config: GpuBudgetConfig) -> bool {
        let mut state = self.0.borrow_mut();
        let installed = match state.runtime.renderer.as_mut() {
            Some(renderer) => {
                let installed = compose_gpu_budget(renderer.gpu_budget_config(), config);
                renderer.set_gpu_budget_config(installed);
                installed
            }
            None => config,
        };
        state.gpu_budget_config = Some(installed);
        true
    }

    /// Set only [`GpuBudgetConfig::percent_of_vram`], preserving any explicit byte
    /// cap and the refusal fraction.
    ///
    /// This is the host-facing shape (the Options dialog's GPU-memory budget): the
    /// host names a share of the card, never a byte count.
    pub fn set_gpu_budget_percent(&self, percent: u8) -> bool {
        let mut config = self.gpu_budget_config();
        config.percent_of_vram = percent;
        self.set_gpu_budget_config(config)
    }
}
