#![allow(unused_imports, unused_macros)]
use super::*;

impl HostController {
    /// Replace the document's unit context (ADR-0037 D9).
    ///
    /// This is a **document-header** change, not scene geometry: the units live
    /// on the `Document` slot, so [`Document::note_header_change`] raises the
    /// document revision offset and only `document.json` becomes dirty. The
    /// drawing `Arc` is not replaced, so a large document pays no O(document)
    /// copy just to change its display units. The session generation advances the
    /// same way a view/command outcome does, so a host republishes its snapshot
    /// instead of showing the previous units.
    ///
    /// Identical units are a **no-op**: no revision, no generation bump, no
    /// status. A caller that re-applies the configured units (for example after
    /// an open) must not manufacture an edit.
    pub fn set_units(&mut self, units: cad_domain::UnitContext) -> CadResult<()> {
        let changed = {
            let document = self
                .application
                .workspace
                .documents
                .get_mut(&self.document_id)
                .ok_or_else(|| CadError::InvalidInput("no document is open".into()))?;
            if document.units == units {
                return Ok(());
            }
            document.units = units;
            document.note_header_change();
            true
        };
        if changed {
            let mut scope = cad_db::ChangeScope::default();
            scope.header();
            self.dirty_scope.merge(&scope);
            self.session.generation = self.session.generation.saturating_add(1);
            // The document slot is the authority; this is the host's own status
            // line (not a catalog key), like `install_snapshot`'s "opened …".
            let unit_label = self
                .application
                .workspace
                .documents
                .get(&self.document_id)
                .map(|document| document.units.label().to_string())
                .unwrap_or_else(|| "drawing units".to_string());
            self.last_status = format!("units changed: display in {unit_label}");
        }
        Ok(())
    }

