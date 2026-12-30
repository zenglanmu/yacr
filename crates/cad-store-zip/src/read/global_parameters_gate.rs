//! Lower-minor read gate for persisted global parameters
//! (`tables/global-parameters.json`, `.ymodel` minor 109).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_GLOBAL_PARAMETERS;

/// Refuse a lower-minor archive carrying the global-parameters table: a
/// pre-109 reader does not model the table and would silently drop the saved
/// global parameters.
pub(crate) fn reject_global_parameters_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_GLOBAL_PARAMETERS && snapshot.has_global_parameters() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries global parameters in \
                 tables/global-parameters.json that only minor \
                 {FORMAT_MINOR_GLOBAL_PARAMETERS} models; refusing rather than silently \
                 dropping the persisted global parameters"
            ),
        ));
    }
    Ok(())
}
