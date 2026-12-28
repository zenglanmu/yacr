//! The active drawing sheet's standard paper format (`cad_status.sheetFormat`).
//!
//! A sheet's format is not a stored layout field: it is recognised from the
//! four border lines `MAKEDRAWING`/`NEWSHEET`/`SHEETFORMAT` draw on layer 0 in
//! paper space (see `cad_app::current_sheet_format`). It is derived from the
//! authoritative drawing on every snapshot, never mirrored in the chrome.

use cad_db::DrawingDatabase;
use cad_domain::LayoutId;

use super::super::*;

/// Derive the active paper layout's standard format token (`A4`..`A0` or
/// `ANSI_A`..`ANSI_E`).
///
/// * `None` without a document;
/// * `None` while model space is the active space;
/// * `None` when the active paper layout carries no standard frame;
/// * otherwise the recognized sheet format token.
pub(super) fn project(
    drawing: Option<&DrawingDatabase>,
    active_space: &CadActiveSpace,
) -> Option<String> {
    let drawing = drawing?;
    let CadActiveSpace::Paper { id } = active_space else {
        return None;
    };
    cad_app::current_sheet_format(drawing, LayoutId(*id)).map(|format| format.token().to_string())
}