    /// The current document's persistence state, if a document is open.
    pub fn persistence(&self) -> Option<&crate::PersistenceState> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| &document.persistence)
    }

    /// Accumulate one commit's [`cad_db::ChangeScope`] into this document's
    /// unsaved dirty set (ADR-0037 D8/D12 Phase 2).
    ///
    /// Merge is a union, so a commit reachable through both the outer outcome and
    /// a traced command may be noted twice without changing the answer. Hosts
    /// call this for publishes that bypass the wrappers below (the engine request
    /// funnel), so there is one accumulated set rather than per-path copies.
    pub fn note_change_scope(&mut self, scope: &cad_db::ChangeScope) {
        self.dirty_scope.merge(scope);
    }

    /// The dirty set accumulated since the last save/open/close.
    ///
    /// Read-only: the saver clones this as the `dirty` half of the archive write.
    /// It is empty right after a durable save, an open, a New or a Close.
    pub fn dirty_scope(&self) -> &cad_db::ChangeScope {
        &self.dirty_scope
    }

    /// Mark the host-owned report/vendor tables dirty after an import publish.
    ///
    /// `tables/compat.json`, `tables/sources.json` and `tables/vendor.json` are
    /// written from the `Document` slot, not from `cad-db`, so no database commit
    /// would otherwise name them. Called **after**
    /// [`HostController::reset_for_new_content`], which clears the accumulated
    /// scope because it described the replaced document.
    pub(crate) fn mark_import_metadata_dirty(&mut self) {
        self.dirty_scope.table(cad_db::TableKind::Compat);
        self.dirty_scope.table(cad_db::TableKind::Sources);
        self.dirty_scope.table(cad_db::TableKind::Vendor);
    }

    /// Append one export report to the document's persisted compatibility table.
    ///
    /// Called by the Save As funnel **after** the exported file is durable
    /// (`crates/cad-host/src/save.rs`), so the report of the file just written
    /// travels with the document the next time its `.ymodel` archive is saved.
    /// It is metadata about a projection, not document content: a failure to
    /// record must never fail the save that already wrote its bytes.
    ///
    /// Only the newest [`MAX_EXPORT_RECORDS`] rows are retained: repeated exports
    /// would otherwise grow the document (and its archive) without bound. The
    /// oldest rows are dropped first, so the table stays a bounded recent history
    /// rather than an ever-growing log.
    ///
    /// Returns an explicit error when no document is open: silently dropping the
    /// record would claim the report was persisted.
    pub fn record_export_report(&mut self, report: &CompatReport) -> CadResult<()> {
        let record = report_json::compat_report_to_json(report);
        let document = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
            .ok_or_else(|| CadError::InvalidInput("no document is open".into()))?;
        document.compat.push(record);
        // Bounded **export** history: keep every import record (the document's
        // provenance) and only the newest `MAX_EXPORT_RECORDS` export rows.
        // `retain` walks front to back, so the oldest export rows go first.
        let is_export = |row: &serde_json::Value| {
            row.get("direction").and_then(serde_json::Value::as_str) == Some("export")
        };
        let export_rows = document.compat.iter().filter(|row| is_export(row)).count();
        let mut excess = export_rows.saturating_sub(MAX_EXPORT_RECORDS);
        if excess > 0 {
            document.compat.retain(|row| {
                if excess > 0 && is_export(row) {
                    excess -= 1;
                    false
                } else {
                    true
                }
            });
        }
        self.dirty_scope.table(cad_db::TableKind::Compat);
        Ok(())
    }

    /// Record that the document's file now holds `saved` (D12 step 5).
    ///
    /// Called only after the bytes are durably on disk. The import baseline
    /// (`open_revision`) is deliberately untouched: it never advances across
    /// saves, or the L0 passthrough predicate would become satisfiable again
    /// (D2).
    ///
    /// Clearing the accumulated dirty scope here — together with
    /// [`HostController::record_saved_archive`]'s retained bytes — is what makes
    /// "the file holds this and there is nothing outstanding" one atomic fact;
    /// a write failure must never reach this method (ADR-0037 D8/D12 Phase 2).
    pub fn mark_saved(
        &mut self,
        saved: Revision,
        document_uuid: Option<String>,
        foreign_entries: Vec<String>,
    ) {
        // The bytes just written carry the current session file-level settings,
        // named UCS table, `MLSTYLE` table, named layer states and the named
        // page-setup library (SnapshotInput overrides the header from the
        // session); adopting them as the baseline makes the document clean
        // without a second sync.
        let file_settings = self.session.persisted_file_settings();
        let named_ucs = self.session.persisted_named_ucs();
        let multiline_styles = self.session.persisted_multiline_styles();
        let layer_states = self.session.persisted_layer_states();
        let page_setups = self.session.persisted_page_setups();
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            document.persistence.saved_revision = saved;
            document.persistence.document_uuid = document_uuid;
            document.persistence.foreign_entries = foreign_entries;
            document.persistence.header.file_settings = file_settings;
            document.persistence.header.named_ucs = named_ucs;
            document.persistence.header.multiline_styles = multiline_styles;
            document.persistence.header.layer_states = layer_states;
            document.persistence.header.page_setups = page_setups;
        }
        self.dirty_scope = cad_db::ChangeScope::default();
    }

    /// Record the save instant the durable write carried.
    ///
    /// Called only after the archive bytes are on disk, with the same instant
    /// the snapshot was encoded with, so the live `TIME`/`EDITTIME` report and
    /// the archive cannot disagree. Persistence metadata only: no revision, no
    /// `ChangeSet`, no undo step and no dirty scope.
    pub fn record_document_saved_at(&mut self, saved_at: u64) {
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            Arc::make_mut(&mut document.drawing).record_document_saved_at(saved_at);
        }
    }

    /// Retain the bytes just committed to the document's own file.
    ///
    /// They become the base of the next save: its live entries are the ones a
    /// narrowed write keeps and its unknown entries are copied through. Never
    /// the save target — a Save As carries these bytes forward instead of
    /// adopting the destination file's contents (ADR-0037 D8/D11/D12 Phase 2).
    ///
    /// Called only after the same durable write as [`HostController::mark_saved`].
    pub fn record_saved_archive(&mut self, bytes: Arc<[u8]>) {
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            document.persistence.archive_bytes = Some(bytes);
        }
    }

    /// Record the `sha256` of the bytes the document was last opened from or
    /// saved to, so the next in-place save can detect an external edit.
    pub fn set_source_sha256(&mut self, source_sha256: Option<String>) {
        if let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        {
            document.persistence.source_sha256 = source_sha256;
        }
    }

    /// Whether the open document changed since its last save (D12).
    ///
    /// A closed document has no persistence state and is never dirty.
    pub fn is_dirty(&self) -> bool {
        let Some(document) = self.application.workspace.documents.get(&self.document_id) else {
            return false;
        };
        if document.persistence.is_dirty(document.revision()) {
            return true;
        }
        // The session is the live owner of the file-level settings, the named
        // UCS table and the `MLSTYLE` table; even a direct session write that
        // bypassed the command wrappers makes the document dirty. The sync
        // before save and recovery turns that into the header-only revision.
        document.persistence.header.file_settings != self.session.persisted_file_settings()
            || document.persistence.header.named_ucs != self.session.persisted_named_ucs()
            || document.persistence.header.multiline_styles
                != self.session.persisted_multiline_styles()
    }
}
