//! Dirty tracking for the session-owned file-level `.ymodel` settings.
//!
//! The 13 file-level system variables, the named UCS table, the `MLSTYLE`
//! multiline style table, the named layer-state store and the named page-setup
//! library live on [`SessionState`] while a document is open; the `.ymodel` header is written
//! from them by [`crate::host::SnapshotInput::build`] and restored by
//! [`crate::host::HostController::install_snapshot`]. Changing one of them is a
//! document edit (AutoCAD marks the drawing modified), so this module notices
//! the change and marks the document dirty with the existing header-only
//! mechanism (`note_header_change` + `ChangeScope::header`) instead of
//! inventing a second revision bookkeeping path.
//!
//! The baseline sits on [`crate::persistence::DocumentHeaderMetadata`], is
//! seeded by open/new/import, rebased after the host re-seeds user interaction
//! preferences, and matched to the live session after a durable save.

use super::*;

impl HostController {
    fn document_revision(&self) -> Option<cad_domain::Revision> {
        self.application
            .workspace
            .documents
            .get(&self.document_id)
            .map(|document| document.revision())
    }

    /// Compare the live session settings with the document's baseline and, when
    /// they differ, update the baseline and mark the header dirty.
    ///
    /// `note_revision` is false only when the command that just ran already
    /// advanced the document revision through a real database change; in that
    /// case the edit is already dirty and only the baseline needs to move.
    fn sync_file_settings_inner(&mut self, note_revision: bool) -> bool {
        let current_settings = self.session.persisted_file_settings();
        let current_named = self.session.persisted_named_ucs();
        let current_styles = self.session.persisted_multiline_styles();
        let current_layer_states = self.session.persisted_layer_states();
        let current_page_setups = self.session.persisted_page_setups();
        let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        else {
            return false;
        };
        if document.persistence.header.file_settings == current_settings
            && document.persistence.header.named_ucs == current_named
            && document.persistence.header.multiline_styles == current_styles
            && document.persistence.header.layer_states == current_layer_states
            && document.persistence.header.page_setups == current_page_setups
        {
            return false;
        }
        document.persistence.header.file_settings = current_settings;
        document.persistence.header.named_ucs = current_named;
        document.persistence.header.multiline_styles = current_styles;
        document.persistence.header.layer_states = current_layer_states;
        document.persistence.header.page_setups = current_page_setups;
        if note_revision {
            document.note_header_change();
        }
        let mut scope = cad_db::ChangeScope::default();
        scope.header();
        self.dirty_scope.merge(&scope);
        true
    }

    /// Mark the document dirty when a session file-level setting or the named
    /// UCS table changed since the last open/save/note.
    ///
    /// Returns `true` when a change was recorded. This is the entry point for
    /// callers that mutate `session.drafting_extras`/`session.ucs` directly
    /// (for example the host's command-line argument path or recovery tick).
    pub fn sync_file_settings_dirty(&mut self) -> bool {
        self.sync_file_settings_inner(true)
    }

    /// Post-command wrapper: only add a header-only revision when the command
    /// itself did not advance the document revision.
    pub(crate) fn sync_file_settings_after_command(
        &mut self,
        revision_before: Option<cad_domain::Revision>,
    ) -> bool {
        let drawing_changed = revision_before != self.document_revision();
        self.sync_file_settings_inner(!drawing_changed)
    }

    /// Adopt the live session settings as the baseline without marking the
    /// document dirty.
    ///
    /// Used after the host re-seeds the user interaction preferences into a
    /// fresh session (New/Open/import): the seeded values are the document's
    /// starting point, not an edit. For an opened archive that carried its own
    /// `file_settings` block the seed is skipped, so this is a no-op.
    pub fn rebase_file_settings_baseline(&mut self) -> bool {
        let current_settings = self.session.persisted_file_settings();
        let current_named = self.session.persisted_named_ucs();
        let current_styles = self.session.persisted_multiline_styles();
        let current_layer_states = self.session.persisted_layer_states();
        let current_page_setups = self.session.persisted_page_setups();
        let Some(document) = self
            .application
            .workspace
            .documents
            .get_mut(&self.document_id)
        else {
            return false;
        };
        let changed = document.persistence.header.file_settings != current_settings
            || document.persistence.header.named_ucs != current_named
            || document.persistence.header.multiline_styles != current_styles
            || document.persistence.header.layer_states != current_layer_states
            || document.persistence.header.page_setups != current_page_setups;
        document.persistence.header.file_settings = current_settings;
        document.persistence.header.named_ucs = current_named;
        document.persistence.header.multiline_styles = current_styles;
        document.persistence.header.layer_states = current_layer_states;
        document.persistence.header.page_setups = current_page_setups;
        changed
    }

    /// Re-apply the file settings and named UCS stored in the open document's
    /// header to the live session and adopt them as the baseline.
    ///
    /// Returns `false` when no document is open.
    pub fn restore_file_settings_from_document(&mut self) -> bool {
        let Some(document) = self.application.workspace.documents.get(&self.document_id) else {
            return false;
        };
        let settings = document.drawing.file_settings().clone();
        let named = document.drawing.named_ucs().to_vec();
        let styles = document.drawing.multiline_styles().clone();
        let layer_states = document.drawing.layer_states().clone();
        let page_setups = document.drawing.page_setups().clone();
        self.session.restore_file_settings(&settings);
        self.session.restore_named_ucs(named);
        self.session.restore_multiline_styles(&styles);
        self.session.restore_layer_states(&layer_states);
        self.session.restore_page_setups(&page_setups);
        self.rebase_file_settings_baseline();
        true
    }
}
