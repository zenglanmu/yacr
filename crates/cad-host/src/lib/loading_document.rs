impl HostCore {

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
