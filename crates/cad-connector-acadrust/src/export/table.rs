//! TABLE export: a real DXF `ACAD_TABLE` entity built from the domain grid.
//!
//! The entity is written from the domain definition
//! (`frame + columns + rows + style/name/description`), never from the derived
//! display: the display is what this build renders, the `ACAD_TABLE` record is
//! what AutoCAD recomputes. Row heights, column widths/names, cell text, cell
//! text height and style name, cell alignment and text rotation, merge spans and
//! the table name/description are written from the model.
//!
//! Honest deviations (always `Converted`, never `Exact`):
//!
//! * the `TABLESTYLE` object **is** written (all three row value sets — data,
//!   title and header — plus the margins and the title/header suppression flags)
//!   and the entity points at it, so the style name, its per-row values and the
//!   title/header row classification round-trip;
//! * block content and contents after the first are not representable (the
//!   model keeps only the first content's text), so they are not written; a
//!   cell that carries a modeled `TableCell` field row is rewritten by the
//!   field pass into a real field content wrapping the cell's cached text,
//!   while a FIELD content with no modeled row stays static text;
//! * the per-cell appearance **is** written: content colour (group 64),
//!   background fill (63 + 283) and each border edge's colour/lineweight
//!   (65-69, 275-279), plus the same four fields per `TABLESTYLE` row record
//!   (62/63/283 and 64-69/274-279). Colours are stored as sRGB and written back
//!   as the nearest ACI index — the only colour form these groups carry for a
//!   plain TABLE entity — so a palette colour round-trips exactly and a true
//!   colour canonicalises to the nearest palette entry, which the conversion
//!   reason names. A per-border line **type** **name** is stored and written back
//!   as the matching document LINETYPE handle when the name resolves; an
//!   unresolved name keeps the default handle and is reported. The display still
//!   does not draw dashed borders (no per-primitive dash source);
//! * a cell's border double-line spacing and border type ride acadrust's
//!   companion `TABLECONTENT` object (0.6.9 writes one beside every
//!   `ACAD_TABLE` it exports and derives it from the entity record), so they
//!   round-trip through that object rather than the entity's own legacy groups.
//!
//! A block-embedded table is written at its placed coordinates: the accumulated
//! INSERT transform is applied through [`cad_db::transform_geometry`]
//! (translation + rotation + uniform scale), and a placement this grid cannot
//! represent (a tilt, mirror, or non-uniform scale) is recorded as a named
//! `Dropped` reason rather than written at block-local coordinates.

#![allow(unused_imports, unused_macros)]
use acadrust::entities::{
    CellEdgeFlags, CellStateFlags, CellStyle, CellStylePropertyFlags, EntityType,
    Table as AcadTable, TableCell,
};
use acadrust::objects::{ObjectType, TableCellBorder, TableStyle as AcadTableStyle};
use acadrust::{CadDocument, Handle};
use cad_db::{transform_geometry, DbEntity};
use cad_domain::*;

use super::common::{common_for, v3};
use super::entity::{kind_name, EntityContext, ExportAccumulator};
use super::report::MappingOutcome;
use super::tables::ensure_text_style;

mod reason_content_kinds;
mod table_style_record;
#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
pub(crate) use reason_content_kinds::{
    apply_cell_margins, emit_table, ensure_table_style, existing_table_style_handle,
    table_needs_content, table_style_dictionary, text_style_handle, RowTextStyle,
    REASON_CELL_APPEARANCE, REASON_CELL_GRID, REASON_CELL_LINEWEIGHT, REASON_CONTENT_KINDS,
    REASON_STYLE_TEXT_LOSSES,
};
pub(crate) use table_style_record::{
    apply_cell, border_linetype_handle, border_matches, dxf_color, dxf_lineweight,
    is_document_default_style, resolve_table_border_linetypes, row_is_record_default,
    row_style_matches, table_cell_border, table_style_matches, table_style_record, write_row_style,
    BorderLineTypes,
};
