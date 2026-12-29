//! Lower-minor read gate for persisted project phase settings
//! (`tables/phases.json`, `.ymodel` minor 103).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_PHASING;

/// Refuse a lower-minor archive carrying the phases table: a pre-103 reader
/// does not model the table and would silently drop the document's active
/// phase and phase list.
pub(crate) fn reject_phasing_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_PHASING && snapshot.has_phasing() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries project phase settings in \
                 tables/phases.json that only minor {FORMAT_MINOR_PHASING} models; refusing \
                 rather than silently dropping the persisted phase settings"
            ),
        ));
    }
    Ok(())
}
