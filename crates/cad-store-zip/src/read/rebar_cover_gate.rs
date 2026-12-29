//! Lower-minor read gate for persisted rebar cover settings
//! (`tables/rebar-cover.json`, `.ymodel` minor 102).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_REBAR_COVER;

/// Refuse a lower-minor archive carrying the rebar-cover table: a pre-102
/// reader does not model the table and would silently drop the document's
/// cover setting.
pub(crate) fn reject_rebar_cover_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_REBAR_COVER && snapshot.has_rebar_cover() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries rebar cover settings in \
                 tables/rebar-cover.json that only minor {FORMAT_MINOR_REBAR_COVER} models; \
                 refusing rather than silently dropping the persisted cover setting"
            ),
        ));
    }
    Ok(())
}
