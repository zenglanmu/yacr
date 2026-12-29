impl HostController {

    /// Execute once and retain a raw trace for the single command actually
    /// entered. The legacy owned-outcome method above remains unchanged.
    pub fn execute_traced(&mut self, command: Command) -> CadResult<crate::TracedCommandOutcome> {
        let command_id = command.id;
        if command_id == crate::CommandId::CancelLoading {
            self.cancel_async_open();
            return Ok(crate::api::traced_command(
                command_id,
                Ok(Arc::new(CommandOutcome::none())),
            ));
        }
        let revision_before = self
            .application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| document.revision());
        let traced = self
            .application
            .execute_traced(&mut self.session, command)?;
        // Every successful trace (an `Interaction` may enter several commands)
        // and the outer result contribute; merge is a union, so a command that
        // appears in both is counted once.
        for trace in &traced.commands {
            if let Ok(outcome) = &trace.result {
                if let Some(changes) = &outcome.changes {
                    self.dirty_scope.merge(&changes.scope);
                }
            }
        }
        if let Ok(outcome) = &traced.result {
            if let Some(changes) = &outcome.changes {
                self.dirty_scope.merge(&changes.scope);
            }
            if let Some(diagnostic) = outcome.diagnostics.first() {
                self.last_status = diagnostic.message.clone();
            }
        }
        self.sync_file_settings_after_command(revision_before);
        Ok(traced)
    }

    /// Pure getter: the last UI-facing snapshot of the asynchronous open (F01).
    ///
    /// Returns `None` when the controller is genuinely idle (no running job and
    /// no retained terminal state). Reading it dispatches no command, drains no
    /// progress and never publishes a document; hosts call it after
    /// `poll_async_open` to push a progress panel.
    pub fn async_open_snapshot(&self) -> Option<crate::tasks::ImportProgressSnapshot> {
        self.async_open.clone()
    }

    /// The session's active drawing space.
    ///
    /// Pure getter: reading it dispatches no command and mutates nothing. It is
    /// the projection point for a UI that must show the current tab (for
    /// example `cad-ui-core`'s shell state) without reaching into the session.
    pub fn active_space(&self) -> SpaceId {
        self.session.active_space.clone()
    }
}
