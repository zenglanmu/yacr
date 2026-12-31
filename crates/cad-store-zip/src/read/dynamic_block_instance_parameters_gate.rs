//! Lower-minor read gate for the per-INSERT read-only dynamic-block parameter
//! list (`dynamic_parameters` on a `cad:Element` payload, minor 122).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS;

/// Refuse a lower-minor archive carrying a per-INSERT dynamic-block parameter
/// list: a pre-122 reader refuses the unknown element key, and silently
/// dropping the list would lose the instance values the importing build
/// recorded.
pub(crate) fn reject_dynamic_block_instance_parameters_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS
        && snapshot.has_insert_dynamic_parameters()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a per-INSERT \
                 read-only dynamic-block parameter list (`dynamic_parameters` on a \
                 cad:Element payload) that only minor \
                 {FORMAT_MINOR_DYNAMIC_BLOCK_INSTANCE_PARAMETERS} models; refusing \
                 rather than silently dropping the instance values"
            ),
        ));
    }
    Ok(())
}
