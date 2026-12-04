#![allow(unused_imports, unused_macros)]
use super::*;

impl RenderSessionHandle {
    /// The renderer's GPU memory report, or `None` while no device is attached.
    ///
    /// Diagnostics only. The renderer's report is cheap (a handful of atomics plus
    /// one allocator-report call), but a host must still bound it: the Linux host
    /// reads it at most once per second, never per frame.
    pub fn gpu_memory_report(&self) -> Option<GpuMemoryReport> {
        self.0
            .borrow()
            .runtime
            .renderer
            .as_ref()
            .map(cad_render_wgpu::Renderer::gpu_memory_report)
    }

    /// Install compressed texture source bytes for on-demand decode (ADR-0114
    /// P1b). The host builds this from the document's `cad-db` textures; the
    /// renderer never touches the database or the filesystem.
    pub fn set_texture_sources(&self, sources: Option<cad_render_wgpu::TextureSourceMap>) {
        let mut state = self.0.borrow_mut();
        state.runtime.texture_sources = sources.clone();
        if let Some(renderer) = state.runtime.renderer.as_mut() {
            renderer.set_texture_sources(sources);
        }
    }

    /// The renderer's texture/edge/cluster residency counters (ADR-0114 P0), or
    /// `None` while no device is attached.
    ///
    /// Diagnostics only: a cheap snapshot of counters the renderer already
    /// maintains, never a re-plan or a GPU query.
    pub fn residency_stats(&self) -> Option<cad_render_wgpu::RenderResidencyStats> {
        self.0
            .borrow()
            .runtime
            .renderer
            .as_ref()
            .map(cad_render_wgpu::Renderer::residency_stats)
    }

    /// The most recent GPU-memory refusal, for callers on the `CadResult` path.
    ///
    /// [`RenderSessionHandle::apply_ready_updates`] cannot widen
    /// [`cad_domain::CadError`], so a staging refusal is read here instead of
    /// being parsed out of the error message (see
    /// [`cad_render_wgpu::Renderer::gpu_budget_refusal`]).
    pub fn gpu_budget_refusal(&self) -> Option<GpuMemoryRefusal> {
        self.0
            .borrow()
            .runtime
            .renderer
            .as_ref()
            .and_then(cad_render_wgpu::Renderer::gpu_budget_refusal)
    }

    pub fn fail_device(&self, reason: impl Into<String>, lost: bool) {
        let mut state = self.0.borrow_mut();
        let preference = state.preference;
        state.runtime.fail(preference, reason.into(), lost);
    }

    pub fn render(
        &self,
        logical: [f64; 2],
        scale: f64,
    ) -> Result<Option<PresentedFrame>, RenderError> {
        let mut state = self.0.borrow_mut();
        state.observe_drawing();
        let view = state.view.clone();
        let view_revision = state.view_revision;
        // An active camera gesture pauses the progressive walk after one page;
        // a cursor-only frame then composites over the retained base instead of
        // advancing it. The settle pump clears the flag and invalidates the frame.
        let pause_after_page = state.navigation_pause_pending;
        if Self::preparation_current_state(&state) {
            // The CPU scene is current. Only render it as `CurrentScene` once the
            // GPU has actually committed that scene revision and its base; a
            // chunked `apply_ready_updates` upload may still be pending, and
            // rendering then would present the resident old scene (or a partially
            // uploaded one) under a `CurrentScene` label.
            let committed = match current_ready_scene(&state) {
                Some(scene) => state
                    .runtime
                    .scene_committed(scene.revision, scene.base_revision),
                None => false,
            };
            if committed {
                return state.runtime.render_if_dirty(
                    &view,
                    logical,
                    scale,
                    view_revision,
                    FrameCompleteness::CurrentScene,
                    pause_after_page,
                );
            }
        }
        // The strict gate is not met: newer transient overlay inputs (snap
        // hints, previews, sub-element highlight, grid extent) are still being
        // prepared. Present the **resident** scene — the whole thing, suffix
        // included — over the latest camera and label it honestly. A hovering or
        // previewing update must never truncate the overlay suffix it is updating:
        // that reverted the hover tint to an older set for one frame, which is the
        // entity flicker this path used to cause. The pointer cursor is not part of
        // these inputs (ADR 0028: renderer transient). Only a base that is not
        // resident is a strict wait (never a new/uncommitted base).
        if resident_scene_presentable(&state) {
            return state.runtime.render_if_dirty(
                &view,
                logical,
                scale,
                view_revision,
                FrameCompleteness::PendingOverlayInputs,
                pause_after_page,
            );
        }
        Ok(None)
    }

