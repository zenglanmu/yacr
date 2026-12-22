//! Tier predicate for the DIMSTYLE Batch A3 stored-only fields (minor 75).
//!
//! Kept in its own module so the large `bytes_equal.rs` (which owns the A1/A2
//! predicates) does not grow past the code-size gate. The predicate answers the
//! one question the store needs: does any `DIMSTYLE` row carry one of the seven
//! A3 keys?

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any `DIMSTYLE` row carries one of the seven minor-75 Batch A3
    /// stored-only fields (annotative, extension-line linetypes and sub-units).
    ///
    /// The writer omits each key at its `standard_metric` default, so a present
    /// key is the evidence of the tier. A pre-75 reader refuses any unknown row
    /// key, so a lower-minor archive carrying one is refused instead of
    /// silently losing the stored value.
    pub fn has_dim_style_a3(&self) -> bool {
        const A3_KEYS: [&str; 7] = [
            "annotative",
            "ext_line1_linetype",
            "ext_line2_linetype",
            "sub_units_factor",
            "sub_unit_suffix",
            "alt_sub_units_factor",
            "alt_sub_unit_suffix",
        ];
        self.tables.get(TableKind::DimStyles).is_some_and(|rows| {
            rows.iter().any(|row| {
                A3_KEYS
                    .iter()
                    .any(|key| row.get(*key).is_some_and(|value| !value.is_null()))
            })
        })
    }
}
