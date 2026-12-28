//! Lower-minor read gate for persisted `DRAWVIEW ... ROTATE <deg>` records
//! (`tables/drawing-view-rotations.json`, `.ymodel` minor 99).
//!
//! Kept in its own module so `max_entry_bytes.rs` stays inside the code-size
//! gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DRAWING_VIEW_ROTATIONS;

/// Refuse a lower-minor archive carrying the view-rotation table: a pre-99
/// reader does not model the table and would silently drop the recorded
/// rotations, so `DRAWMODELITEMS` on a reopened rotated view would fall back
/// to the unrotated projection.
pub(crate) fn reject_view_rotations_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DRAWING_VIEW_ROTATIONS && snapshot.has_drawing_view_rotations() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries view-rotation rows in \
                 tables/drawing-view-rotations.json that only minor \
                 {FORMAT_MINOR_DRAWING_VIEW_ROTATIONS} models; refusing rather than silently \
                 dropping the persisted DRAWVIEW rotations"
            ),
        ));
    }
    Ok(())
}
