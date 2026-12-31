//! Lower-minor read gate for the arc-length / jogged large-radius dimension
//! kinds (`.ymodel` minor 121; 120 is reserved by the parallel fields lane).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DIMENSION_ARC_JOG;

/// Refuse a lower-minor archive carrying a `cad:Dimension` whose definition
/// kind is `arc_length` or `large_radial`: a pre-121 reader has no domain
/// variant for either kind and would fail to decode the unknown kind as an
/// invalid document instead of `unsupported_minor`, while silently dropping the
/// dimension would lose the stored subtype and its fields.
pub(crate) fn reject_dimension_arc_jog_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DIMENSION_ARC_JOG && snapshot.has_arc_jogged_dimension() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a dimension kind \
                 (`arc_length` / `large_radial`) in a `cad:Dimension` definition that only \
                 minor {FORMAT_MINOR_DIMENSION_ARC_JOG} models; refusing rather than decoding \
                 the unknown dimension kind as an invalid document or silently dropping the \
                 dimension subtype"
            ),
        ));
    }
    Ok(())
}
