//! Tier predicates for the persisted drawing revision rows (`.ymodel` minor
//! 80) and their optional date/approver details (minor 84).
//!
//! Kept in its own module so the other snapshot files stay inside the code-size
//! gate. The writer omits an empty table, so a present non-empty row set is the
//! only evidence of the minor-80 tier; a non-empty `date`/`approved` key is the
//! evidence of the minor-84 tier.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether this document carries drawing revision rows
    /// (`tables/drawing-revisions.json`, minor 80).
    pub fn has_drawing_revisions(&self) -> bool {
        self.tables
            .get(TableKind::DrawingRevisions)
            .is_some_and(|rows| !rows.is_empty())
    }

    /// Whether any drawing revision row carries a non-empty `date` or
    /// `approved` token (`tables/drawing-revisions.json`, minor 84).
    pub fn has_revision_details(&self) -> bool {
        self.tables
            .get(TableKind::DrawingRevisions)
            .is_some_and(|rows| {
                rows.iter().any(|row| {
                    ["date", "approved"].iter().any(|key| {
                        row.get(*key)
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|text| !text.is_empty())
                    })
                })
            })
    }
}
