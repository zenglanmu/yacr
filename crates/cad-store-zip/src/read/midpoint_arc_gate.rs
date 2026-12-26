//! Lower-minor read gate for the 2D midpoint-on-ARC tier (`.ymodel` minor 95).
//!
//! Kept in its own module so `max_entry_bytes.rs` stays inside the code-size
//! gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_MIDPOINT_ARC;

/// Refuse a lower-minor archive whose constraint table carries a `midpoint`
/// row naming an ARC: a pre-95 reader maps midpoint only as a POINT with a
/// LINE and would refuse the ARC target when it rebuilds the solve model,
/// while dropping the row would silently lose the relation.
pub(crate) fn reject_midpoint_arc_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_MIDPOINT_ARC && snapshot.has_midpoint_arc_constraint() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but a `midpoint` constraint row in \
                 tables/constraints.json targets an ARC that only minor \
                 {FORMAT_MINOR_MIDPOINT_ARC} models; refusing rather than silently keeping \
                 or dropping the point-on-arc-midpoint relation"
            ),
        ));
    }
    Ok(())
}
