//! Tier predicate for a persisted 2D pierce constraint on an ARC
//! (`.ymodel` minor 96).
//!
//! Kept in its own module so the other snapshot files stay inside the
//! code-size gate. The row is the only evidence of the tier: a pre-96 reader
//! maps a `pierce` row naming an ARC to the supporting circle and would
//! re-solve a point outside the arc sweep onto the full circle, so a document
//! with one must be stamped 96 while a `pierce` row on a LINE/CIRCLE keeps
//! minor 89 and one on an ELLIPSE keeps minor 91.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether the constraint table carries a `pierce` row naming an ARC
    /// (`tables/constraints.json`, `.ymodel` minor 96).
    ///
    /// The writer normalizes a pierce row to `[point, curve]`, but every id a
    /// `pierce` row names is matched against the element shards'
    /// `geometry.class == "cad:Arc"` so a hand-authored row in the other order
    /// is still caught. Constraint rows store the entity sequence id
    /// (`EntityId.0`), the same value as [`ElementSnapshot::id`]. No shard or
    /// no ARC element means a false verdict and keeps the lower tier.
    pub fn has_pierce_arc_constraint(&self) -> bool {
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
            if row.get("kind").and_then(serde_json::Value::as_str) != Some("pierce") {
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
