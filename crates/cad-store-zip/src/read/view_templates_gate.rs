//! Lower-minor read gate for persisted view templates
//! (`tables/view-templates.json`, `.ymodel` minor 106).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_VIEW_TEMPLATES;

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
