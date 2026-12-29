//! Lower-minor read gate for persisted project worksets
//! (`tables/worksets.json`, `.ymodel` minor 105).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_WORKSETS;

/// Refuse a lower-minor archive carrying the worksets table: a pre-105 reader
/// does not model the table and would silently drop the document's workset
/// configuration (and its `SYNC`/`RELOADLATEST` checkpoint).
pub(crate) fn reject_worksets_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_WORKSETS && snapshot.has_worksets() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries project worksets in \
                 tables/worksets.json that only minor {FORMAT_MINOR_WORKSETS} models; refusing \
                 rather than silently dropping the persisted worksets"
            ),
        ));
    }
    Ok(())
}
