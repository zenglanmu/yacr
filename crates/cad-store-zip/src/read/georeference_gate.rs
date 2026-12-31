//! Lower-minor read gate for the persisted georeference
//! (`tables/georeference.json`, `.ymodel` minor 117).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_GEOREFERENCE;

/// Refuse a lower-minor archive carrying the georeference table: a pre-117
/// reader does not model the table and would silently drop the saved
/// coordinate system, points, directions and unit settings.
pub(crate) fn reject_georeference_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_GEOREFERENCE && snapshot.has_georeference() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a georeference in \
                 tables/georeference.json that only minor {FORMAT_MINOR_GEOREFERENCE} models; \
                 refusing rather than silently dropping the persisted georeference"
            ),
        ));
    }
    Ok(())
}
