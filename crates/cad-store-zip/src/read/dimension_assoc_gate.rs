//! Lower-minor read gate for the bounded associative-dimension record
//! (`assoc` on a `cad:Dimension` payload, `.ymodel` minor 124; `123` is the
//! parallel dimension-text lane).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DIMENSION_ASSOC;

/// Refuse a lower-minor archive carrying a `cad:Dimension` with an `assoc`
/// record: a pre-124 reader refuses the unknown payload key, and silently
/// dropping the record would lose the source association the saving build
/// recorded.
pub(crate) fn reject_dimension_assoc_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DIMENSION_ASSOC && snapshot.has_associative_dimension() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a bounded associative \
                 dimension record (`assoc` on a cad:Dimension payload) that only minor \
                 {FORMAT_MINOR_DIMENSION_ASSOC} models; refusing rather than silently dropping \
                 the dimension's source association"
            ),
        ));
    }
    Ok(())
}
