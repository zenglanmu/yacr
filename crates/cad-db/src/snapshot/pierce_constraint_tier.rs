//! Tier predicate for persisted 2D pierce constraints (`.ymodel` minor 89).
//!
//! Kept in its own module so the other snapshot files stay inside the code-size
//! gate. The row is the only evidence of the tier: a pre-89 reader refuses the
//! unknown `kind` token instead of dropping the point-on-curve relation, so a
//! document with one must be stamped 89 while every other constraint table
//! keeps its lower minor.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether the constraint table carries a `pierce` row
    /// (`tables/constraints.json`, `.ymodel` minor 89).
    pub fn has_pierce_constraint(&self) -> bool {
        self.tables.get(TableKind::Constraints).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some("pierce"))
        })
    }
}
