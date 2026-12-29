//! Lower-minor read gate for a persisted area color scheme
//! (`tables/color-schemes.json`, `.ymodel` minor 104).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_COLOR_SCHEME;

/// Refuse a lower-minor archive carrying the color-schemes table: a pre-104
/// reader does not model the table and would silently drop the document's area
/// color scheme, falling back to the fixed legend palette.
pub(crate) fn reject_color_scheme_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_COLOR_SCHEME && snapshot.has_color_scheme() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries an area color scheme in \
                 tables/color-schemes.json that only minor {FORMAT_MINOR_COLOR_SCHEME} models; \
                 refusing rather than silently dropping the persisted color scheme"
            ),
        ));
    }
    Ok(())
}
