//! Tier predicate for the external-reference path type (minor 75).
//!
//! Kept in its own module so the large table codec files stay inside the
//! code-size gate. The predicate answers the one question the store needs: does
//! any `ExternalReferences` row carry the minor-75 `path_type` key?

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any external-reference row carries the minor-75 `path_type` key.
    ///
    /// The writer omits the key on a row without an explicit path type (legacy
    /// and imported rows), so a present non-null key is the evidence of the
    /// tier. A pre-75 reader refuses any unknown row key, so a lower-minor
    /// archive carrying one is refused instead of silently losing the stored
    /// value.
    pub fn has_xref_path_type(&self) -> bool {
        self.tables
            .get(TableKind::ExternalReferences)
            .is_some_and(|rows| {
                rows.iter()
                    .any(|row| row.get("path_type").is_some_and(|value| !value.is_null()))
            })
    }
}
