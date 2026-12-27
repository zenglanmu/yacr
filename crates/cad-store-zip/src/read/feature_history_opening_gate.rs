//! Lower-minor read gate for the applied-feature shell opening face
//! (`.ymodel` minor 98).
//!
//! Kept in its own module so `max_entry_bytes.rs` stays inside the code-size
//! gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING;

/// Refuse a lower-minor archive whose feature-history table carries a shell row
/// with an `opening` face label: a pre-98 rebuild replays the shell with the
/// default `+Z` opening and would silently produce the wrong geometry, while
/// dropping the label would lose the user's picked face.
pub(crate) fn reject_shell_opening_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING
        && snapshot.has_feature_history_shell_opening()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but an applied feature-history row in \
                 tables/feature-history.json carries an `opening` that only minor \
                 {FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING} models; refusing rather than \
                 silently rebuilding the shell with the default +Z opening"
            ),
        ));
    }
    Ok(())
}
