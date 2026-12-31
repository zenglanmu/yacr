//! `PROJECTINFO LIST|SET|CLEAR`: document-level project information
//! (`tables/project-info.json`, `.ymodel` minor 114).
//!
//! A project-information record is one JSON object holding the seven optional
//! string fields `name`, `number`, `client`, `address`, `status`, `issue_date`
//! and `author` (the `cad-db` codec owns that shape and its validation).
//!
//! # Actions
//!
//! * `SET <field> <value...>`: the field token is matched ASCII
//!   case-insensitively against the seven canonical field names
//!   (`projectinfo.field`); the remaining tokens joined by one space form the
//!   value, trimmed to `1..=256` characters without control characters
//!   (`projectinfo.value`). Setting a field creates the table or updates the
//!   field; setting the already-stored value is a no-op when every title row
//!   already reads it (no revision, answer says nothing was written). A real
//!   table change is one revision with one `TableKind::ProjectInfo` dirty mark
//!   and no undo step; the title-block sync below is the separate entity
//!   transaction. Answers `projectinfo.updated`.
//! * `CLEAR <field>`: remove one field; removing the last set field clears the
//!   slot (`None`). The table write is one revision and no undo step; the
//!   title-block sync below is the separate entity transaction. Clearing an
//!   unset field (or a document with no record) is a no-op with zero writes.
//!   Answers `projectinfo.cleared`.
//! * `LIST` (also the bare `PROJECTINFO`): read-only report of the set fields
//!   in fixed field order (`field = value`); an absent record reports that no
//!   project information is stored. No table change and no revision. Answers
//!   `projectinfo.listed`.
//!
//! The action word is matched case-insensitively. A payload that is not this
//! command or whose action/field/value shape does not match the action refuses
//! `projectinfo.payload`; an unknown action refuses `projectinfo.action`.
//! Every refusal happens before the document is touched.
//!
//! # Undo
//!
//! The project-information table is document settings in the same `cad-db`
//! side-table family as the keynote-library and view-filter tables; SET/CLEAR
//! raise one revision and record no undo step (`cad_history` owns the future
//! per-table patch lane; `ProjectInfoPatch` /
//! `apply_project_info_patches` exist for it). LIST touches nothing.
//!
//! # Title-block sync
//!
//! `SET` also rewrites every sheet's matching title-block TEXT row (`name` →
//! `Project`, `number` → `ProjectNumber`, `client` → `Client`, `issue_date` →
//! `IssueDate`, `author` → `Author`; `address`/`status` have no title field and
//! only touch the table). `CLEAR` restores the matching rows to
//! `DrawingTitleField::default_text`. Layouts without that anchor (older sheets
//! missing newer fields) are skipped and never backfilled; other title fields
//! and other text rows are untouched. The sync is **one** entity transaction
//! across all sheets: one extra revision and one undo step when at least one
//! row changes, and no empty entity transaction when nothing changes. The
//! project-information table write keeps its historical semantics (its own
//! revision, no undo step), so a `SET`/`CLEAR` that also syncs title text
//! advances the document revision twice and `UNDO` restores the title text
//! while the project-information table stays at the new value; `REDO` rewrites
//! the title text again.

use std::sync::Arc;

use cad_db::{
    ChangeSet, DbEntity, DrawingDatabase, ProjectInfoField, ProjectInfoPatch,
    PROJECT_INFO_VALUE_MAX_CHARS,
};
use cad_domain::{EntityId, TransactionId};

use super::*;

