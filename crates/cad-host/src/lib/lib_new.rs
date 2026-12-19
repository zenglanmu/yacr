#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// Build the core over the configured initial document and the platform contracts.
    ///
    /// `options.document_at_start` selects the starting state: no document
    /// (the start page), a real empty `untitled` drawing, or the historical
    /// synthetic demo (tests/headless fixtures). A configured `--open` drawing
    /// replaces it in [`Self::open_configured_drawing`].
    pub fn new(
        options: HostOptions,
        platform: HostPlatform,
        render: RenderSessionHandle,
    ) -> CadResult<Self> {
        let controller = Rc::new(RefCell::new(core::initial_controller(&options)?));
        let initial_metrics = CanvasMetrics::new([0.0; 2], options.size, 1.0);
        let mut viewer_config = ViewerConfigStore::default();
        viewer_config
            .update_config_json(HOST_ALLOWED_PATHS_JSON)
            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        let initial_document = controller.borrow().drawing();
        if let Some(drawing) = initial_document.clone() {
            render.sync_drawing(Some(drawing));
        }
        // The shipped renderer policy is the universal path (no accelerated GPU
        // storage copy). Record it on the engine handle **before** construction
        // hands the handle out, so an attach that happens before `load_startup`
        // still honours the documented default instead of probing the device as
        // if the user had opted in.
        render.set_gpu_storage_enabled(!viewer_config.effective().view.gpu_storage.disabled);
        // Native hosts get a real monotonic clock by default; wasm32 has none and
        // must inject one (an omitted clock is an explicit refusal, never a fake
        // elapsed of 0).
        #[cfg(not(target_arch = "wasm32"))]
        let default_clock: Option<Rc<dyn Fn() -> f64>> = {
            let clock = cad_engine::queue::PumpClock::new();
            Some(Rc::new(move || clock.elapsed_millis()))
        };
        #[cfg(target_arch = "wasm32")]
        let default_clock: Option<Rc<dyn Fn() -> f64>> = None;
        Ok(Self {
            controller,
            render,
            options,
            files: platform.files,
            config_store: platform.config_store,
            surface: platform.surface,
            resources: platform.resources,
            capabilities: platform.capabilities,
            viewer_config: Rc::new(RefCell::new(viewer_config)),
            canvas_metrics: Rc::new(Cell::new(initial_metrics)),
            metrics_revision: Rc::new(Cell::new(0)),
            full_dirty: Rc::new(Cell::new(true)),
            navigation_dirty: Rc::new(Cell::new(true)),
            config_dirty: Rc::new(Cell::new(true)),
            status_dirty: Rc::new(Cell::new(false)),
            last_backend: Rc::new(RefCell::new(None)),
            open_pending: Rc::new(Cell::new(false)),
            open_guard: Rc::new(RefCell::new(None)),
            open_abort: Rc::new(Cell::new(false)),
            open_target: Rc::new(RefCell::new(None)),
            open_failure: Rc::new(RefCell::new(None)),
            open_cancelled: Rc::new(Cell::new(false)),
            open_status_graded: Rc::new(Cell::new(false)),
            presenting_open: Rc::new(Cell::new(false)),
            save_pending: Rc::new(Cell::new(false)),
            document_ready: Rc::new(Cell::new(true)),
            pending_save: Rc::new(RefCell::new(None)),
            pending_export_format: Rc::new(RefCell::new(None)),
            pending_capture_only: Rc::new(Cell::new(false)),
            drawing_path: Rc::new(RefCell::new(None)),
            source_target: Rc::new(RefCell::new(None)),
            archive: Rc::new(RefCell::new(None)),
            page_setup_import: Rc::new(RefCell::new(Default::default())),
            persistence: Rc::new(RefCell::new(None)),
            recovery: Rc::new(RefCell::new(RecoveryState::default())),
            recovery_now: Rc::new(Instant::now),
            last_status: Rc::new(RefCell::new(None)),
            last_image_report: Rc::new(RefCell::new(None)),
            last_image_keys: Rc::new(RefCell::new(std::collections::BTreeSet::new())),
            last_font_report: Rc::new(RefCell::new(None)),
            engine_font_report: Rc::new(RefCell::new(None)),
            sync_terminal: Rc::new(RefCell::new(None)),
            open_attempt: Rc::new(Cell::new(0)),
            async_report_attempt: Rc::new(Cell::new(None)),
            pending_edit: Rc::new(RefCell::new(None)),
            render_batch: Rc::new(Cell::new(0)),
            vendor_views: Rc::new(RefCell::new(core::VendorViewStores::default())),
            deferred_edit: Rc::new(RefCell::new(None)),
            #[cfg(test)]
            last_edit_receipt_for_test: Rc::new(Cell::new(false)),
            navigation: Rc::new(NavInner::default()),
            face_inference: Rc::new(RefCell::new(None)),
            hover: Rc::new(HoverState::default()),
            selection_cycle: Rc::new(SelectionCycleState::default()),
            cursor_logical: Rc::new(Cell::new(None)),
            hover_now: Rc::new(Instant::now),
            startup_diagnostics: Rc::new(RefCell::new(Vec::new())),
            wgpu_backend: Rc::new(RefCell::new(None)),
            root_preferences: Rc::new(RefCell::new(settings_root::RootPreferences::default())),
            recent_files: Rc::new(RefCell::new(Vec::new())),
            command_aliases: Rc::new(RefCell::new(std::collections::BTreeMap::new())),
            queue: Rc::new(RequestQueue::new()),
            request_waker: Rc::new(RefCell::new(None)),
            document_epoch: Rc::new(Cell::new(0)),
            last_document: Rc::new(RefCell::new(initial_document)),
            pump_active: Rc::new(Cell::new(false)),
            request_clock: Rc::new(RefCell::new(default_clock)),
            clock_sampling: Rc::new(Cell::new(false)),
            sync_active: Rc::new(Cell::new(false)),
            events: Rc::new(cad_engine::events::EventRing::new()),
            permits: Rc::new(RefCell::new(p4::PermitMap::new())),
            pending_trace: Rc::new(RefCell::new(Vec::new())),
            last_selection: Rc::new(RefCell::new(Vec::new())),
            selection_revision: Rc::new(Cell::new(0)),
            last_tool_generation: Rc::new(Cell::new(0)),
            command_log: Rc::new(RefCell::new(crate::command_log::CommandLog::default())),
        })
    }

    /// Whether the engine is busy for admission purposes: a pump is running, a
    /// clock is being sampled, or a public synchronous entry is executing.
    pub(crate) fn request_engine_busy(&self) -> bool {
        self.pump_active.get() || self.clock_sampling.get() || self.sync_active.get()
    }

    /// Run an external action under a single synchronous guard.
    ///
    /// Reuses [`Self::begin_sync_request`] (queued/executing/active check). The
    /// action runs with no internal borrow held (the queue snapshot is released
    /// before the call), and the RAII guard covers the whole action so a nested
    /// `dispatch`/`submit`/`pump` returns `Busy`. This performs no execution
    /// probe, no `sync_render` and no status side effect of its own: the caller's
    /// closure owns its own semantics (for example Web payload validation and
    /// store/reload, reporting its own catalog errors).
    pub fn with_sync_request<T>(
        &self,
        action: impl FnOnce() -> Result<T, RequestError>,
    ) -> Result<T, RequestError> {
        let _guard = self.begin_sync_request()?;
        action()
    }

    /// Record a post-commit host-state failure (render sync / status) as an
    /// explicit diagnostic, without turning the already-committed business
    /// completion into a failure.
    pub(crate) fn note_post_commit_error(&self, error: &CadError) {
        let _ = self.set_external_status(format!("post-commit state sync failed: {error:?}"));
    }

    /// Install the monotonic millisecond clock used for the pump time budget.
    ///
    /// The clock callback must return a finite, non-negative, non-decreasing
    /// timestamp in milliseconds. The first sample is validated (finite and
    /// non-negative) **before** it is installed, so a failing clock never
    /// replaces a working one; per-sample monotonicity is enforced across the
    /// pump pass. While queued/executing work or a pump/clock sample is active
    /// this returns the mapped Busy `CadError`.
    pub fn set_request_clock(&self, clock: RequestClock) -> CadResult<()> {
        if self.request_engine_busy() || self.queue.pending() || self.queue.executing_id().is_some()
        {
            return Err(Self::config_busy_error());
        }
        // Sampling a clock is itself a guarded window: a re-entrant
        // pump/dispatch/submit/set_request_clock must see Busy.
        let _guard = ActiveGuard::new(&self.clock_sampling);
        // The candidate is sampled (and its callback run) with no `request_clock`
        // borrow held, and only installed after the first sample validates.
        // Per-sample monotonicity is enforced by `pump` across the pass.
        let sample = clock();
        if !sample.is_finite() || sample < 0.0 {
            return Err(CadError::InvalidInput(
                "request clock must return a finite non-negative millisecond timestamp".into(),
            ));
        }
        *self.request_clock.borrow_mut() = Some(clock);
        Ok(())
    }

    /// Test-only: drop the installed clock to exercise the no-clock path.
    #[cfg(test)]
    pub(crate) fn clear_request_clock_for_test(&self) {
        *self.request_clock.borrow_mut() = None;
    }

    /// Test-only: install a deterministic instant source for the hover dwell.
    ///
    /// Production always uses `Instant::now`; this seam lets host tests advance
    /// the dwell without sleeping or spawning a timer. It is the smallest
    /// test-visible seam that keeps production on the crate's monotonic
    /// `Instant` (std off wasm, `web-time` on wasm).
    #[cfg(test)]
    pub(crate) fn set_hover_clock_for_test(&mut self, clock: Rc<dyn Fn() -> Instant>) {
        self.hover_now = clock;
    }

    /// Test-only: install a deterministic instant source for the recovery
    /// interval, for the same reason as [`Self::set_hover_clock_for_test`] — the
    /// interval is a per-tick deadline, so a test must move the clock, not sleep.
    #[cfg(test)]
    pub(crate) fn set_recovery_clock_for_test(&mut self, clock: Rc<dyn Fn() -> Instant>) {
        self.recovery_now = clock;
    }

    /// Discard any in-progress pointer gesture.
    ///
    /// Called when the authoritative document, canvas metrics or config change:
    /// the pending gesture no longer refers to the current state. The hover
    /// resolved under the invalidated state is dropped with it, so a tint can
    /// never describe a document/metrics pair that is gone.
    pub(crate) fn clear_gestures(&self) {
        self.navigation.active.borrow_mut().clear();
        self.navigation.anchor.set(None);
        self.navigation.last.set(None);
        self.navigation.nav_last.set(None);
        self.navigation.dragged.set(false);
        self.navigation.navigating.set(false);
        self.navigation.button.set(None);
        self.navigation.contact_kind.set(None);
        self.navigation.press_modifiers.set(None);
        *self.navigation.box_gesture.borrow_mut() = None;
        *self.navigation.lasso_gesture.borrow_mut() = None;
        self.navigation.zoom_window_armed.set(false);
        self.reset_grip_gesture();
        self.clear_hover();
    }

    /// Record the authoritative document and bump the host document epoch iff it
    /// was actually replaced.
    ///
    /// Identity is `Arc::ptr_eq` **and** the database id, so a recycled pointer
    /// address is never mistaken for the same document. Called by every
    /// replacement entry (initial/new/open publish/external). A replacement also
    /// invalidates any in-progress gesture.
    pub(crate) fn note_document_replaced(&self) {
        let current = self.controller.borrow().drawing();
        let changed = {
            let last = self.last_document.borrow();
            match (last.as_ref(), current.as_ref()) {
                (Some(previous), Some(now)) => {
                    !Arc::ptr_eq(previous, now) || previous.id() != now.id()
                }
                (None, None) => false,
                _ => true,
            }
        };
        if changed {
            self.document_epoch
                .set(self.document_epoch.get().saturating_add(1));
            *self.last_document.borrow_mut() = current;
            self.clear_gestures();
            // The document-scoped font report belongs to the replaced drawing.
            // The engine-scoped copy is kept: a reused engine republishes the
            // faces it actually loaded on the next install.
            self.clear_document_font_report();
            // The image-key set belongs to the replaced drawing: the next
            // committed edit must re-evaluate it instead of comparing against
            // another document's keys.
            self.last_image_keys.borrow_mut().clear();
            // The command echo belongs to one drawing: a verified replacement
            // (open/new) clears it so no entry from another drawing survives.
            // The sequence counter is kept monotonic across the clear.
            self.command_log.borrow_mut().clear();
            // Recovery bookkeeping is per document too: the new document has its
            // own key, its own interval and its own failure latch, and a deadline
            // carried over from the replaced drawing would let the new one's
            // first snapshot fire immediately (or never).
            self.cancel_recovery();
            *self.recovery.borrow_mut() = RecoveryState::default();
            // A replacement rebuilds `SessionState`; re-apply the persisted
            // interaction defaults so an Options choice survives open/new.
            self.seed_session_interaction();
            // The seeded values are this document's starting point, not an
            // edit: adopt them as the file-settings baseline so an untouched
            // New/Open/import stays clean. A `.ymodel` carrying its own
            // `file_settings` block skipped the persisted leaves above and
            // already matches its baseline.
            self.controller.borrow_mut().rebase_file_settings_baseline();
            // Same for the configured pickbox/aperture policy, which is derived
            // from the effective config and must survive a document replacement.
            self.seed_interaction_tolerance();
        }
    }

    /// The `CadError` a config write returns while queued work is pending.
    ///
    /// Mirrors the adapter's mapping of `RequestError::Busy`.
    pub(crate) fn config_busy_error() -> CadError {
        CadError::InvalidInput("engine is busy".into())
    }

    /// Refuse a config write while the queue has queued/executing work or a
    /// pump/clock/sync window is active.
    pub(crate) fn require_config_idle(&self) -> CadResult<()> {
        if self.request_engine_busy() || self.queue.pending() || self.queue.executing_id().is_some()
        {
            return Err(Self::config_busy_error());
        }
        Ok(())
    }

    pub fn set_status_message(&self, status: StatusMessage) -> CadResult<()> {
        *self.last_status.borrow_mut() = Some(status);
        self.status_dirty.set(true);
        Ok(())
    }

    /// Retire the last status so a superseded fact no longer surfaces.
    ///
    /// Used by the font funnel after a successful load retires a stale
    /// `fonts.failed` status; the dirty bit is set only when something was
    /// actually cleared, so an already-empty slot publishes no update.
    pub(crate) fn clear_last_status(&self) {
        if self.last_status.borrow_mut().take().is_some() {
            self.status_dirty.set(true);
        }
    }

    pub fn set_catalog_status(&self, key: &str, values: &[(&str, &str)]) -> CadResult<()> {
        self.set_status_message(StatusMessage::Catalog {
            key: key.to_string(),
            args: values
                .iter()
                .map(|(key, value)| StatusArgument {
                    key: (*key).to_string(),
                    value: (*value).to_string(),
                })
                .collect(),
        })
    }

    pub fn set_external_status(&self, text: impl Into<String>) -> CadResult<()> {
        self.set_status_message(StatusMessage::ExternalText(text.into()))
    }

    /// Locale-neutral text for a catalog key plus its arguments.
    ///
    /// The rendering lives in [`crate::save::resources::catalog_message`] so the
    /// save status and every caller of this helper cannot format a key
    /// differently. The prose is the catalog's; this only carries `key arg=value`.
    pub(crate) fn message(&self, key: &str, values: &[(&str, &str)]) -> String {
        crate::save::resources::catalog_message(key, values)
    }

    pub fn last_status(&self) -> Option<StatusMessage> {
        self.last_status.borrow().clone()
    }

    /// Pure read of the session's current interactive tool state.
    ///
    /// Exposes the real `cad_app` snapshot (idle/selecting/drawing/measuring/
    /// panning) so callers can decide how to route pointer input without
    /// duplicating the tool state machine. Reading it has no side effects: it
    /// dispatches no command, captures no point and never mutates the capture.
    pub fn tool_snapshot(&self) -> cad_app::ToolSnapshot {
        self.controller.borrow().session.tool_snapshot()
    }

    /// Diagnostics from reading the host config / user preference at startup.
    pub fn startup_diagnostics(&self) -> Vec<String> {
        self.startup_diagnostics.borrow().clone()
    }

    /// Read the platform surface and apply validated canvas-local metrics.
    pub fn metrics(&self) -> CadResult<()> {
        let surface = self.surface.surface().ok_or(CadError::Cancelled)?;
        self.set_canvas_metrics(select_canvas_metrics(surface)?)
    }

    pub fn set_canvas_metrics(&self, canvas: CanvasMetrics) -> CadResult<()> {
        // The origin is the canvas rect's offset inside the native surface:
        // finite and non-negative, validated by `CanvasMetrics::is_valid`.
        if !canvas.is_valid() {
            return Err(CadError::InvalidInput(
                "canvas metrics must be valid (finite, non-negative origin)".into(),
            ));
        }
        if self.canvas_metrics.get() == canvas {
            return Ok(());
        }
        self.canvas_metrics.set(canvas);
        self.metrics_revision
            .set(self.metrics_revision.get().saturating_add(1));
        // A metrics change invalidates world-space hovers and every *in-flight*
        // gesture whose positions were already recorded against the old canvas.
        // A stationary press (no movement, no box, not navigating) is preserved:
        // its canvas-local anchor is still a valid corner in the resized canvas,
        // and the first pointer event after a layout change reports the new DOM
        // rect **and** the press in the same batch. Clearing it here deleted that
        // press, so the following move had no anchor and collapsed to the
        // zero-area drag the move handler drops — the WINDOW/CROSSING box was
        // never dispatched (real GUI run: `wide_window_count=0`).
        if self.navigation.dragged.get()
            || self.navigation.navigating.get()
            || self.navigation.box_gesture.borrow().is_some()
        {
            self.clear_gestures();
        } else {
            self.clear_hover();
        }
        let mut c = self.controller.borrow_mut();
        let id = c.viewport_id;
        let viewport = c
            .application
            .workspace
            .viewports
            .get_mut(&id)
            .ok_or(CadError::Cancelled)?;
        cad_app::input::apply_canvas_metrics(viewport, &canvas)?;
        drop(c);
        self.navigation_dirty.set(true);
        self.sync_render()
    }
}
