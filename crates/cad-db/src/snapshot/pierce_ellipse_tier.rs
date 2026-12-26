//! Tier predicate for a persisted 2D pierce constraint on an ELLIPSE
//! (`.ymodel` minor 91, reused by the minor-97 ellipse-arc tier).
//!
//! Kept in its own module so the other snapshot files stay inside the
//! code-size gate. The row is the only evidence of the tier: a pre-91 reader
//! models the `pierce` kind for LINE/CIRCLE/ARC only and refuses the ELLIPSE
//! target when it rebuilds the solve model, so a document with one must be
//! stamped 91 (since minor 97 the writer stamps the ellipse arc-segment tier
//! instead; this predicate is reused for that gate) while a `pierce` row on
//! LINE/CIRCLE keeps its lower minor (an ARC row takes minor 96).

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether the constraint table carries a `pierce` row naming an ELLIPSE
    /// (`tables/constraints.json`, `.ymodel` minor 91; reused for minor 97's
    /// ellipse arc-segment tier and read gate).
    ///
    /// The writer normalizes a pierce row to `[point, curve]`, so the curve is
    /// `entities[1]`; every id a `pierce` row names is matched against the
    /// element shards' `geometry.class == "cad:Ellipse"` so a hand-authored
    /// row in the other order is still caught. Constraint rows store the
    /// entity sequence id (`EntityId.0`), the same value as
    /// [`ElementSnapshot::id`]. No shard or no ELLIPSE element means a false
    /// verdict and keeps the lower tier.
    pub fn has_pierce_ellipse_constraint(&self) -> bool {
        let Some(rows) = self.tables.get(TableKind::Constraints) else {
            return false;
        };
        let names_ellipse = |id: u128| {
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
                            == Some("cad:Ellipse")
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
                .any(|entity| entity.as_u64().map(u128::from).is_some_and(names_ellipse))
        })
    }
}
