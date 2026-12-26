//! Tier predicate for a persisted 2D midpoint constraint on an ARC
//! (`.ymodel` minor 95).
//!
//! Kept in its own module so the other snapshot files stay inside the
//! code-size gate. The row is the only evidence of the tier: a pre-95 reader
//! maps `midpoint` only as a POINT with a LINE and refuses the ARC target when
//! it rebuilds the solve model, so a document with one must be stamped 95 while
//! a `midpoint` row on a LINE keeps minor 87.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether the constraint table carries a `midpoint` row naming an ARC
    /// (`tables/constraints.json`, `.ymodel` minor 95).
    ///
    /// The writer normalizes a midpoint row to `[point, curve]`, but every id
    /// a `midpoint` row names is matched against the element shards'
    /// `geometry.class == "cad:Arc"` so a hand-authored row in the other order
    /// is still caught. Constraint rows store the entity sequence id
    /// (`EntityId.0`), the same value as [`ElementSnapshot::id`]. No shard or
    /// no ARC element means a false verdict and keeps the lower tier.
    pub fn has_midpoint_arc_constraint(&self) -> bool {
        let Some(rows) = self.tables.get(TableKind::Constraints) else {
            return false;
        };
        let names_arc = |id: u128| {
            self.shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| {
                    element.id.0 == id
                        && element
                            .payload
                            .get("geometry")
                            .and_then(|geometry| geometry.get("class"))
                            .and_then(serde_json::Value::as_str)
                            == Some("cad:Arc")
                })
        };
        rows.iter().any(|row| {
            if row.get("kind").and_then(serde_json::Value::as_str) != Some("midpoint") {
                return false;
            }
            let Some(entities) = row.get("entities").and_then(serde_json::Value::as_array) else {
                return false;
            };
            entities
                .iter()
                .any(|entity| entity.as_u64().map(u128::from).is_some_and(names_arc))
        })
    }
}
