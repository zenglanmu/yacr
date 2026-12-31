//! Lower-minor read gate for the read-only dynamic-block parameter list
//! (`dynamic_parameters` in `tables/blocks.json`, minor 119).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS;

/// Refuse a lower-minor archive carrying a projected dynamic-block parameter
/// list: a pre-119 reader refuses the unknown block-row key, and silently
/// dropping the list would lose the read-only descriptors the importing build
/// recorded.
pub(crate) fn reject_dynamic_block_parameters_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS && snapshot.has_dynamic_block_parameters() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a read-only \
                 dynamic-block parameter list (`dynamic_parameters` in tables/blocks.json) \
                 that only minor {FORMAT_MINOR_DYNAMIC_BLOCK_PARAMETERS} models; refusing \
                 rather than silently dropping the projected parameters"
            ),
        ));
    }
    Ok(())
}
