//! Tier predicate for a persisted 2D symmetric constraint over three LINEs
//! (`.ymodel` minor 92).
//!
//! Kept in its own module so the other snapshot files stay inside the
//! code-size gate. The row is the only evidence of the tier: a pre-92 reader
//! maps `symmetric` only as two POINTs and one LINE, so a three-LINE row must
//! be stamped 92 while the two-POINTs-and-one-LINE form keeps minor 87.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether the constraint table carries a `symmetric` row whose three
    /// entities are LINE elements (`tables/constraints.json`, `.ymodel` minor
    /// 92).
    ///
    /// The writer normalizes a line-form row to `[line1, line2, axis]`, so
    /// every id must resolve to an element shard whose
    /// `payload.geometry.class == "cad:Line"`. Constraint rows store the
    /// entity sequence id (`EntityId.0`), the same value as
    /// [`ElementSnapshot::id`]. No shard, a shorter/longer entity list, or any
    /// non-LINE id means a false verdict and keeps the lower tier (the
    /// two-POINT/one-LINE form is minor 87).
    pub fn has_symmetric_lines_constraint(&self) -> bool {
        let Some(rows) = self.tables.get(TableKind::Constraints) else {
            return false;
        };
        let names_line = |id: u128| {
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
                            == Some("cad:Line")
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
                    .all(|entity| entity.as_u64().map(u128::from).is_some_and(names_line))
        })
    }
}
