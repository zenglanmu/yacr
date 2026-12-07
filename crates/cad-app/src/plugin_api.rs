//! The plugin API's **read projections** of the one document slot.
//!
//! The plugin/`cad_api_call` surface reports host state back to a caller. The
//! authoritative document stays `cad-db`'s; this module only *projects* the
//! controller's own fields (document id, the session's label, the session mode
//! and the database id/revision) into a plain, transport-agnostic value.
//!
//! Why a separate plain struct: `cad-app` sits **below** `cad-ui-core` (see the
//! layering in the repository architecture gate), so the wire type cannot live
//! here. The shared layer maps [`PluginDocument`] onto its own serializable
//! shape; both carriers then serve the identical JSON.
//!
//! Nothing here mutates state: no transaction, no history entry, no `cad-db`
//! write. A missing document is `None` (the caller answers `cad_waiting`), never
//! a fabricated placeholder document.

use crate::api::SelectionMode;
use crate::host::HostController;
use crate::{ApiOutcome, ApiRequest, ApiTarget, AppMode, EntityEdit};
use cad_domain::{CadError, CadResult, EntityId, ObjectId, Revision};

/// One open document as the plugin API reports it.
///
/// The ids are the decimal spellings of the authoritative identities
/// ([`cad_domain::DocumentId`]/[`cad_domain::DatabaseId`], both `u128`), and the
/// version is the database's revision counter. The strings are pre-rendered here
/// because the wire contract is JSON, not a numeric type with its own precision
/// rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginDocument {
    /// The open document's [`cad_domain::DocumentId`], in decimal.
    pub id: String,
    /// The session's own label for the document.
    ///
    /// This is [`HostController::document_name_hint`] verbatim: the import path
    /// writes the opened file's label and the blank-document path writes the
    /// neutral `untitled` placeholder itself. Nothing is invented here — no path
    /// is synthesized and no `untitled` is added on top of an empty hint.
    pub name: String,
    /// Whether the session is in read-only (`Viewer`) mode.
    pub is_read_only: bool,
    /// The open database's [`cad_domain::DatabaseId`], in decimal.
    pub database_id: String,
    /// The open database's revision, in decimal.
    pub database_version: String,
}

impl HostController {
    /// The plugin API projection of the current document slot.
    ///
    /// `None` when the slot holds no document ([`HostController::drawing`]) —
    /// the honest answer for "nothing is open", never an empty document. The
    /// read-only flag is the **session mode** ([`HostController::mode`]), not a
    /// UI setting: `Viewer` is the one read-only mode this build has.
    pub fn plugin_document(&self) -> Option<PluginDocument> {
        let drawing = self.drawing()?;
        Some(PluginDocument {
            id: self.document_id.0.to_string(),
            name: self.document_name_hint.clone(),
            is_read_only: self.mode() == AppMode::Viewer,
            database_id: drawing.id().0.to_string(),
            database_version: drawing.revision().0.to_string(),
        })
    }

    /// Execute one plugin `transaction.commit` request.
    ///
    /// The **one** commit path: [`crate::Application::execute_api`] validates the
    /// batch on a private candidate, allocates ids, records one undo step and only
    /// then publishes the new database. Nothing here writes `cad-db` directly and
    /// there is no second document state.
    ///
    /// The caller (the shared wire layer) maps this request's JSON onto
    /// [`EntityEdit`] values and maps the result back; this method owns the
    /// target/revision/revision-conflict rules the application enforces.
    pub fn plugin_commit(
        &mut self,
        expected_revision: Revision,
        edits: Vec<EntityEdit>,
    ) -> CadResult<ApiOutcome> {
        let drawing = self
            .drawing()
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let target = ApiTarget {
            document: self.document_id,
            database: drawing.id(),
            viewport: self.viewport_id,
        };
        let outcome = self.application.execute_api(
            &mut self.session,
            target,
            ApiRequest::Commit {
                expected_revision,
                edits,
            },
        )?;
        // A plugin commit is a real document write, so its scope joins the same
        // accumulated dirty set the command path feeds (ADR-0037 D8/D12 Phase 2).
        // `execute_api` is the one commit path; nothing is written when it fails.
        if let Some(changes) = &outcome.changes {
            self.note_change_scope(&changes.scope);
        }
        Ok(outcome)
    }

    /// Execute one SQL script through the in-memory SQL engine (plugin
    /// `DatabaseServices.database.sql`).
    ///
    /// The engine stages writes in a per-document scratch transaction; `COMMIT`
    /// replays the diff as one revision and one undo step. The returned
    /// [`crate::SqlExecution`] carries the per-statement answers and the dirty
    /// scope this commit created, which is accumulated on the controller exactly
    /// like a plugin commit's scope so the next `SAVE` writes the changed shards.
    /// No archive is written here.
    pub fn plugin_sql(
        &mut self,
        database: Option<u128>,
        sql: &str,
        params: &crate::sql::SqlParams,
    ) -> CadResult<crate::SqlExecution> {
        let execution = self
            .application
            .execute_sql(&mut self.session, database, sql, params)?;
        self.note_change_scope(&execution.scope);
        Ok(execution)
    }

