//! Lower-minor read gates for the table fidelity fields (minor 115) and the
//! attribute single-line value (minor 116).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::{
    FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE, FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE,
};

/// Refuse a lower-minor archive carrying an attribute `single_line_value`: a
/// pre-116 reader refuses the unknown sparse key, and silently dropping it
/// would lose the DXF group-1 single-line value kept beside a multi-line
/// attribute.
pub(crate) fn reject_attribute_single_line_value_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE
        && snapshot.has_attribute_single_line_value()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries an attribute \
                 `single_line_value` that only minor {FORMAT_MINOR_ATTRIBUTE_SINGLE_LINE_VALUE} \
                 models; refusing rather than silently dropping the stored single-line value"
            ),
        ));
    }
    Ok(())
}

/// Refuse a lower-minor archive carrying a table row text angle or a per-border
/// line-type name: a pre-115 reader would ignore the row angle and drop the line
/// type instead of drawing/exporting them.
pub(crate) fn reject_table_fidelity_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE
        && (snapshot.has_table_row_rotation() || snapshot.has_table_border_linetype())
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries table row text angle or \
                 border line-type data that only minor \
                 {FORMAT_MINOR_TABLE_ROW_ROTATION_BORDER_LINETYPE} models; refusing rather than \
                 silently dropping the stored row rotation or border line type"
            ),
        ));
    }
    Ok(())
}
