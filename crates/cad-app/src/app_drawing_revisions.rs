//! `REVISION ADD|DELETE|CLEAR`: the document-level drawing revision rows.
//!
//! A revision row is `{ label, description }`; the label is an assigned
//! uppercase-letter code (`A`, `B`, ... `Z`, `AA`, `AB`, ...) and the description is
//! the user's trimmed, printable text. The rows are **document** metadata (not
//! per sheet) and persist in `tables/drawing-revisions.json` (`.ymodel` minor
//! 80). The static paper table is written separately by `REVISIONTABLE`, so
//! editing a row never rewrites an already inserted table (there is no
//! associative update in this slice).
//!
//! As with the editable BOM row commands, a row edit is **not** an undo patch:
//! it publishes one header-only document revision and its own `ChangeScope`,
//! while an undo of a later `REVISIONTABLE` restores only the paper geometry
//! and leaves the session rows at the last edit. An empty `CLEAR` is a named
//! `unchanged` no-op with no revision bump.

use crate::*;

/// The maximum number of revision rows one document may hold.
pub const REVISION_ROW_CAP: usize = 64;

/// One document-level drawing revision row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionRow {
    pub label: String,
    pub description: String,
}

/// Whether `label` is a canonical revision code: non-empty ASCII uppercase
/// letters only (the base-26 sequence from `A` onward).
pub fn is_valid_revision_label(label: &str) -> bool {
    !label.is_empty()
        && label
            .chars()
            .all(|character| character.is_ascii_uppercase())
}

/// Whether `description` is a non-empty printable revision description.
pub fn is_valid_revision_description(description: &str) -> bool {
    !description.trim().is_empty() && !description.chars().any(char::is_control)
}

/// The next free label after the existing rows' greatest label.
///
/// Bijective base-26 ordering: shorter labels come before longer ones and
/// same-length labels order lexicographically (`Z` -> `AA`, `AZ` -> `BA`,
/// `ZZ` -> `AAA`). An empty row set starts at `A`.
pub fn next_revision_label(rows: &[RevisionRow]) -> String {
    let greatest = rows
        .iter()
        .map(|row| row.label.as_str())
        .max_by(|left, right| (left.len(), *left).cmp(&(right.len(), *right)));
    match greatest {
        Some(label) => increment_revision_label(label),
        None => "A".to_string(),
    }
}

/// Increment one valid uppercase-letter label in bijective base-26.
fn increment_revision_label(label: &str) -> String {
    let mut bytes = label.as_bytes().to_vec();
    for byte in bytes.iter_mut().rev() {
        if *byte < b'Z' {
            *byte += 1;
            return String::from_utf8(bytes).expect("A-Z bytes are valid UTF-8");
        }
        *byte = b'A';
    }
    let mut next = Vec::with_capacity(bytes.len() + 1);
    next.push(b'A');
    next.extend(bytes);
    String::from_utf8(next).expect("A-Z bytes are valid UTF-8")
}

impl RevisionRow {
    /// The persisted `tables/drawing-revisions.json` row.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "label": self.label,
            "description": self.description,
        })
    }

    /// Decode and validate one persisted row.
    ///
    /// A malformed row (non-object, unknown key, invalid label or empty/
    /// control-bearing description) is refused with `drawing.revision_row`
    /// instead of being dropped or guessed.
    pub fn from_json(row: &serde_json::Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "drawing.revision_row: the row is not an object".to_string())?;
        for key in object.keys() {
            if !matches!(key.as_str(), "label" | "description") {
                return Err(format!("drawing.revision_row: unknown key {key:?}"));
            }
        }
        let label = object
            .get("label")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "drawing.revision_row: the row has no string label".to_string())?;
        if !is_valid_revision_label(label) {
            return Err(format!(
                "drawing.revision_row: label {label:?} must be a non-empty uppercase letter string"
            ));
        }
        let description = object
            .get("description")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                format!("drawing.revision_row: revision {label} has no string description")
            })?;
        if !is_valid_revision_description(description) {
            return Err(format!(
                "drawing.revision_row: revision {label} needs a non-empty printable description"
            ));
        }
        Ok(Self {
            label: label.to_string(),
            description: description.to_string(),
        })
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Publish one row edit as a header-only document revision carrying the
/// revision-table `ChangeScope`. No undo record and no drawing copy.
fn publish_revision_edit(
    app: &mut Application,
    command: &Command,
    label: &str,
    code: &str,
    message: String,
) -> CadResult<CommandOutcome> {
    let transaction = crate::app_drawing::next_transaction_id();
    let document = app
        .workspace
        .documents
        .get_mut(&command.document)
        .ok_or_else(|| invalid("drawing.no_document", "no document is open"))?;
    let before = document.revision();
    let after = document.note_header_change();
    let mut scope = cad_db::ChangeScope::default();
    scope.table(cad_db::TableKind::DrawingRevisions);
    scope.header();
    let changeset = cad_db::ChangeSet {
        database: document.drawing.id(),
        before,
        after,
        transaction,
        reason: label.to_string(),
        changes: Vec::new(),
        scope,
    };
    Ok(CommandOutcome {
        objects: Vec::new(),
        changes: Some(Arc::new(changeset)),
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.to_string(),
            message,
        }],
        measurement: None,
        point_report: None,
    })
}

