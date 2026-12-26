//! Tier predicate for a persisted 2D symmetric constraint over two CIRCLE/ARC
//! entities and an axis LINE (`.ymodel` minor 93).
//!
//! Kept in its own module so the other snapshot files stay inside the
//! code-size gate. The row is the only evidence of the tier: a pre-93 reader
//! maps `symmetric` only as two POINTs + one LINE or three LINEs, so a row
//! naming a CIRCLE/ARC must be stamped 93 while the point form keeps minor 87
//! and the three-LINE form keeps minor 92.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether the constraint table carries a `symmetric` row naming a
    /// CIRCLE/ARC element (`tables/constraints.json`, `.ymodel` minor 93).
    ///
    /// The writer normalizes a radial-form row to `[radial1, radial2, axis]`,
    /// so every id a `symmetric` row names is matched against the element
    /// shards' `geometry.class` (`"cad:Circle"` or `"cad:Arc"`); any of the
    /// three ids may be the radial. Constraint rows store the entity sequence
    /// id (`EntityId.0`), the same value as [`ElementSnapshot::id`]. No shard,
    /// no radial element, or an entity list that is not exactly three ids
    /// means a false verdict and keeps the lower tier.
    pub fn has_symmetric_radials_constraint(&self) -> bool {
        let Some(rows) = self.tables.get(TableKind::Constraints) else {
            return false;
        };
        let names_radial = |id: u128| {
            self.shards
                .iter()
                .flat_map(|shard| shard.elements.iter())
                .any(|element| {
                    element.id.0 == id
                        && matches!(
                            element
                                .payload
                                .get("geometry")
                                .and_then(|geometry| geometry.get("class"))
                                .and_then(serde_json::Value::as_str),
                            Some("cad:Circle") | Some("cad:Arc")
                        )
                })
        };
        rows.iter().any(|row| {
            if row.get("kind").and_then(serde_json::Value::as_str) != Some("symmetric") {
                return false;
            }
            let Some(entities) = row.get("entities").and_then(serde_json::Value::as_array) else {
                return false;
            };
            entities.len() == 3
                && entities
                    .iter()
                    .any(|entity| entity.as_u64().map(u128::from).is_some_and(names_radial))
        })
    }
}
