//! Tier predicate for the persisted `DRAWVIEW ... ROTATE <deg>` records
//! (`.ymodel` minor 99, `tables/drawing-view-rotations.json`).
//!
//! Kept in its own module so the other snapshot files stay inside the code-size
//! gate. The writer omits an empty table, so a present non-empty row set is the
//! only evidence of the minor-99 tier.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether this document carries persisted DRAWVIEW rotation rows
    /// (`tables/drawing-view-rotations.json`, minor 99).
    pub fn has_drawing_view_rotations(&self) -> bool {
        self.tables
            .get(TableKind::DrawingViewRotations)
            .is_some_and(|rows| !rows.is_empty())
    }
}
