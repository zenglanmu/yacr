//! Lower-minor read gate for nested child fields on a `tables/fields.json`
//! field object (`children`, minor 125).
//!
//! An `AcExpr` field's operand fields are stored as nested children of the
//! field object. A pre-125 reader refuses the unknown `children` key and a
//! writer that did not model nested children would drop the operands, losing
//! the formula's inputs. Refuse a lower-minor archive carrying one instead.
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_FIELD_NESTED_CHILDREN;

/// Refuse a lower-minor archive carrying a field row with nested child fields.
pub(crate) fn reject_field_nested_children_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_FIELD_NESTED_CHILDREN && snapshot.has_field_nested_children() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries nested child fields \
                 (`children` on a field object in tables/fields.json) that only minor \
                 {FORMAT_MINOR_FIELD_NESTED_CHILDREN} models; refusing rather than silently \
                 keeping or dropping the field operands"
            ),
        ));
    }
    Ok(())
}
