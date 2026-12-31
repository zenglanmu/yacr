//! Lower-minor read gate for the per-dimension text-format snapshot
//! (`.ymodel` minor 123; 122 is the dynamic-block instance parameter tier).
//!
//! Kept in its own module so `max_entry_bytes_gate.rs` stays inside the
//! code-size gate.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::minor::{FORMAT_MINOR_DIMENSION_TEXT_FORMAT, FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT};

/// Refuse a lower-minor archive carrying a `cad:Dimension` whose
/// `style.text_format` object holds the minor-126 `tolerance_vertical` or
/// `fraction_format` key: a pre-126 reader would refuse the unknown field, and
/// dropping `DIMTOLJ`/`DIMFRAC` would lay the tolerance stack or fraction out
/// differently on resave. Checked before the minor-123 gate so such an archive
/// reports its own 126 tier.
pub(crate) fn reject_dimension_text_format_layout_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT
        && snapshot.has_dimension_text_format_layout()
    {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a dimension text-format \
                 layout key (`tolerance_vertical` or `fraction_format` in a `cad:Dimension` \
                 payload's `style.text_format`) that only minor \
                 {FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT} models; refusing rather than decoding \
                 the unknown field as an invalid document or silently dropping the DIMTOLJ \
                 tolerance alignment or DIMFRAC fraction style"
            ),
        ));
    }
    Ok(())
}

/// Refuse a lower-minor archive carrying a `cad:Dimension` whose `style` object
/// has the sparse `text_format` key: a pre-123 reader would fail to decode the
/// unknown field as an invalid document instead of `unsupported_minor`, while
/// dropping the snapshot would lose the tolerance/alternate-unit/angular values
/// that drive the measurement text.
pub(crate) fn reject_dimension_text_format_below_minor(
    minor: u32,
    snapshot: &DocumentSnapshot,
) -> Result<(), StoreError> {
    if minor < FORMAT_MINOR_DIMENSION_TEXT_FORMAT && snapshot.has_dimension_text_format() {
        return Err(StoreError::new(
            markers::UNSUPPORTED_MINOR,
            format!(
                "the archive is stamped minor {minor}, but it carries a dimension text-format \
                 snapshot (`style.text_format` in a `cad:Dimension` payload) that only minor \
                 {FORMAT_MINOR_DIMENSION_TEXT_FORMAT} models; refusing rather than decoding the \
                 unknown field as an invalid document or silently dropping the tolerance, \
                 alternate-unit or angular style values"
            ),
        ));
    }
    Ok(())
}
