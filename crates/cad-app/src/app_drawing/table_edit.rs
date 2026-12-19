//! `TABLE` / `-TABLE` creation, `TABLEDIT` cell-text editing and the
//! current-cell row/column edits on the existing
//! [`SemanticGeometry::Table`](cad_domain::SemanticGeometry::Table) model.
//!
//! Both commands are **Work-only** and write through the normal drawing path.
//! Creation inserts one real `TableGeometry` through the shared
//! [`Application::commit_new_entity`] funnel (active layer, model space, one
//! transaction / one undo step). `TABLEDIT` is a pre-selection edit: it re-reads
//! the one selected table inside the command, replaces exactly one cell's text
//! with [`cad_domain::TableGeometry::with_cell_text`] (which rebuilds the derived
//! display) and stages one `update_entity` in one transaction / one undo step.
//!
//! The typed creation grammar is the declared v1 form (AutoCAD opens a dialog):
//!
//! `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`
//!
//! The table is built on the world XY plane (`+X` horizontal, `+Z` normal) with
//! empty cells, the `Standard` style, [`cad_domain::DEFAULT_CELL_TEXT_HEIGHT`]
//! and single visible borders on all four edges. There are no merges.
//!
//! `TABLEDIT <row> <col> [text...]` addresses a cell **1-based** (row, column);
//! an empty text remainder clears the cell. An identical string is
//! `tabledit.unchanged` and opens no transaction.
//!
//! `TABLEDIT INSERTROW ABOVE|BELOW`, `TABLEDIT DELETEROW`,
//! `TABLEDIT INSERTCOL LEFT|RIGHT` and `TABLEDIT DELETECOL` edit the grid
//! structure anchored on the session's current `tableCell` for the one
//! selected table. [`row_column`] projects the stored table through the pure
//! `table_entity` grid operators, keeps every existing cell's style/text and
//! writes the whole new definition in one transaction / one undo step.
//!
//! Stable refusal codes (every one happens before a transaction, so a refused
//! command writes nothing, bumps no revision and records no history):
//!
//! * `table.invalid_dimensions` — zero rows or columns;
//! * `table.create_too_large` — more than [`MAX_TABLE_ROWS`]/[`MAX_TABLE_COLS`]
//!   rows/columns or more than [`MAX_TABLE_CELLS`] total cells;
//! * `table.invalid_origin` — a non-finite origin;
//! * `table.invalid_size` — a non-finite or non-positive column width / row
//!   height, or a non-finite total extent;
//! * `tabledit.payload` / `.no_selection` / `.multiple` / `.not_table` /
//!   `.out_of_range` / `.no_cell` / `.too_large`;
//! * the pure row/column operator codes (`table.op_last_row`,
//!   `table.op_last_column`, `table.op_out_of_range`, `table.op_empty` and the
//!   grid structural codes).
//!
//! The post-creation table edits live in [`super::table_ops`] (`TABLEDIT
//! MERGE|UNMERGE`, `MATCHCELL`, `TABLESTYLE`) and share this module's selection
//! rule and commit funnel. `TABLEEXPORT` is a typed command-line export in
//! `cad_ui_core::session::table_export` (one CSV file through the host's
//! user-named-file write channel). `TINSERT` (a block inside a cell) and
//! `FIELD`/`UPDATEFIELD` stay named refusals: this build has no block-in-cell
//! and no field model.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{TableCreateCommand, TableEditCommand};
use cad_domain::{
    TableBorder, TableCellBorders, TableCellGeometry, TableColumnGeometry, TableFrame,
    TableGeometry, TableParts, TableRowGeometry, DEFAULT_CELL_TEXT_HEIGHT,
};

mod max_table_rows;
mod row_column;
mod table_parts;
pub(crate) use max_table_rows::{commit_table_geometry, select_table, TableSelection};
pub use max_table_rows::{MAX_TABLE_CELLS, MAX_TABLE_COLS, MAX_TABLE_ROWS};
pub(crate) use row_column::apply_grid_operation;
pub(crate) use table_parts::{empty_cell, table_out_of_range, table_parts, table_refusal};
