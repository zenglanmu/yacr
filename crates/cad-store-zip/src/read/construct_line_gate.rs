//! Lower-minor read gate for the retained `XLINE` / `RAY` construct-line record
//! (`construct` on a `cad:Element` payload, minor 132).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_CONSTRUCT_LINE;

/// Refuse a lower-minor archive carrying a construct-line record: a pre-132
/// reader refuses the unknown element key, and silently dropping the record
/// would lose the true base/direction semantics the next export needs.
pub(crate) fn reject_construct_line_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_CONSTRUCT_LINE && snapshot.has_construct_line() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a retained \
                 XLINE/RAY construct-line record (`construct` on a cad:Element payload: \
                 base, unit direction and ray flag) that only minor \
                 {FORMAT_MINOR_CONSTRUCT_LINE} models; refusing rather than silently \
                 dropping the construct semantics and downgrading the next export to \
                 a finite LINE"
            ),
        ));
    }
    Ok(())
}
