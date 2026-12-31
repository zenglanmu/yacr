//! Lower-minor read gate for persisted model-document source-view records
//! (`tables/drawing-view-records.json`, `.ymodel` minor 127).
//!
//! Kept in its own module so `max_entry_bytes.rs` stays inside the code-size
//! gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DRAWING_VIEW_RECORDS;

/// Refuse a lower-minor archive carrying the source-view record table: a
/// pre-127 reader does not model the table and would silently drop the
/// recorded `VIEWBASE`/`VIEWPROJ` views, so a reopened `VIEWUPDATE`/`VIEWPROJ`
/// would find no views to rebuild or project.
pub(crate) fn reject_view_records_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DRAWING_VIEW_RECORDS && snapshot.has_drawing_view_records() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries model-document view \
                 records in tables/drawing-view-records.json that only minor \
                 {FORMAT_MINOR_DRAWING_VIEW_RECORDS} models; refusing rather than silently \
                 dropping the persisted VIEWBASE/VIEWPROJ records"
            ),
        ));
    }
    Ok(())
}
