//! The post-creation table commands: `TABLEDIT MERGE|UNMERGE|FORMAT`,
//! `TABLEDIT INSERTROW ABOVE|BELOW|DELETEROW|INSERTCOL LEFT|RIGHT|DELETECOL`,
//! `MATCHCELL` and `TABLESTYLE`.
//!
//! All three are **Work-only** and share the same shape as the cell-text edit in
//! [`super::table_edit`]: the pre-selection is the object input (exactly one
//! directly addressable `Table`), the new definition is produced by the domain
//! writers in [`cad_domain::TableGeometry`] (which rebuild the derived display),
//! and the whole change is staged as **one** `update_entity` in one transaction /
//! one undo step. A refusal happens before that transaction, so it writes
//! nothing, bumps no revision and records no history.
//!
//! Stable refusal codes (each carries the command's own prefix):
//!
//! * `tabledit.payload` / `.no_selection` / `.multiple` / `.not_table` /
//!   `.out_of_range` / `.unchanged` / `.format_empty` — the shared pre-selection
//!   and addressing refusals, byte-identical to the cell-text form;
//! * `tabledit.format_color` / `.format_lineweight` — an ACI index or a
//!   lineweight outside the value set the DXF record can carry exactly
//!   (`1..=255`, the canonical AutoCAD weights), refused rather than snapped;
//! * `tabledit.format_unsupported` — a recognised `TABLEDIT FORMAT` field this
//!   build cannot store (**border line type**), with the reason;
//! * `table.merge_span` / `.merge_out_of_grid` / `.merge_covered` /
//!   `.merge_overlap` / `.not_merged` — the domain writers' structural merge
//!   refusals, kept under the model's own stable `table.*` prefix so the model
//!   and the command answer the same code;
//! * `tabledit.no_cell` / `.too_large` and the pure `table.op_*` codes
//!   (`table.op_last_row`, `table.op_last_column`, `table.op_out_of_range`,
//!   `table.op_empty`, grid structural codes) — the current-cell row/column
//!   edits; the pure operators own the merge/margin remap and structural
//!   refusals;
//! * `matchcell.payload` / `.no_selection` / `.multiple` / `.not_table` /
//!   `.out_of_range` / `.no_targets` / `.unchanged`;
//! * `tablestyle.payload` / `.no_selection` / `.multiple` / `.not_table` /
//!   `.empty` / `.invalid` (a non-finite/negative margin or a non-finite/
//!   non-positive text height).
//!
//! Typed spellings (parsed in `cad_ui_core::session`):
//!
//! * `TABLEDIT MERGE <row> <col> <height> <width>`
//! * `TABLEDIT UNMERGE <row> <col>`
//! * `TABLEDIT FORMAT <row> <col> [ALIGN <TL|TC|TR|ML|MC|MR|BL|BC|BR>]
//!   [ROTATION <degrees>] [COLOR <aci|BYLAYER>] [FILL <aci|NONE>]
//!   [LINEWEIGHT <mm|BYLAYER>] [BORDERCOLOR <aci|BYLAYER>]`
//! * `TABLEDIT STYLE <name>` — the `TABLESTYLE <name>` write, reached through the
//!   `TABLEDIT` selector
//! * `TABLEDIT INSERTROW ABOVE|BELOW`, `TABLEDIT DELETEROW`,
//!   `TABLEDIT INSERTCOL LEFT|RIGHT`, `TABLEDIT DELETECOL` — current-cell
//!   row/column edits through the pure `table_entity` operators
//! * `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> [<dst_row> <dst_col> ...]`
//! * `TABLESTYLE` (read-only report) and `TABLESTYLE [<name>] [DESC <text>]
//!   [MARGIN <h> <v>] [ROW <DATA|TITLE|HEADER>] [HEIGHT <h>] [TEXTSTYLE <name>]
//!   [ALIGN <code>] [COLOR <aci|BYLAYER>] [FILL <aci|NONE>]
//!   [LINEWEIGHT <mm|BYLAYER>] [BORDERCOLOR <aci|BYLAYER>]
//!   [BORDER <TOP|RIGHT|BOTTOM|LEFT|ALL> <ON|OFF|DOUBLE>
//!   [<spacing>]] [TITLE <ON|OFF>] [HEADER <ON|OFF>]`
//!
//! `TABLEDIT <row> <col> [text]` itself is unchanged and still lives in
//! [`super::table_edit`]. Cell blocks/fields (`TINSERT`, `FIELD`) stay named
//! refusals: this build has no block-in-cell or field model.

#![allow(unused_imports, unused_macros)]
use super::table_edit::{
    apply_grid_operation, commit_table_geometry, select_table, table_refusal, TableSelection,
    MAX_TABLE_CELLS, MAX_TABLE_COLS, MAX_TABLE_ROWS,
};
use super::table_format::{
    borders_color_label, borders_label, borders_lineweight_label, color_label, row_sets_label,
    suppression_label, STYLE_GAPS,
};
use super::*;
use crate::app_drawing::table_payload::{
    aci_srgb, canonical_lineweight_hundredths, TableCellAddress, TableColorValue,
    TableLineweightValue, TableMarginValue, TablePayload, TableRowStyleCommand, TableStyleCommand,
    TableStyleEdge, TableStyleRowScope,
};
use cad_domain::{
    StyleId, TableCellAppearanceEdit, TableCellMargins, TableCellMarginsEdit, TableFieldEdit,
    TableGeometry, TableRowKind, TableRowStyle, TableStyleValues,
};

mod color_edit;
#[allow(clippy::module_inception)]
mod table_ops;
mod table_style;
pub(crate) use color_edit::{
    color_edit, lineweight_edit, margin_edit, resolve_color_choice, resolve_lineweight_choice,
};
pub(crate) use table_style::{
    address_label, apply_row_style_command, apply_style_command, cad_error_detail,
    covered_text_count, payload_name, re_resolved_cells, resolve_cell, resolve_text_style,
};
