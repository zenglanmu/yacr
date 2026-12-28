//! Lower-minor read gate for the applied feature-history loft open/closed flag
//! (`.ymodel` minor 100).
//!
//! Kept in its own module so `max_entry_bytes.rs` stays inside the code-size
//! gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED;

/// Refuse a lower-minor archive whose feature-history table carries a
/// `loft_closed` key: a pre-100 build cannot replay a loft base and would drop
/// the flag, while guessing open or closed would silently rebuild the wrong
/// geometry.
pub(crate) fn reject_loft_closed_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED
        && snapshot.has_feature_history_loft_closed()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but an applied feature-history row in \
                 tables/feature-history.json carries a `loft_closed` flag that only minor \
                 {FORMAT_MINOR_FEATURE_HISTORY_LOFT_CLOSED} models; refusing rather than \
                 silently dropping the loft mode or guessing whether the loft was open or closed"
            ),
        ));
    }
    Ok(())
}
