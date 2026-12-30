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
//!   field; setting the already-stored value is a no-op (no revision, answer
//!   says nothing was written). A real change is one revision with one
//!   `TableKind::ProjectInfo` dirty mark and no undo step. Answers
//!   `projectinfo.updated`.
//! * `CLEAR <field>`: remove one field; removing the last set field clears the
//!   slot (`None`). One revision and no undo step for a real change. Clearing
//!   an unset field (or a document with no record) is a no-op with zero
//!   writes. Answers `projectinfo.cleared`.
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

use std::sync::Arc;

use cad_db::{ProjectInfoField, ProjectInfoPatch, PROJECT_INFO_VALUE_MAX_CHARS};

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

    /// `PROJECTINFO SET <field> <value...>`: create or update one field.
    fn set_project_info_field(
        &mut self,
        command: &Command,
        field: ProjectInfoField,
        value: &str,
    ) -> CadResult<CommandOutcome> {
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .project_info();
        let mut next = current.clone().unwrap_or_default();
        if next.field(field) == Some(value) {
            return Ok(project_info_outcome(
                "projectinfo.updated",
                format!(
                    "PROJECTINFO: {} is already `{}`; nothing was written",
                    field.key(),
                    value
                ),
            ));
        }
        next.set_field(field, value)
            .map_err(|error| invalid("projectinfo.value", error.to_string()))?;
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_project_info(
            next,
            transaction,
            "PROJECTINFO SET",
        )?;
        Ok(project_info_outcome(
            "projectinfo.updated",
            format!("PROJECTINFO: set {} = `{}`", field.key(), value),
        ))
    }

    /// `PROJECTINFO CLEAR <field>`: remove one set field (clearing the last
    /// field drops the whole table).
    fn clear_project_info_field(
        &mut self,
        command: &Command,
        field: ProjectInfoField,
    ) -> CadResult<CommandOutcome> {
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .project_info();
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
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        Arc::make_mut(&mut document.drawing).apply_project_info_patches(
            std::slice::from_ref(&patch),
            transaction,
            "PROJECTINFO CLEAR",
        )?;
        Ok(project_info_outcome(
            "projectinfo.cleared",
            format!(
                "PROJECTINFO: cleared {}; {remaining} field(s) remain",
                field.key()
            ),
        ))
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
