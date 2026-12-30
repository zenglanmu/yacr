//! Lower-minor read gate for the persisted keynote library
//! (`tables/keynote-library.json`, `.ymodel` minor 111).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_KEYNOTE_LIBRARY;

/// Refuse a lower-minor archive carrying the keynote-library table: a pre-111
/// reader does not model the table and would silently drop the saved keynote
/// library.
pub(crate) fn reject_keynote_library_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_KEYNOTE_LIBRARY && snapshot.has_keynote_library() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a keynote library in \
                 tables/keynote-library.json that only minor \
                 {FORMAT_MINOR_KEYNOTE_LIBRARY} models; refusing rather than silently \
                 dropping the persisted keynote library"
            ),
        ));
    }
    Ok(())
}
