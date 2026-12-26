//! Tier predicates for the persisted mate alignment, lock-rotation,
//! concentric, tangent and symmetric fields (`.ymodel` minors 77, 78, 79 and
//! 83).
//!
//! Kept in its own module so the large table codec files stay inside the
//! code-size gate. The predicates answer the questions the store needs: does
//! any `Mates` row carry `flipped == true` or the `lock_rotation` kind (77), or
//! the `concentric` kind (78), the `tangent` kind (79) or the `symmetric` kind
//! (83)?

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
                    || row.get("kind").and_then(serde_json::Value::as_str) == Some("lock_rotation")
            })
        })
    }

    /// Whether any `tables/mates.json` row uses the `concentric` mate kind.
    ///
    /// The writer omits `value` for a concentric row and stores only the two
    /// cylindrical face keys and the optional `flipped` flag, so the kind token
    /// itself is the minor-78 evidence. A pre-78 reader refuses the unknown
    /// kind (and the read gate refuses a lower-minor archive that carries it)
    /// instead of silently dropping the concentric relation.
    pub fn has_mate_concentric(&self) -> bool {
        self.tables.get(TableKind::Mates).is_some_and(|rows| {
            rows.iter().any(|row| {
                row.get("kind").and_then(serde_json::Value::as_str) == Some("concentric")
            })
        })
    }

    /// Whether any `tables/mates.json` row uses the `tangent` mate kind.
    ///
    /// A tangent row stores the cylindrical/planar face keys and omits `value`,
    /// so the kind token itself is the minor-79 evidence. A pre-79 reader
    /// refuses the unknown kind (and the read gate refuses a lower-minor
    /// archive that carries it) instead of silently dropping the relation.
    pub fn has_mate_tangent(&self) -> bool {
        self.tables.get(TableKind::Mates).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some("tangent"))
        })
    }

    /// Whether any `tables/mates.json` row uses the `symmetric` mate kind.
    ///
    /// A symmetric row stores three planar face keys (two mirrored faces and
    /// the symmetry plane) plus the owner bodies as its component ids, so the
    /// kind token itself is the minor-83 evidence. A pre-83 reader refuses the
    /// unknown kind (and the read gate refuses a lower-minor archive that
    /// carries it) instead of silently dropping the symmetric relation.
    pub fn has_mate_symmetric(&self) -> bool {
        self.tables.get(TableKind::Mates).is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("kind").and_then(serde_json::Value::as_str) == Some("symmetric"))
        })
    }
}