    pub fn lifecycle(&self) -> RenderLifecycle {
        self.0.borrow().runtime.lifecycle.clone()
    }
    pub fn diagnostic(&self) -> Option<String> {
        self.0.borrow().runtime.diagnostic()
    }
    /// Take the observation of the most recent **actual** renderer invocation.
    ///
    /// Delivered at most once per render sequence, so a host can never replay
    /// stale stats for a retained/reused or waiting frame. `None` when no new
    /// actual render happened since the previous take.
    pub fn take_render_stats_observation(&self) -> Option<RenderStatsObservation> {
        self.0.borrow_mut().runtime.take_render_observation()
    }
    /// Take the latest upload stage-timing observation (at most once per upload
    /// work unit). `None` when no new upload staged/committed since the last take.
    pub fn take_upload_timing_observation(&self) -> Option<UploadTimingObservation> {
        self.0.borrow_mut().runtime.take_upload_timing_observation()
    }
    /// The current device epoch (increments on every successful attach).
    pub fn device_epoch(&self) -> u64 {
        self.0.borrow().runtime.device_epoch()
    }
    /// Uploads started from scratch (host memory-policy trigger; not UI data).
    pub fn uploads_started(&self) -> u64 {
        self.0.borrow().runtime.uploads_started()
    }
    /// Committed CPU base payload releases (host memory-policy trigger).
    pub fn cpu_payload_releases(&self) -> u64 {
        self.0.borrow().runtime.cpu_payload_releases
    }
    pub fn frames_rendered(&self) -> u64 {
        self.0.borrow().runtime.frames_rendered
    }
    pub fn redraw_requests(&self) -> u64 {
        self.0.borrow().redraw_requests
    }
    pub fn note_redraw_request(&self) {
        self.0.borrow_mut().redraw_requests += 1;
    }
    pub fn request_redraw(&self, wake: &impl RenderWake) {
        let mut s = self.0.borrow_mut();
        s.redraw_requests += 1;
        if !s.stopped {
            drop(s);
            wake.request_redraw();
        }
    }
    pub fn wake_redraw(&self, wake: &impl RenderWake) {
        if !self.0.borrow().stopped {
            wake.request_redraw();
        }
    }
    pub fn schedule_preparation(&self, wake: &impl RenderWake) {
        if !self.0.borrow().stopped {
            wake.request_preparation();
        }
    }
    pub fn stop(&self) {
        let mut s = self.0.borrow_mut();
        s.stopped = true;
        #[cfg(not(target_arch = "wasm32"))]
        s.preparation.stop();
        s.runtime.detach();
    }
}
/// Compose a host-requested GPU budget policy with the renderer's own
/// environment policy.
///
/// The percentage and the refusal fraction are the host's; an explicit byte cap
/// the renderer already resolved from `YACR_GPU_BUDGET_MB` survives when the host
/// did not name one (`Some(0)` — the documented explicit "uncapped" — survives
/// too), because the renderer's precedence is
/// `explicit_bytes > percent_of_vram > estimate`. Nothing is converted to bytes
/// here; [`GpuBudgetConfig::resolve`] does that against the probed card.
pub(crate) fn compose_gpu_budget(
    base: GpuBudgetConfig,
    requested: GpuBudgetConfig,
) -> GpuBudgetConfig {
    GpuBudgetConfig {
        percent_of_vram: requested.percent_of_vram,
        explicit_bytes: requested.explicit_bytes.or(base.explicit_bytes),
        refuse_at: requested.refuse_at,
    }
}
