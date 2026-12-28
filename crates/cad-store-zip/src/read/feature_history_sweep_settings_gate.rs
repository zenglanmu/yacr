//! Lower-minor read gate for the applied feature-history sweep twist settings
//! (`.ymodel` minor 101).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS;

/// Refuse a lower-minor archive whose feature-history table carries a
/// `sweep_twist` or `sweep_twist_law` key: a pre-101 build cannot replay the
/// sweep twist and would drop the keys or guess the geometry.
pub(crate) fn reject_sweep_settings_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS
        && snapshot.has_feature_history_sweep_settings()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but an applied feature-history row in \
                 tables/feature-history.json carries a `sweep_twist` or `sweep_twist_law` key \
                 that only minor {FORMAT_MINOR_FEATURE_HISTORY_SWEEP_SETTINGS} models; refusing \
                 rather than silently dropping the sweep twist settings or guessing the geometry"
            ),
        ));
    }
    Ok(())
}
