//! Lower-minor read gate for the persisted model-document detail/section view
//! record keys (`kind`/`detail`/`section` on a
//! `tables/drawing-view-records.json` row, `.ymodel` minor 129).
//!
//! Kept in its own module so `max_entry_bytes.rs` stays inside the code-size
//! gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION;

/// Refuse a lower-minor archive carrying a detail/section view row: a pre-129
/// reader does not know the `kind`/`detail`/`section` keys and would drop the
/// recorded detail/section parameters, so a reopened `VIEWUPDATE` would lose
/// the region/cut geometry.
pub(crate) fn reject_view_detail_section_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION
        && snapshot.has_drawing_view_detail_section_records()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries model-document \
                 detail/section view records (VIEWDETAIL/VIEWSECTION) in \
                 tables/drawing-view-records.json that only minor \
                 {FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION} models; refusing rather than silently \
                 dropping the recorded detail/section view parameters"
            ),
        ));
    }
    Ok(())
}
