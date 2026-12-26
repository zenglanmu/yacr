//! Lower-minor read gate for the 2D point-on-ELLIPSE-ARC-segment tier
//! (`.ymodel` minor 97).
//!
//! Kept in its own module so `max_entry_bytes.rs` stays inside the code-size
//! gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT;

/// Refuse a lower-minor archive whose constraint table carries a `pierce` row
/// naming an ELLIPSE: a pre-97 reader solves the supporting XY ellipse without
/// clamping the sweep and could silently re-solve a point outside the ellipse
/// arc segment onto the full ellipse, while dropping the row would silently
/// lose the relation.
pub(crate) fn reject_pierce_ellipse_segment_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT && snapshot.has_pierce_ellipse_constraint() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but a `pierce` constraint row in \
                 tables/constraints.json targets an ELLIPSE that only minor \
                 {FORMAT_MINOR_PIERCE_ELLIPSE_SEGMENT} models as an ellipse arc segment; \
                 refusing rather than silently keeping or dropping the point-on-ellipse \
                 relation"
            ),
        ));
    }
    Ok(())
}
