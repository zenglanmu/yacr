//! Tier predicate for the persisted mate alignment and lock-rotation fields
//! (`.ymodel` minor 77).
//!
//! Kept in its own module so the large table codec files stay inside the
//! code-size gate. The predicate answers the one question the store needs: does
//! any `Mates` row carry `flipped == true` or the `lock_rotation` kind?

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any `tables/mates.json` row carries the minor-77 evidence: a
    /// `flipped` flag set to `true` or the `lock_rotation` mate kind.
    ///
    /// The writer omits `flipped` when it is `false` and writes ordinary mate
    /// kinds unchanged, so a `flipped` row or a `lock_rotation` row is what
    /// raises the tier. A pre-77 reader refuses the unknown row key/kind (and
    /// the read gate refuses a lower-minor archive that carries either) instead
    /// of silently dropping the stored alignment.
    pub fn has_mate_alignment(&self) -> bool {
        self.tables.get(TableKind::Mates).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("flipped").and_then(serde_json::Value::as_bool) == Some(true)
                    || row.get("kind").and_then(serde_json::Value::as_str)
                        == Some("lock_rotation")
            })
        })
    }
}
