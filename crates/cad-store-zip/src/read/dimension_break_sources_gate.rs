//! Lower-minor read gate for associative `DIMBREAK` gap sources
//! (`sources` on a `cad:Dimension` `breaks` row, minor 131).
//!
//! A gap's crossing source list lets the shared write path recompute the gap
//! when a crossing entity moves/edits. A pre-131 reader refuses the unknown
//! `sources` row key, and silently dropping it would freeze the gap (or a
//! writer that did not model it would drop the source link on resave), so
//! refuse a lower-minor archive carrying one instead.
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DIMENSION_BREAK_SOURCES;

/// Refuse a lower-minor archive carrying a `cad:Dimension` `breaks` row with a
/// `sources` array.
pub(crate) fn reject_dimension_break_sources_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DIMENSION_BREAK_SOURCES && snapshot.has_dimension_break_sources() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a dimension `breaks` row \
                 with associative crossing sources (`sources` on a cad:Dimension payload) that \
                 only minor {FORMAT_MINOR_DIMENSION_BREAK_SOURCES} models; refusing rather than \
                 silently dropping the source link and freezing the gap"
            ),
        ));
    }
    Ok(())
}
