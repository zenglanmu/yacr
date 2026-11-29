use super::*;

impl Renderer {
    /// Opt-in bounded multipass accumulation. Opaque/transparent global order
    /// is preserved across pages, with color/depth retained between submissions.
    pub fn set_progressive_rendering(&mut self, enabled: bool) {
        self.scene.progressive = enabled;
        self.scene.progressive_frame = None;
        self.scene.preserve_color_on_restart = false;
    }

    /// Navigation-time display LOD: hide text-glyph geometry while the camera is
    /// moving. Returns whether the mode changed.
    ///
    /// A mode change drops the retained progressive plan and forbids a
    /// preserve-colour restart, so the settled frame cannot keep the text-free
    /// colour: the next frame clears and redraws with the new mode. Display only:
    /// the pick path plans with the identity (`all_visible`) cull whose
    /// `hide_text` is false, so hidden text remains pickable.
    pub fn set_navigation_lod(&mut self, hide_text: bool) -> bool {
        if self.scene.navigation_lod == hide_text {
            return false;
        }
        self.scene.navigation_lod = hide_text;
        self.scene.progressive_frame = None;
        self.scene.preserve_color_on_restart = false;
        true
    }

    /// Whether navigation-time text hiding is active.
    pub fn navigation_lod(&self) -> bool {
        self.scene.navigation_lod
    }

    /// Override the adaptive page-budget target (`cpu_ms + wait_ms`, default
    /// [`pacing::DEFAULT_TARGET_MS`]).
    ///
    /// A non-finite or non-positive target falls back to the default rather than
    /// silently producing a nonsense budget. Streaks are cleared because they
    /// were measured against the previous target; the scale and cost EMA (real
    /// scene knowledge) are kept.
    pub fn set_frame_budget_target_ms(&mut self, target_ms: f64) {
        self.state.pacing.target_ms = pacing::sanitize_target_ms(target_ms);
        self.state.pacing.over_streak = 0;
        self.state.pacing.under_streak = 0;
    }

    /// The adaptive page-budget target in milliseconds.
    pub fn frame_budget_target_ms(&self) -> f64 {
        self.state.pacing.target_ms
    }

    /// Current adaptive scale (`1.0` until the controller has adapted).
    pub fn pacing_scale(&self) -> f64 {
        self.state.pacing.scale
    }

    /// Raise the adaptive page scale to the un-paced ceiling for the settling
    /// walk (camera idle), keeping the measured cost knowledge (`cost_ema_ms` /
    /// `seeded` / `target_ms`). Camera motion shrinks the scale for
    /// responsiveness; once the user stops, the remaining pages should use the
    /// full ceiling so the final image completes quickly. The controller still
    /// shrinks again if a boosted page is over target (two consecutive
    /// over-budget observations).
    pub fn boost_pacing_scale(&mut self) {
        self.state.pacing = pacing::boost_scale(self.state.pacing);
    }

    /// Count the accepted batches that actually issue work this frame, using the
    /// encode-participation bitset. Equivalent to `batch_has_visible_work` for
    /// the accepted base prefix, without a scattered ~200 B `GpuBatch` read per
    /// accepted batch (a deep-zoom page accepts the whole ordered set and draws
    /// only a few runs).
    pub(super) fn accepted_with_work(&self, accepted: &[usize]) -> usize {
        accepted
            .iter()
            .filter(|&&i| self.scene.encode_emit_mask.participates(i))
            .count()
    }

    /// Diagnostics: camera/attachment-only progressive restarts that reused the
    /// retained base order/page index (no transparent batch to re-sort).
    pub fn progressive_order_reuses(&self) -> u64 {
        self.state.progressive_order_reuses
    }

    /// Diagnostics: progressive restarts that rebuilt the base order/page index.
    pub fn progressive_order_rebuilds(&self) -> u64 {
        self.state.progressive_order_rebuilds
    }

    /// Current cost EWMA in milliseconds (`0.0` before the first observation).
    pub fn pacing_cost_ema_ms(&self) -> f64 {
        self.state.pacing.cost_ema_ms
    }

    /// Test hook: force the "a completion signal exists" decision.
    ///
    /// Native has one (the blocking poll measures completion); the wasm
    /// non-blocking poll does not, so pacing is disabled there and the static
    /// budget is used. This override makes the disabled path assertable on a
    /// native test device.
    pub fn set_pacing_signal_override(&mut self, available: Option<bool>) {
        self.state.pacing_signal_override = available;
    }

    /// The pacing regime for the current configuration.
    pub(super) fn pacing_mode(&self) -> pacing::PacingMode {
        let signal = self
            .state
            .pacing_signal_override
            .unwrap_or(!cfg!(target_arch = "wasm32"));
        if !signal {
            pacing::PacingMode::DisabledNoCompletionSignal
        } else if self.scene.progressive {
            pacing::PacingMode::Active
        } else {
            pacing::PacingMode::AtCeiling
        }
    }

    /// The page budget this frame's plan uses.
    ///
    /// Always derived from the un-paced ceiling [`Renderer::frame_budget`], so a
    /// test that injects a tiny ceiling keeps governing every page.
    pub(super) fn active_frame_budget(&self) -> FrameBudget {
        match self.pacing_mode() {
            pacing::PacingMode::Active => {
                pacing::apply_scale(&self.frame_budget, self.state.pacing.scale)
            }
            pacing::PacingMode::DisabledNoCompletionSignal | pacing::PacingMode::AtCeiling => {
                self.frame_budget
            }
        }
    }

    /// Forget scene-specific cost knowledge. Called on a **base-changing** scene
    /// mutation (`keep_prefix == 0`), `clear_batches` and a device-generation
    /// change / device loss; **never** on camera motion or a suffix-only overlay
    /// commit (both preserve the cost model — see [`Renderer::commit_upload`]).
    pub(super) fn reset_pacing(&mut self) {
        self.state.pacing = pacing::PacingState::new(self.state.pacing.target_ms);
        self.state.pacing_restart_pending = true;
    }

    pub fn frame_pending(&self) -> bool {
        self.scene
            .progressive_frame
            .as_ref()
            .is_some_and(|frame| frame.cursor < frame.ordered.len())
    }

    /// Submitted visible batches versus all ordered visible batches.
    pub fn frame_progress(&self) -> Option<(usize, usize)> {
        self.scene
            .progressive_frame
            .as_ref()
            .map(|frame| (frame.cursor, frame.ordered.len()))
    }

    /// Identity of the actual offscreen attachment, not just its dimensions.
    pub fn texture_revision(&self) -> u64 {
        self.state.texture_revision
    }

    /// Wall-clock milliseconds of the most recent [`Renderer::upload`] call.
    ///
    /// `None` until an upload has run. This is the real upload phase measured by
    /// the renderer, not a derived estimate.
    pub fn last_upload_ms(&self) -> Option<f64> {
        self.state.last_upload_ms
    }

    /// Microsecond substage timings of the most recent [`Renderer::commit_upload`]
    /// (diagnostics only; `None` until a commit has run).
    pub fn last_commit_timing(&self) -> Option<CommitTiming> {
        self.state.last_commit_timing
    }
}
