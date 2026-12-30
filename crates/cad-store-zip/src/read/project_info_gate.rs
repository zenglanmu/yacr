//! Lower-minor read gate for the persisted project information
//! (`tables/project-info.json`, `.ymodel` minor 114).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_PROJECT_INFO;

/// Refuse a lower-minor archive carrying the project-information table: a
/// pre-114 reader does not model the table and would silently drop the saved
/// project name/number/client/address/status/issue date/author.
pub(crate) fn reject_project_info_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_PROJECT_INFO && snapshot.has_project_info() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries project information in \
                 tables/project-info.json that only minor {FORMAT_MINOR_PROJECT_INFO} models; \
                 refusing rather than silently dropping the persisted project information"
            ),
        ));
    }
    Ok(())
}
