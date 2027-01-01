//! Lower-minor read gate for resolved field object references on a
//! `tables/fields.json` field object (`object_refs`, minor 130).
//!
//! A field's `%<\_ObjIdx N>%` targets are stored as `object_refs` entries on
//! the field object (or a nested child). A pre-130 reader refuses the unknown
//! key and a writer that did not model object references would drop them,
//! turning a cross-table `AcExpr` reference into a `NotEvaluated` field (or,
//! worse, a guessed target). Refuse a lower-minor archive carrying one instead.
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::FORMAT_MINOR_FIELD_OBJECT_REFS;

/// Refuse a lower-minor archive carrying a field row with object references.
pub(crate) fn reject_field_object_refs_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_FIELD_OBJECT_REFS && snapshot.has_field_object_refs() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries resolved field object \
                 references (`object_refs` on a field object in tables/fields.json) that only \
                 minor {FORMAT_MINOR_FIELD_OBJECT_REFS} models; refusing rather than silently \
                 keeping or dropping the referenced-object targets"
            ),
        ));
    }
    Ok(())
}
