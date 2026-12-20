//! The `cad:Table` payload (ADR-0037 D8).
//!
//! A table stores its plane frame, the column/row grid with every cell's content
//! and resolved appearance, the `TABLESTYLE` snapshot, the sparse per-cell
//! margin overrides, the linked-data name/description **and the derived display
//! cache**, primitives and their per-primitive appearance in lockstep.
//!
//! Phase 1 persists that cache verbatim: `TableGeometry::new` validates the grid
//! and rebuilds the cache, and `from_import` clamps merge spans and rebuilds it.
//! Restoring through either would replace stored display data on the first save
//! (ADR-0037 D8) and could reject a legacy grid, so the reader calls
//! `TableGeometry::from_persisted`.
//!
//! The margin overrides are stored as a flat list of addressed cells — the same
//! sparse shape the model keeps (a cell with no override has no entry), not a
//! dense grid.

#![allow(unused_imports, unused_macros)]
use serde_json::Value;

use super::{fields, object, PayloadError};
use crate::ymodel::json::{self, ObjectReader};
use crate::{
    SemanticGeometry, TableBorder, TableCellAlignH, TableCellAlignV, TableCellAlignment,
    TableCellBorders, TableCellFormat, TableCellGeometry, TableCellMargins, TableCellState,
    TableColumnGeometry, TableDirection, TableDisplayAppearance, TableFrame, TableGeometry,
    TableRowGeometry, TableRowStyle, TableStyleValues,
};

// ---------------------------------------------------------------------------
// The entity.
// ---------------------------------------------------------------------------

mod decode_row_style;
mod encode_table;
pub(crate) use decode_row_style::{
    decode_appearance, decode_display, decode_margin_entry, decode_row_style, encode_appearance,
    encode_margin_entry,
};
pub(crate) use encode_table::{
    decode_alignment, decode_border, decode_borders, decode_cell, decode_cell_format,
    decode_column, decode_frame, decode_row, decode_style, decode_table, encode_alignment,
    encode_border, encode_borders, encode_cell, encode_color, encode_column, encode_frame,
    encode_row, encode_row_style, encode_style, encode_table,
};
