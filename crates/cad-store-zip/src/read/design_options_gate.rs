//! Lower-minor read gate for persisted design options
//! (`tables/design-options.json`, `.ymodel` minor 107).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DESIGN_OPTIONS;

/// Refuse a lower-minor archive carrying the design-options table: a pre-107
/// reader does not model the table and would silently drop the document's
/// design-option configuration and entity assignments.
pub(crate) fn reject_design_options_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DESIGN_OPTIONS && snapshot.has_design_options() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries design options in \
                 tables/design-options.json that only minor {FORMAT_MINOR_DESIGN_OPTIONS} \
                 models; refusing rather than silently dropping the persisted design options"
            ),
        ));
    }
    Ok(())
}
