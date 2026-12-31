//! Lower-minor read gate for the dimension line decorations (`jog` / `breaks`
//! on a `cad:Dimension` payload, `.ymodel` minor 127).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DIMENSION_JOG_BREAK;

/// Refuse a lower-minor archive carrying a `cad:Dimension` with a `jog` or
/// `breaks` record: a pre-127 reader refuses the unknown payload keys, and
/// silently dropping the record would lose the jog symbol / line gaps the
/// saving build recorded.
pub(crate) fn reject_dimension_jog_break_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DIMENSION_JOG_BREAK && snapshot.has_dimension_line_decorations() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a dimension line \
                 decoration (`jog` or `breaks` on a cad:Dimension payload) that only minor \
                 {FORMAT_MINOR_DIMENSION_JOG_BREAK} models; refusing rather than decoding the \
                 unknown keys as an invalid document or silently dropping the jog symbol or \
                 break gaps"
            ),
        ));
    }
    Ok(())
}