    /// Replace the session selection with the given object ids (plugin
    /// `EditorInput.editor.setSelection`).
    ///
    /// The ids are validated against the open drawing and the active space
    /// **before** the application path runs, so a caller gets the stable
    /// `cad_api.unknown_object: <id>` / `api.invalid_argument: objectIds.space`
    /// marker instead of a generic command error. An empty list is the real
    /// "clear the selection".
    pub fn plugin_select_ids(&mut self, ids: Vec<ObjectId>) -> CadResult<ApiOutcome> {
        let target = {
            let drawing = self
                .drawing()
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let active_space = self.session.active_space.clone();
            for id in &ids {
                let entity = drawing.entity(EntityId(id.0)).ok_or_else(|| {
                    CadError::InvalidInput(format!("cad_api.unknown_object: {}", id.0))
                })?;
                if entity.space != active_space {
                    return Err(CadError::InvalidInput(format!(
                        "api.invalid_argument: objectIds.space: {}",
                        id.0
                    )));
                }
            }
            ApiTarget {
                document: self.document_id,
                database: drawing.id(),
                viewport: self.viewport_id,
            }
        };
        self.application.execute_api(
            &mut self.session,
            target,
            ApiRequest::SelectByObjectIds {
                ids,
                mode: SelectionMode::Replace,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NewEntity;
    use cad_domain::Point3;

    fn controller() -> HostController {
        HostController::with_demo_document([800.0, 600.0]).expect("the demo document opens")
    }

    #[test]
    fn the_projection_is_the_controllers_own_values() {
        let controller = controller();
        let drawing = controller.drawing().expect("a demo document");
        let projected = controller.plugin_document().expect("a document is open");
        assert_eq!(projected.id, controller.document_id.0.to_string());
        assert_eq!(projected.name, "yacr-demo");
        assert_eq!(projected.database_id, drawing.id().0.to_string());
        assert_eq!(projected.database_version, drawing.revision().0.to_string());
        assert!(!projected.is_read_only, "a fresh session is work mode");
    }

    #[test]
    fn viewer_mode_is_read_only_and_work_mode_is_not() {
        let mut controller = controller();
        controller
            .set_mode(AppMode::Viewer)
            .expect("the switch is a command");
        assert!(
            controller
                .plugin_document()
                .expect("a document is open")
                .is_read_only
        );
        controller
            .set_mode(AppMode::Work)
            .expect("the switch is a command");
        assert!(
            !controller
                .plugin_document()
                .expect("a document is open")
                .is_read_only
        );
    }

    #[test]
    fn the_version_and_label_follow_the_document_slot() {
        let mut controller = controller();
        let before = controller.plugin_document().expect("a document is open");
        assert_eq!(before.name, "yacr-demo");
        controller
            .new_blank_document()
            .expect("a blank document replaces the demo");
        let after = controller.plugin_document().expect("a document is open");
        assert_eq!(
            after.name, "untitled",
            "the blank path writes its own label; it is the session's, not ours"
        );
        let drawing = controller.drawing().expect("a document");
        assert_eq!(after.database_id, drawing.id().0.to_string());
        assert_eq!(after.database_version, drawing.revision().0.to_string());
    }

    #[test]
    fn a_plugin_commit_goes_through_the_one_api_path() {
        let mut controller = controller();
        let drawing = controller.drawing().expect("a demo document");
        let layer = drawing
            .layers()
            .find(|layer| layer.name == "0")
            .map(|layer| layer.id)
            .expect("the demo drawing has layer 0");
        let expected = drawing.revision();
        let edits = vec![EntityEdit::Insert {
            layer,
            space: controller.active_space(),
            entity: NewEntity::Line {
                start: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                end: Point3 {
                    x: 10.0,
                    y: 5.0,
                    z: 0.0,
                },
            },
        }];
        let outcome = controller
            .plugin_commit(expected, edits)
            .expect("the commit applies");
        assert_eq!(outcome.created.len(), 1, "one insert created one entity");
        let after = controller.drawing().expect("a document").revision();
        assert_eq!(after.0, expected.0 + 1, "one commit, one revision");
    }

    #[test]
    fn a_stale_plugin_commit_is_the_application_stale_result() {
        let mut controller = controller();
        let expected = controller.drawing().expect("a demo document").revision();
        let error = controller
            .plugin_commit(Revision(expected.0 + 1), Vec::new())
            .expect_err("a stale expected revision is refused");
        assert!(matches!(error, CadError::StaleResult), "{error:?}");
    }

    #[test]
    fn no_document_projects_nothing() {
        let mut controller = controller();
        controller
            .close_document()
            .expect("closing the open document is a real state change");
        assert!(controller.plugin_document().is_none());
    }
}