impl Application {
    /// `REVISION ADD <description>` / `REVISION DELETE <label>` / `REVISION CLEAR`.
    pub(crate) fn revision(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Revision(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.revision_payload",
                    "REVISION takes a RevisionInput { action, text } payload",
                ))
            }
        };
        let action = input.action.trim().to_ascii_uppercase();
        match action.as_str() {
            "ADD" => {
                let description = input.text.trim();
                if !is_valid_revision_description(description) {
                    return Err(invalid(
                        "drawing.revision_description",
                        "REVISION ADD needs a non-empty printable description",
                    ));
                }
                if session.revisions.len() >= REVISION_ROW_CAP {
                    return Err(invalid(
                        "drawing.revision.cap",
                        format!("at most {REVISION_ROW_CAP} revision rows are supported"),
                    ));
                }
                if !self.workspace.documents.contains_key(&command.document) {
                    return Err(invalid("drawing.no_document", "no document is open"));
                }
                let label = next_revision_label(&session.revisions);
                session.revisions.push(RevisionRow {
                    label: label.clone(),
                    description: description.to_string(),
                });
                publish_revision_edit(
                    self,
                    command,
                    &format!("REVISION ADD {label}"),
                    "drawing.revision_added",
                    format!(
                        "REVISION ADD: appended revision {label} as row {}",
                        session.revisions.len()
                    ),
                )
            }
            "DELETE" => {
                let label = input.text.trim().to_ascii_uppercase();
                if !is_valid_revision_label(&label) {
                    return Err(invalid(
                        "drawing.revision_label",
                        format!("{label:?} is not a revision label"),
                    ));
                }
                if !self.workspace.documents.contains_key(&command.document) {
                    return Err(invalid("drawing.no_document", "no document is open"));
                }
                let before = session.revisions.len();
                session.revisions.retain(|row| row.label != label);
                if session.revisions.len() == before {
                    return Err(invalid(
                        "drawing.revision_label",
                        format!("revision {label} is not in this document"),
                    ));
                }
                publish_revision_edit(
                    self,
                    command,
                    &format!("REVISION DELETE {label}"),
                    "drawing.revision_deleted",
                    format!("REVISION DELETE: removed revision {label}"),
                )
            }
            "CLEAR" => {
                if !input.text.trim().is_empty() {
                    return Err(invalid(
                        "drawing.revision_argument",
                        "REVISION CLEAR takes no further words",
                    ));
                }
                if session.revisions.is_empty() {
                    return Ok(crate::app_layout::paper_writes::unchanged_outcome(
                        "drawing.revision_unchanged",
                        "REVISION CLEAR: the document has no revision row".to_string(),
                    ));
                }
                if !self.workspace.documents.contains_key(&command.document) {
                    return Err(invalid("drawing.no_document", "no document is open"));
                }
                let removed = session.revisions.len();
                session.revisions.clear();
                publish_revision_edit(
                    self,
                    command,
                    "REVISION CLEAR",
                    "drawing.revision_cleared",
                    format!("REVISION CLEAR: removed {removed} revision row(s)"),
                )
            }
            other => Err(invalid(
                "drawing.revision_argument",
                format!("unknown REVISION action {other:?} (expected ADD, DELETE or CLEAR)"),
            )),
        }
    }
}
