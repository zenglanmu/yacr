#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// Build and run one command through the single host funnel.
    ///
    /// Public synchronous entry: it is refused (mapped Busy `CadError`) while
    /// queued/executing work or a pump/clock/sync window is active. It routes
    /// through the unified P4 path (real `CommandStarted`/`CommandFinished`
    /// lifecycle + events), so host commands are traced exactly like engine
    /// requests.
    pub fn command(&self, id: CommandId, payload: CommandPayload) -> CadResult<()> {
        let c = self.controller.borrow();
        let command = Command {
            schema_version: 1,
            id,
            payload,
            document: c.document_id,
            viewport: c.viewport_id,
        };
        drop(c);
        self.execute(command)
    }

    /// Run one command through the unified P4 host/application boundary.
    ///
    /// A public synchronous write entry with the same Busy/RAII semantics as
    /// [`Self::command`], traced as a `Ui`-origin engine request.
    pub fn execute(&self, command: Command) -> CadResult<()> {
        // A `SYSVDLG` apply/restore can change the seven dynamic-input session
        // mirrors (`DYNPIVIS`..`DYNINFOTIPS`). They are persisted preferences, so
        // after a successful command the changed values are written back through
        // the one settings path. The settings call must run after the dispatch
        // guard is released (it refuses while the engine request is active).
        let sync_dyn_preferences = matches!(
            command.id,
            CommandId::Extended(cad_app::ExtendedCommandId::SysVarDialog)
        ) && matches!(
            &command.payload,
            CommandPayload::SysVarDialog(cad_app::SysVarDialogCommand::Apply(_))
        );
        let result = match self
            .dispatch_with_origin_impl(RequestOrigin::Ui, EngineRequest::Command(command))
        {
            Ok(completion) => match completion.result {
                Ok(_) => Ok(()),
                Err(error) => Err(p4::request_error_to_cad(error)),
            },
            Err(error) => Err(p4::request_error_to_cad(error)),
        };
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_dyn_input_preferences() {
                self.note_post_commit_error(&error);
            }
        }
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_hatch_assoc_preference() {
                self.note_post_commit_error(&error);
            }
        }
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_vplayer_overrides_mode_preference() {
                self.note_post_commit_error(&error);
            }
        }
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_qp_preferences() {
                self.note_post_commit_error(&error);
            }
        }
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_zoom_wheel_preference() {
                self.note_post_commit_error(&error);
            }
        }
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_layer_eval_ctl_preference() {
                self.note_post_commit_error(&error);
            }
        }
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_show_layer_usage_preference() {
                self.note_post_commit_error(&error);
            }
        }
        if result.is_ok() && sync_dyn_preferences {
            if let Err(error) = self.sync_vis_retain_mode_preference() {
                self.note_post_commit_error(&error);
            }
        }
        result
    }

    /// Persist a `QPMODE`/`QPLOCATION` mirror change made by a multi-assignment
    /// `SYSVDLG` apply/restore (a single `SETVAR` or `SYSVDLG` edit already
    /// writes through the host setting directly).
    ///
    /// No write happens when both mirrors already equal the effective root
    /// preferences. A failed persistence restores the mirrors so the session
    /// never reports a value the preference file did not store.
    fn sync_qp_preferences(&self) -> CadResult<()> {
        let (session_mode, session_location) = {
            let controller = self.controller.borrow();
            (
                controller.session.qp_mode(),
                controller.session.qp_location(),
            )
        };
        let effective_mode = self.qp_mode();
        if session_mode != effective_mode {
            if let Err(error) = self.apply_qp_mode(session_mode) {
                self.controller
                    .borrow_mut()
                    .session
                    .set_qp_mode(i32::from(effective_mode))
                    .expect("a stored QPMODE is in range");
                return Err(error);
            }
        }
        let effective_location = self.qp_location();
        if session_location != effective_location {
            if let Err(error) = self.apply_qp_location(session_location) {
                self.controller
                    .borrow_mut()
                    .session
                    .set_qp_location(effective_location)
                    .expect("a stored QPLOCATION is valid");
                return Err(error);
            }
        }
        Ok(())
    }

    /// Persist a `HPASSOC` session-mirror change made by a multi-assignment
    /// `SYSVDLG` apply/restore (a single `SETVAR HPASSOC` / `SYSVDLG HPASSOC`
    /// edit already writes through the host setting directly).
    ///
    /// No write happens when the mirror already equals the effective root
    /// preference. A failed persistence restores the mirror so the session does
    /// not report a value the preference file never stored.
    fn sync_hatch_assoc_preference(&self) -> CadResult<()> {
        let session_value = self.controller.borrow().session.hatch_assoc();
        let effective = self.hatch_assoc();
        if session_value == effective {
            return Ok(());
        }
        if let Err(error) = self.apply_hatch_assoc(session_value) {
            self.controller
                .borrow_mut()
                .session
                .set_hatch_assoc(effective);
            return Err(error);
        }
        Ok(())
    }

    /// Persist a `VPLAYEROVERRIDESMODE` session-mirror change made by a
    /// multi-assignment `SYSVDLG` apply/restore (a single `SETVAR` / `SYSVDLG`
    /// edit already writes through the host setting directly).
    ///
    /// No write happens when the mirror already equals the effective root
    /// preference. A failed persistence restores the mirror so the session does
    /// not report a value the preference file never stored.
    fn sync_vplayer_overrides_mode_preference(&self) -> CadResult<()> {
        let session_value = self.controller.borrow().session.vplayer_overrides_mode();
        let effective = self.vplayer_overrides_mode();
        if session_value == effective {
            return Ok(());
        }
        if let Err(error) = self.apply_vplayer_overrides_mode(session_value) {
            self.controller
                .borrow_mut()
                .session
                .set_vplayer_overrides_mode(effective);
            return Err(error);
        }
        Ok(())
    }

    /// Persist a `LAYEREVALCTL` session-mirror change made by a multi-assignment
    /// `SYSVDLG` apply/restore (a single `SETVAR` / `SYSVDLG` edit already
    /// writes through the host setting directly).
    ///
    /// No write happens when the mirror already equals the effective root
    /// preference. A failed persistence restores the mirror so the session does
    /// not report a value the preference file never stored.
    fn sync_layer_eval_ctl_preference(&self) -> CadResult<()> {
        let session_value = self.controller.borrow().session.layer_eval_ctl();
        let effective = self.layer_eval_ctl();
        if session_value == effective {
            return Ok(());
        }
        if let Err(error) = self.apply_layer_eval_ctl(session_value) {
            self.controller
                .borrow_mut()
                .session
                .set_layer_eval_ctl(effective);
            return Err(error);
        }
        Ok(())
    }

    /// Persist a `SHOWLAYERUSAGE` session-mirror change made by a
    /// multi-assignment `SYSVDLG` apply/restore (a single edit writes through
    /// the host setting directly). No write when the mirror already matches;
    /// a failed persistence restores the mirror.
    fn sync_show_layer_usage_preference(&self) -> CadResult<()> {
        let session_value = self.controller.borrow().session.show_layer_usage();
        let effective = self.show_layer_usage();
        if session_value == effective {
            return Ok(());
        }
        if let Err(error) = self.apply_show_layer_usage(session_value) {
            self.controller
                .borrow_mut()
                .session
                .set_show_layer_usage(effective);
            return Err(error);
        }
        Ok(())
    }

    /// Persist a `VISRETAINMODE` session-mirror change made by a
    /// multi-assignment `SYSVDLG` apply/restore (a single edit writes through
    /// the host setting directly). No write when the mirror already matches;
    /// a failed persistence restores the mirror.
    fn sync_vis_retain_mode_preference(&self) -> CadResult<()> {
        let session_value = self.controller.borrow().session.vis_retain_mode();
        let effective = self.vis_retain_mode();
        if session_value == effective {
            return Ok(());
        }
        if let Err(error) = self.apply_vis_retain_mode(session_value) {
            self.controller
                .borrow_mut()
                .session
                .set_vis_retain_mode(effective)
                .expect("a stored VISRETAINMODE is in range");
            return Err(error);
        }
        Ok(())
    }

    /// Persist a `ZOOMWHEEL` session-mirror change made by a multi-assignment
    /// `SYSVDLG` apply/restore (a single `SETVAR` / `SYSVDLG` edit already
    /// writes through the host setting directly).
    ///
    /// No write happens when the mirror already equals the effective root
    /// preference. A failed persistence restores the mirror so the session does
    /// not report a value the preference file never stored.
    fn sync_zoom_wheel_preference(&self) -> CadResult<()> {
        let session_value = self.controller.borrow().session.zoom_wheel_reversed();
        let effective = self.zoom_wheel();
        if session_value == effective {
            return Ok(());
        }
        if let Err(error) = self.apply_zoom_wheel(session_value) {
            self.controller
                .borrow_mut()
                .session
                .set_zoom_wheel_reversed(effective);
            return Err(error);
        }
        Ok(())
    }

    /// Persist the seven dynamic-input session mirrors when a command changed
    /// them, through the same validated preference path `cad_set_setting` uses.
    ///
    /// No write happens when the mirrors already equal the effective preference
    /// (the common case, and every `SETVAR` write, which persists directly). A
    /// failed persistence restores the mirrors to the effective preference and
    /// returns the refusal for the caller's post-commit diagnostic.
    fn sync_dyn_input_preferences(&self) -> CadResult<()> {
        let session_settings = self.controller.borrow().session.dyn_input_settings();
        let effective = self.dyn_input_settings();
        if session_settings == effective {
            return Ok(());
        }
        let mut leaves: Vec<String> = Vec::new();
        if session_settings.pi_vis != effective.pi_vis {
            leaves.push(format!("\"dynPiVis\":{}", session_settings.pi_vis));
        }
        if session_settings.pi_coords != effective.pi_coords {
            leaves.push(format!("\"dynPiCoords\":{}", session_settings.pi_coords));
        }
        if session_settings.pi_format != effective.pi_format {
            leaves.push(format!("\"dynPiFormat\":{}", session_settings.pi_format));
        }
        if session_settings.digrip != effective.digrip {
            leaves.push(format!("\"dynDigrip\":{}", session_settings.digrip));
        }
        if session_settings.di_vis != effective.di_vis {
            leaves.push(format!("\"dynDiVis\":{}", session_settings.di_vis));
        }
        if session_settings.tooltips != effective.tooltips {
            leaves.push(format!("\"dynTooltips\":{}", session_settings.tooltips));
        }
        if session_settings.info_tips != effective.info_tips {
            leaves.push(format!("\"dynInfoTips\":{}", session_settings.info_tips));
        }
        let patch = format!("{{\"interaction\":{{{}}}}}", leaves.join(","));
        if let Err(error) = self.apply_user_preference_json(&patch) {
            // Keep the command-layer mirror consistent with the durable
            // preference when the write was refused/rolled back.
            self.controller
                .borrow_mut()
                .session
                .set_dyn_input_settings(effective);
            return Err(error);
        }
        Ok(())
    }

    /// Build and run a command with no admission/guard of its own.
    ///
    /// Used by `pump` and by the host's own navigation/interaction internals so
    /// they never self-Busy against the entry guard they are running under.
    pub(crate) fn immediate_command(
        &self,
        id: CommandId,
        payload: CommandPayload,
    ) -> CadResult<()> {
        let c = self.controller.borrow();
        let command = Command {
            schema_version: 1,
            id,
            payload,
            document: c.document_id,
            viewport: c.viewport_id,
        };
        drop(c);
        self.execute_with_outcome(command).map(|_| ())
    }

    /// Record one real command trace (host-owned operations record their own
    /// actual outcome; a `SwitchBackend` refusal records none, being no execution).
    pub(crate) fn record_raw_trace(
        &self,
        command: CommandId,
        result: Result<Arc<CommandOutcome>, CadError>,
    ) {
        self.pending_trace
            .borrow_mut()
            .push(RawCommandTrace { command, result });
    }

    /// Set a catalog status, recording a post-commit diagnostic if it fails.
    pub(crate) fn record_status(&self, key: &str, values: &[(&str, &str)]) {
        if let Err(error) = self.set_catalog_status(key, values) {
            self.note_post_commit_error(&error);
        }
    }

    pub(crate) fn execute_with_outcome(
        &self,
        command: Command,
    ) -> CadResult<Option<Arc<CommandOutcome>>> {
        let command_id = command.id;
        self.metrics()?;
        let hover_preview_before = self.controller.borrow().session.hover_preview();
        // The context a pending TRIM/EXTEND candidate was resolved in. A mode or
        // space switch invalidates it: the cursor did not move, but the entity
        // it resolved belongs to the previous context. The document's content
        // identity does too: the command line is not capture-modal, so an edit
        // that ran mid-capture (a typed `ERASE`/`UNDO`/`MOVE`) can remove the
        // entity the candidate/pick points at even though the mode and space are
        // unchanged. Keyed on the drawing's existing scene identity (id +
        // revision + structural counts + construction nonce), never a new
        // counter.
        let capture_context_before = {
            let c = self.controller.borrow();
            (
                c.mode(),
                c.session.active_space.clone(),
                c.drawing().map(|drawing| drawing.scene_identity()),
            )
        };
        let owns_status = policy::owns_status(command_id);
        let none: Arc<CommandOutcome> = Arc::new(CommandOutcome::none());
        let result = match command.id {
            CommandId::CancelLoading => {
                self.cancel_loading();
                self.record_raw_trace(command_id, Ok(none));
                Ok(None)
            }
            // Host-owned file funnels (OPEN/NEW/CLOSE/PLOT/SAVE/EXPORT and the
            // backend refusal) live in `crate::dispatch`; each records its real
            // host outcome and executes no App command.
            other => match self.dispatch_host_owned(other, &none) {
                Some(result) => result,
                None => match self.dispatch_page_setup_import(&command, &none) {
                    Some(result) => result,
                    None => {
                        // Every other command runs through the traced app entry so its
                        // single actual command trace is captured (shared `Arc` outcome).
                        let traced = self.controller.borrow_mut().execute_traced(command)?;
                        self.pending_trace.borrow_mut().extend(traced.commands);
                        traced.result.map(Some)
                    }
                },
            },
        };
        // Typed command echo (observational only): a real measurement or `ID`
        // point report is echoed as a `Result` entry; a refusal as an `Error`
        // entry carrying only the stable code. The `Diagnostic::message` strings
        // are never copied.
        match &result {
            Ok(Some(outcome)) => {
                if let Some(record) = &outcome.measurement {
                    self.record_command_result(record);
                }
                if let Some(report) = &outcome.point_report {
                    self.record_point_result(report);
                }
            }
            Ok(None) => {}
            Err(error) => self.record_command_error(error),
        }
        let open_graded = self.open_status_graded.replace(false);
        // A mode/space switch, or a document content change, invalidates the
        // pending capture candidate/picks even though no cursor move happened:
        // clear the capture's presentation candidate and the transient hover so
        // no stale `FLAG_HOVERED` tint survives (the candidate is host-visible
        // through the render overlay, and `sync_render` below republishes the
        // empty set and re-derives the pick tint against the new document).
        //
        // Clearing the candidate/hover is deliberate over cancelling the whole
        // capture: an edit that does not remove the picks (a different entity
        // erased, a selection MOVE) must leave the capture usable — the next
        // cursor move re-resolves the candidate against the new document — while
        // a capture whose picks became invalid is refused honestly at CONFIRM by
        // the command layer rather than silently committed against stale refs.
        let capture_context_changed = {
            let c = self.controller.borrow();
            c.mode() != capture_context_before.0
                || c.session.active_space != capture_context_before.1
                || c.drawing().map(|drawing| drawing.scene_identity()) != capture_context_before.2
        };
        if capture_context_changed {
            self.controller
                .borrow_mut()
                .session
                .set_draw_candidate(None);
            self.clear_hover();
        }
        // A toggle that disables the idle preview must drop the already painted
        // tint even when the pointer never moves again: the command reached the
        // host through this single funnel, so this is the one transition point.
        // The `sync_render` below republishes the empty overlay inputs.
        if command_id == CommandId::ToggleHoverPreview
            && hover_preview_before
            && !self.controller.borrow().session.hover_preview()
        {
            self.clear_hover();
        }
        // Status grading and the render sync are POST-business: a failure here is
        // an explicit diagnostic, never a reclassification of the committed
        // business completion.
        if let Err(error) = &result {
            if !owns_status {
                self.record_status("command.failed", &[("error", &error_text(error))]);
            }
        }
        if result.is_ok() && !self.loading() && !owns_status && !open_graded {
            let diagnostic = result
                .as_ref()
                .ok()
                .and_then(|outcome| outcome.as_ref())
                .and_then(|outcome| outcome.diagnostics.first());
            if diagnostic.is_some_and(|d| d.code == "fit.empty") {
                self.record_status("fit.empty", &[]);
            } else {
                self.record_status("command.completed", &[]);
            }
        }
        if matches!(command_id, CommandId::Pan | CommandId::Zoom) {
            self.navigation_dirty.set(true);
        } else {
            self.full_dirty.set(true);
            self.navigation_dirty.set(true);
        }
        if let Err(error) = self.sync_render() {
            self.note_post_commit_error(&error);
        }
        result
    }

    /// Whether a save-target chooser is in flight or a chosen target is awaiting
    /// its export.
    ///
    /// A platform with an asynchronous save picker (Android SAF) needs its poll
    /// driver to keep ticking until the chosen target has been drained and
    /// exported; a synchronous platform clears this within the gesture.
    pub fn save_pending(&self) -> bool {
        self.save_pending.get() || self.pending_save.borrow().is_some()
    }

    /// Whether a document open is in flight (picker, read, import or presentation).
    pub fn loading(&self) -> bool {
        self.open_pending.get()
            || self.presenting_open.get()
            || self
                .controller
                .borrow()
                .async_open_snapshot()
                .is_some_and(|s| s.running)
    }

    /// Whether the current authoritative document finished its open pipeline
    /// (ADR-0030 D9).
    ///
    /// A vendor decode/apply pass keeps this `false`; it is **not** part of
    /// [`Self::loading`] (which stays scoped to picker/import), so `NEW`/`OPEN`
    /// remain available while `SAVE`/`EXPORT`/`PLOT` wait.
    pub fn document_ready(&self) -> bool {
        self.document_ready.get()
    }

    /// Mark the current authoritative document ready (or not) for writing.
    ///
    /// The carrier owns the pipeline and calls this on the owner thread: `false`
    /// when a vendor pass starts for a newly installed document, `true` once it
    /// settled (including unsupported/failed/timeout outcomes, which are still a
    /// finished open). No second readiness authority exists.
    pub fn set_document_ready(&self, ready: bool) {
        self.document_ready.set(ready);
    }

    /// Cancel an in-flight open/read (`CancelLoading`).
    ///
    /// Sets the abort flag so a platform read that completes *after* the cancel
    /// is discarded rather than installed, and asks the async import manager to
    /// cancel a job that has already started.
    pub(crate) fn cancel_loading(&self) {
        self.open_abort.set(true);
        self.controller.borrow_mut().cancel_async_open();
        self.cancel_page_setup_import();
    }

    /// The import-drawer snapshot for the current open state.
    ///
    /// Composition, in order:
    /// 1. the controller's real async snapshot (a worker job, running or its
    ///    retained terminal) always wins, so a synchronous terminal can never
    ///    pollute an active worker;
    /// 2. otherwise the Host's own synchronous terminal (real opened entity count, or
    ///    the original failure) so a completed sync deliver stays observable after `loading()` goes false;
    /// 3. otherwise, while a platform read is in flight (picker/read, no job
    ///    yet) a synthesized running snapshot whose `cancellable` reflects the
    ///    abort flag; idle reports `None`.
    pub fn import_snapshot(&self) -> Option<ImportProgressSnapshot> {
        // The controller's retained async snapshot is scoped to the Host open
        // attempt that actually started the job: an old worker's terminal must
        // never mask a new picker/read or a new synchronous deliver. Within the
        // current attempt its running/terminal state still wins.
        let async_eligible = self.async_report_attempt.get() == Some(self.open_attempt.get());
        if async_eligible {
            if let Some(snapshot) = self.controller.borrow().async_open_snapshot() {
                return Some(snapshot);
            }
        }
        if let Some(terminal) = self.sync_terminal.borrow().as_ref() {
            return Some(terminal.clone());
        }
        if self.open_pending.get() {
            let mut running = ImportProgressSnapshot::running();
            running.cancellable = !self.open_abort.get();
            return Some(running);
        }
        None
    }

    pub fn set_config_json(&self, text: &str) -> CadResult<()> {
        self.require_config_idle()?;
        self.viewer_config
            .borrow_mut()
            .set_config_json(text)
            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        self.clear_gestures();
        self.config_dirty.set(true);
        self.full_dirty.set(true);
        self.sync_render()
    }

    pub fn update_config_json(&self, text: &str) -> CadResult<()> {
        self.require_config_idle()?;
        let result = self
            .viewer_config
            .borrow_mut()
            .update_config_json(text)
            .map_err(|error| CadError::InvalidInput(error.to_string()));
        result?;
        self.clear_gestures();
        self.config_dirty.set(true);
        self.full_dirty.set(true);
        self.sync_render()
    }

    /// One timer tick: due hover dwell → due recovery snapshot → file events →
    /// open/save funnels → metrics → render sync.
    ///
    /// The due-hover application is the only timing hook for the hover dwell; it
    /// is a no-op when nothing is pending or the deadline has not elapsed, so a
    /// stable tick schedules no render revision churn. The recovery writer is the
    /// same shape: a deadline check, no timer thread, and no effect at all while
    /// the document is clean or no store is installed.
    pub fn tick(&self) -> CadResult<()> {
        self.apply_due_hover();
        // Before the fallible chain: a snapshot is due on its own schedule and
        // must not be skipped because a metrics/surface read failed this tick.
        self.tick_recovery();
        self.poll_open()
            .and_then(|_| self.poll_solid_boolean())
            .and_then(|_| self.poll_mesh_job())
            .and_then(|_| self.poll_make2d_job())
            .and_then(|_| self.poll_point_cloud_attach())
            .and_then(|_| self.poll_pending_save())
            .and_then(|_| self.metrics())
            .and_then(|_| self.sync_view())
            .and_then(|_| self.render.poll_preparation().map(|_| ()))
    }
}
