//! Tier predicate for a stored 2D tangent-constraint side (`.ymodel` minor 90).
//!
//! Kept in its own module so the other snapshot files stay inside the code-size
//! gate. The side lives in the existing `value` field of a `tangent` row
//! (`tables/constraints.json`, `+1.0` or `-1.0`). A legacy row omits `value`
//! and keeps minor 86; a pre-90 reader refuses a `value` on a non-dimensional
//! row, so a document carrying a valued `tangent` row must be stamped 90 while
//! every other constraint table keeps its lower minor.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether the constraint table carries a `tangent` row with a stored side
    /// (`value` present and non-null; `tables/constraints.json`, `.ymodel`
    /// minor 90).
    pub fn has_tangent_side(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("kind").and_then(serde_json::Value::as_str) == Some("tangent")
                    && row.get("value").is_some_and(|value| !value.is_null())
            })
        })
    }
}
