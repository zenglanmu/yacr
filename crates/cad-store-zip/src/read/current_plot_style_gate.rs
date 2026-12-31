//! Lower-minor read gate for the current plot style header block
//! (`variables.plot_style`, `.ymodel` minor 118).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_CURRENT_PLOT_STYLE;

/// Refuse a lower-minor archive carrying the current plot style block: a
/// pre-118 reader refuses the unknown `plot_style` header variable, and
/// silently dropping it would lose the stored `$PSTYLEMODE` /
/// `$CEPSNTYPE` current plot style.
pub(crate) fn reject_current_plot_style_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_CURRENT_PLOT_STYLE && snapshot.has_current_plot_style() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a current plot style \
                 block (`variables.plot_style`) that only minor \
                 {FORMAT_MINOR_CURRENT_PLOT_STYLE} models; refusing rather than silently \
                 dropping the stored current plot style"
            ),
        ));
    }
    Ok(())
}
