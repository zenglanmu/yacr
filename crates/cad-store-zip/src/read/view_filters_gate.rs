//! Lower-minor read gates for persisted view filters
//! (`tables/view-filters.json`, `.ymodel` minor 108 for category-only rows and
//! minor 110 for parameter conditions).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::{FORMAT_MINOR_VIEW_FILTERS, FORMAT_MINOR_VIEW_FILTER_PARAMS};

/// Refuse a lower-minor archive carrying view-filter parameter conditions: a
/// pre-110 reader does not model `parameter`/`value` rows and would drop the
/// condition, hiding elements the filter excluded.
pub(crate) fn reject_view_filter_params_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_VIEW_FILTER_PARAMS && snapshot.has_view_filter_params() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries view filter parameter \
                 conditions (`parameter`/`value`) in tables/view-filters.json that only minor \
                 {FORMAT_MINOR_VIEW_FILTER_PARAMS} models; refusing rather than silently \
                 dropping the parameter conditions"
            ),
        ));
    }
    Ok(())
}

/// Refuse a lower-minor archive carrying the view-filters table: a pre-108
/// reader does not model the table and would silently drop the document's saved
/// view filters.
pub(crate) fn reject_view_filters_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_VIEW_FILTERS && snapshot.has_view_filters() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries view filters in \
                 tables/view-filters.json that only minor {FORMAT_MINOR_VIEW_FILTERS} \
                 models; refusing rather than silently dropping the persisted view filters"
            ),
        ));
    }
    Ok(())
}
