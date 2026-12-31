//! Tier predicate for the current plot style header block (minor 118).
//!
//! Kept in its own module so the large `bytes_equal.rs` does not grow past the
//! code-size gate. The predicate answers the one question the store needs: does
//! `document.json` → `variables` carry the `plot_style` key? The writer omits
//! the key at the documented default (color-dependent mode + ByLayer), so a
//! present non-null key is the evidence of the tier; a pre-118 reader refuses
//! the unknown header variable instead of silently dropping the stored current
//! plot style.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether `variables` carries the minor-118 `plot_style` block (the
    /// current named plot style / `$PSTYLEMODE` selection).
    pub fn has_current_plot_style(&self) -> bool {
        self.header
            .variables
            .get("plot_style")
            .is_some_and(|value| !value.is_null())
    }
}
