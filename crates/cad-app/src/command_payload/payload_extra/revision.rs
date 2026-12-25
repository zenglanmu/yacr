//! The typed `REVISION` row-edit payload.
//!
//! The session grammar parses `REVISION ADD <description>`, `REVISION DELETE
//! <label>` and `REVISION CLEAR` into one [`RevisionInput`]; whether the label
//! exists, whether the row budget is full and whether a no-op action is
//! unchanged stay host decisions (`drawing.revision.*`).

/// One parsed `REVISION` action. `action` is the canonical upper-case token
/// (`ADD`/`DELETE`/`CLEAR`); `text` is the trimmed description for `ADD`, the
/// upper-case label for `DELETE`, and empty for `CLEAR`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionInput {
    pub action: String,
    pub text: String,
}
