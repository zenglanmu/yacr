impl HostCore {

    /// Offer (or discard) an existing snapshot for the document just installed.
    ///
    /// Called once per document install, after `note_document_replaced` **and**
    /// after `source_target` names the new document (the key is derived from it).
    ///
    /// * `record.revision > saved_revision` — the snapshot holds work the file
    ///   does not: report it, naming the file to open.
    /// * `record.revision <= saved_revision` — stale; discard silently. Offering
    ///   it would be the rollback D12 forbids.
    /// * a store that cannot read it — an explicit status: there *may* be work
    ///   that cannot be read, which is never silence.
    ///
    /// A carrier with no store is silent: there is nothing to read, and calling
    /// that "unavailable" on every open of every carrier would be noise.
    pub(crate) fn observe_recovery_on_install(&self) {
        // The previous document's in-flight encode must not outlive the install
        // (and must not race the load/discard below).
        self.cancel_recovery();
        let Some(store) = self.persistence_store() else {
            return;
        };
        let Some(key) = self.recovery_key() else {
            return;
        };
        let saved_revision = {
            let controller = self.controller.borrow();
            match controller.persistence() {
                Some(persistence) => persistence.saved_revision,
                None => return,
            }
        };
        let snapshot = match store.load_recovery(&key) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                self.record_status("recovery.unavailable", &[("error", &error_text(&error))]);
                return;
            }
        };
        let Some(snapshot) = snapshot else {
            return;
        };
        if snapshot.record.revision > saved_revision {
            let revision = snapshot.record.revision.0.to_string();
            match store.recovery_hint(&key) {
                Some(path) => {
                    self.record_status(
                        "recovery.available",
                        &[("path", &path), ("revision", &revision)],
                    );
                }
                None => {
                    // No filesystem path (a SAF URI, a browser handle): name the
                    // snapshot rather than inventing a location for it.
                    let name = snapshot
                        .record
                        .display_name
                        .clone()
                        .unwrap_or_else(|| key.as_str().to_string());
                    self.record_status(
                        "recovery.available_no_hint",
                        &[("name", &name), ("revision", &revision)],
                    );
                }
            }
            return;
        }
        if let Err(error) = store.discard_recovery(&key) {
            self.record_status("recovery.discard_failed", &[("error", &error_text(&error))]);
        }
    }

    /// Report one snapshot failure per document, then stay quiet.
    ///
    /// The latch is keyed on the document's recovery key and cleared by a
    /// successful write, a successful discard, or a document replacement — so a
    /// repaired store reports again, while a permanently broken one costs one
    /// status line.
    #[cfg(not(target_arch = "wasm32"))]
    fn note_recovery_failure(&self, key: &RecoveryKey, error: &CadError) {
        {
            let mut state = self.recovery.borrow_mut();
            if state.failed_key.as_ref() == Some(key) {
                return;
            }
            state.failed_key = Some(key.clone());
        }
        self.record_status("recovery.failed", &[("error", &error_text(error))]);
    }
}
