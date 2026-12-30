//! Lower-minor read gate for persisted view templates
//! (`tables/view-templates.json`, `.ymodel` minor 106; rows carrying
//! `detail_level` require minor 112 and rows carrying `filters` require minor
//! 113).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::{
    FORMAT_MINOR_VIEW_TEMPLATES, FORMAT_MINOR_VIEW_TEMPLATE_DETAIL,
    FORMAT_MINOR_VIEW_TEMPLATE_FILTERS,
};

/// Refuse a lower-minor archive carrying a view-template row with a captured
/// `filters` array: a pre-113 reader does not model the key and would silently
/// drop the saved active view-filter list.
pub(crate) fn reject_view_template_filters_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_VIEW_TEMPLATE_FILTERS && snapshot.has_view_template_filters() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries view templates with a \
                 filters array in tables/view-templates.json that only minor \
                 {FORMAT_MINOR_VIEW_TEMPLATE_FILTERS} models; refusing rather than silently \
                 dropping the persisted view-template active filters"
            ),
        ));
    }
    Ok(())
}

/// Refuse a lower-minor archive carrying a view-template row with a captured
/// `detail_level`: a pre-112 reader does not model the key and would silently
/// drop the saved detail level.
pub(crate) fn reject_view_template_detail_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_VIEW_TEMPLATE_DETAIL && snapshot.has_view_template_detail_level() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries view templates with a \
                 detail_level in tables/view-templates.json that only minor \
                 {FORMAT_MINOR_VIEW_TEMPLATE_DETAIL} models; refusing rather than silently \
                 dropping the persisted view-template detail level"
            ),
        ));
    }
    Ok(())
}

/// Refuse a lower-minor archive carrying the view-templates table: a pre-106
/// reader does not model the table and would silently drop the document's saved
/// view templates.
pub(crate) fn reject_view_templates_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_VIEW_TEMPLATES && snapshot.has_view_templates() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries view templates in \
                 tables/view-templates.json that only minor {FORMAT_MINOR_VIEW_TEMPLATES} \
                 models; refusing rather than silently dropping the persisted view templates"
            ),
        ));
    }
    Ok(())
}