impl Application {
    /// Apply one `PROJECTINFO ...` command.
    pub(crate) fn project_info(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ProjectInfo(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "projectinfo.payload",
                    "PROJECTINFO takes LIST, SET <field> <value...> or CLEAR <field>",
                ))
            }
        };
        let action = input.action.trim().to_ascii_uppercase();
        match action.as_str() {
            "SET" => {
                let raw_field = input.field.as_deref().ok_or_else(|| {
                    invalid(
                        "projectinfo.payload",
                        "PROJECTINFO SET takes a field and a value",
                    )
                })?;
                let raw_value = input.value.as_deref().ok_or_else(|| {
                    invalid(
                        "projectinfo.payload",
                        "PROJECTINFO SET takes a field and a value",
                    )
                })?;
                let field = validate_field(raw_field)?;
                let value = validate_value(raw_value)?;
                self.set_project_info_field(command, field, &value)
            }
            "CLEAR" => {
                if input.value.is_some() {
                    return Err(invalid(
                        "projectinfo.payload",
                        "PROJECTINFO CLEAR takes only a field",
                    ));
                }
                let raw_field = input.field.as_deref().ok_or_else(|| {
                    invalid("projectinfo.payload", "PROJECTINFO CLEAR needs a field")
                })?;
                let field = validate_field(raw_field)?;
                self.clear_project_info_field(command, field)
            }
            "LIST" | "" => {
                if input.field.is_some() || input.value.is_some() {
                    return Err(invalid(
                        "projectinfo.payload",
                        "PROJECTINFO LIST takes no arguments",
                    ));
                }
                self.list_project_info(command)
            }
            _ => Err(invalid(
                "projectinfo.action",
                format!(
                    "unknown PROJECTINFO action {:?}; expected LIST, SET or CLEAR",
                    input.action
                ),
            )),
        }
    }

    /// `PROJECTINFO SET <field> <value...>`: create or update one field and
    /// synchronise every sheet's matching title-block text.
    ///
    /// The table write keeps its historical semantics (one revision, no undo
    /// step). The title-block sync is one entity transaction over all sheets
    /// (one more revision and one undo step only when a TEXT row really
    /// changes); no matching anchor means no entity transaction at all.
    fn set_project_info_field(
        &mut self,
        command: &Command,
        field: ProjectInfoField,
        value: &str,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let current = drawing.project_info();
        let mut next = current.clone().unwrap_or_default();
        let info_changed = next.field(field) != Some(value);
        if info_changed {
            next.set_field(field, value)
                .map_err(|error| invalid("projectinfo.value", error.to_string()))?;
        }
        let title_patches =
            crate::drawing_title::project_info_title_patches(&drawing, field, Some(value));
        if !info_changed && title_patches.is_empty() {
            return Ok(project_info_outcome(
                "projectinfo.updated",
                format!(
                    "PROJECTINFO: {} is already `{}`; nothing was written",
                    field.key(),
                    value
                ),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = drawing;
        let mut change_sets = Vec::new();
        if info_changed {
            change_sets.push(candidate.apply_project_info(next, transaction, "PROJECTINFO SET")?);
        }
        let undo_patches = apply_title_sync(
            &mut candidate,
            transaction,
            "PROJECTINFO SET",
            &title_patches,
            &mut change_sets,
        )?;
        let changes = merge_change_sets(change_sets);
        let mut message = if info_changed {
            format!("PROJECTINFO: set {} = `{}`", field.key(), value)
        } else {
            format!("PROJECTINFO: {} is already `{}`", field.key(), value)
        };
        if !title_patches.is_empty() {
            message.push_str(&format!(
                "; synced {} title block field(s)",
                title_patches.len()
            ));
        }
        self.publish_project_info_candidate(
            document_id,
            candidate,
            transaction,
            &title_patches,
            undo_patches,
            changes,
            "projectinfo.updated",
            message,
        )
    }

    /// `PROJECTINFO CLEAR <field>`: remove one set field (clearing the last
    /// field drops the whole table) and restore every sheet's matching
    /// title-block text to its default.
    fn clear_project_info_field(
        &mut self,
        command: &Command,
        field: ProjectInfoField,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let current = drawing.project_info();
        let Some(current) = current else {
            return Ok(project_info_outcome(
                "projectinfo.cleared",
                format!(
                    "PROJECTINFO: {} is not set; nothing was written",
                    field.key()
                ),
            ));
        };
        if current.field(field).is_none() {
            return Ok(project_info_outcome(
                "projectinfo.cleared",
                format!(
                    "PROJECTINFO: {} is not set; nothing was written",
                    field.key()
                ),
            ));
        }
        let mut next = current.clone();
        next.clear_field(field);
        let remaining = next.field_count();
        let after = if next.is_empty() { None } else { Some(next) };
        let patch = ProjectInfoPatch {
            before: Some(current),
            after,
        };
        let title_patches = crate::drawing_title::project_info_title_patches(&drawing, field, None);
        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = drawing;
        let mut change_sets = vec![candidate.apply_project_info_patches(
            std::slice::from_ref(&patch),
            transaction,
            "PROJECTINFO CLEAR",
        )?];
        let undo_patches = apply_title_sync(
            &mut candidate,
            transaction,
            "PROJECTINFO CLEAR",
            &title_patches,
            &mut change_sets,
        )?;
        let changes = merge_change_sets(change_sets);
        let mut message = format!(
            "PROJECTINFO: cleared {}; {remaining} field(s) remain",
            field.key()
        );
        if !title_patches.is_empty() {
            message.push_str(&format!(
                "; reset {} title block field(s)",
                title_patches.len()
            ));
        }
        self.publish_project_info_candidate(
            document_id,
            candidate,
            transaction,
            &title_patches,
            undo_patches,
            changes,
            "projectinfo.cleared",
            message,
        )
    }

    /// Publish a candidate carrying the project-information write and/or the
    /// title-block entity transaction.
    ///
    /// A step that rewrote title text is recorded as one undo record (the
    /// entity transaction); a table-only write keeps the historical no-undo
    /// path and records nothing. The outcome reports the combined change span
    /// of the writes that actually happened and the rewritten title entities.
    #[allow(clippy::too_many_arguments)]
    fn publish_project_info_candidate(
        &mut self,
        document_id: DocumentId,
        candidate: DrawingDatabase,
        transaction: TransactionId,
        title_patches: &[crate::drawing_title::ProjectInfoTitlePatch],
        undo_patches: Vec<cad_history::DrawingPatch>,
        changes: Option<Arc<ChangeSet>>,
        code: &str,
        message: String,
    ) -> CadResult<CommandOutcome> {
        if undo_patches.is_empty() {
            let document = self
                .workspace
                .documents
                .get_mut(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            document.drawing = Arc::new(candidate);
        } else {
            self.publish_candidate(
                document_id,
                candidate,
                DrawingUndoRecord {
                    transaction,
                    label: "projectinfo".into(),
                    patches: undo_patches,
                    block_patches: Vec::new(),
                    layer_patches: Vec::new(),
                    style_patches: Vec::new(),
                    dim_style_patches: Vec::new(),
                    mleader_style_patches: Vec::new(),
                    layout_patches: Vec::new(),
                    merge_key: None,
                },
            )?;
        }
        Ok(CommandOutcome {
            objects: title_patches
                .iter()
                .map(|patch| ObjectId(patch.after.id.0))
                .collect(),
            changes,
            diagnostics: vec![Diagnostic {
                object: None,
                code: code.into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `PROJECTINFO LIST`: read-only report of the stored fields.
    fn list_project_info(&self, command: &Command) -> CadResult<CommandOutcome> {
        let rows = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .project_info()
            .map(|info| info.listed_rows())
            .unwrap_or_default();
        let message = if rows.is_empty() {
            "PROJECTINFO: no project information is stored in this document".to_string()
        } else {
            format!("PROJECTINFO: {} field(s): {}", rows.len(), rows.join(", "))
        };
        Ok(project_info_outcome("projectinfo.listed", message))
    }
}

fn validate_field(raw: &str) -> CadResult<ProjectInfoField> {
    let token = raw.trim();
    if token.is_empty() || token.chars().any(char::is_whitespace) || has_control_character(token) {
        return Err(invalid(
            "projectinfo.field",
            format!(
                "a project information field must be one token of name, number, client, \
                 address, status, issue_date or author, got {:?}",
                raw
            ),
        ));
    }
    ProjectInfoField::parse(token).ok_or_else(|| {
        invalid(
            "projectinfo.field",
            format!(
                "unknown project information field {:?}; expected name, number, client, \
                 address, status, issue_date or author",
                raw
            ),
        )
    })
}

fn validate_value(raw: &str) -> CadResult<String> {
    let value = raw.trim();
    if value.is_empty()
        || value.chars().count() > PROJECT_INFO_VALUE_MAX_CHARS
        || has_control_character(value)
    {
        return Err(invalid(
            "projectinfo.value",
            format!(
                "a project information value must be 1..={PROJECT_INFO_VALUE_MAX_CHARS} \
                 characters without control characters, got {:?}",
                raw
            ),
        ));
    }
    Ok(value.to_string())
}

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

fn invalid(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn project_info_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}

/// Apply every title-block TEXT rewrite in one entity transaction on
/// `candidate`, appending its change set and returning the undo patches for
/// the history record (empty when there is nothing to sync).
fn apply_title_sync(
    candidate: &mut DrawingDatabase,
    transaction: TransactionId,
    reason: &str,
    patches: &[crate::drawing_title::ProjectInfoTitlePatch],
    change_sets: &mut Vec<ChangeSet>,
) -> CadResult<Vec<cad_history::DrawingPatch>> {
    if patches.is_empty() {
        return Ok(Vec::new());
    }
    let entity_changes: Vec<(EntityId, Option<DbEntity>)> = patches
        .iter()
        .map(|patch| (patch.after.id, Some(patch.after.clone())))
        .collect();
    change_sets.push(candidate.apply_drawing_changes(reason, transaction, entity_changes)?);
    Ok(patches
        .iter()
        .map(|patch| {
            drawing_patch(
                patch.before.id,
                Some(patch.before.clone()),
                Some(patch.after.clone()),
            )
        })
        .collect())
}

/// Fold the command's validated write spans (the project-information table
/// revision and, when present, the title-text entity transaction) into one
/// reported [`ChangeSet`] so the host's dirty scope covers both halves.
fn merge_change_sets(change_sets: Vec<ChangeSet>) -> Option<Arc<ChangeSet>> {
    let mut iter = change_sets.into_iter();
    let mut merged = iter.next()?;
    for next in iter {
        merged.after = next.after;
        merged.changes.extend(next.changes);
        merged.scope.merge(&next.scope);
    }
    Some(Arc::new(merged))
}
