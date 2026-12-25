//! Tier predicate for the persisted drawing revision rows (`.ymodel` minor 80).
//!
//! Kept in its own module so the other snapshot files stay inside the code-size
//! gate. The writer omits an empty table, so a present non-empty row set is the
//! only evidence of the tier.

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
}
