//! Typed-argument grammars for the table commands (`TABLE`, `-TABLE`,
//! `TABLEDIT`, `MATCHCELL`, `TABLESTYLE`, `TABLEEXPORT`).
//!
//! Every parser is pure and strict: it admits only the documented tokens and
//! never clamps, defaults or repairs. The command layer re-validates the payload
//! (dimension caps, positive sizes, finite origin, 1-based cell range against
//! the selected table) and is the authority for the named refusals.
//!
//! Full contracts: `crate::app_drawing::table_edit` (creation and cell text) and
//! `crate::app_drawing::table_ops` (merge/format/style/match), re-exported from
//! `cad-app`; `crate::session::table_export` owns `TABLEEXPORT`.
//!
//! * `TABLE <rows> <cols> <col_width> <row_height> <x> <y>` — an empty grid on
//!   the world XY plane. `rows`/`cols` are positive integers (the command caps
//!   them), the two sizes are positive decimals and the origin is a pair of
//!   signed decimals.
//! * `-TABLE …` — the same grammar with the command-line selector spelling.
//! * `TABLEDIT <row> <col> [text...]` — a **1-based** cell address followed by
//!   the text remainder. The remainder is the rest of the line with spaces
//!   preserved (only leading whitespace is dropped) and may be empty, which
//!   clears the cell.
//! * `TABLEDIT MERGE <row> <col> <height> <width>` — merge the range anchored at
//!   the 1-based cell.
//! * `TABLEDIT UNMERGE <row> <col>` — split the range covering the cell.
//! * `TABLEDIT FORMAT <row> <col> [ALIGN <TL|TC|TR|ML|MC|MR|BL|BC|BR>]
//!   [ROTATION <degrees>] [COLOR <aci|BYLAYER>] [FILL <aci|NONE>]
//!   [LINEWEIGHT <mm|BYLAYER>] [BORDERCOLOR <aci|BYLAYER>]
//!   [BORDER [ALL] <ON|OFF|SINGLE|DOUBLE> [<spacing>]]
//!   [MARGIN <l> <t> <r> <b>|INHERIT]` — set the cell's own text alignment,
//!   rotation, text colour, background fill, the four border edges'
//!   colour/lineweight/visibility/type (a spacing above zero is the `Double`
//!   border type) and the cell's `GRIDFORMAT` margins. A **border line type**
//!   stays refused by name (`tabledit.format_unsupported`): the only DXF group is
//!   an `LTYPE` handle, this writer emits no per-cell border line type, and this
//!   build's fragment expansion has no per-primitive dash source, so a stored
//!   value could neither draw nor round-trip.
//! * `TABLEDIT INSERTROW ABOVE|BELOW`, `TABLEDIT DELETEROW`,
//!   `TABLEDIT INSERTCOL LEFT|RIGHT`, `TABLEDIT DELETECOL` — insert or delete
//!   one row/column anchored on the current `tableCell` of the selected table.
//!   The pure grid operators own the merge/margin remap rules and the named
//!   structural refusals (`table.op_last_row`, `table.op_last_column`,
//!   `table.op_out_of_range`, `table.op_empty`); the command refuses by name
//!   (`tabledit.no_cell`) when there is no current cell for the selected table.
//! * `TABLEDIT STYLE <name>` — assign the table's style (the `TABLESTYLE <name>`
//!   write through the `TABLEDIT` selector).
//! * `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> [<dst_row> <dst_col> …]`
//!   — copy the source cell's whole format onto every destination cell.
//! * `TABLESTYLE` — the read-only report; `TABLESTYLE [<name>] [DESC <text>]
//!   [MARGIN <h> <v>] [ROW <DATA|TITLE|HEADER>] [HEIGHT <h>] [TEXTSTYLE <name>]
//!   [ALIGN <code>] [COLOR <aci|BYLAYER>] [FILL <aci|NONE>]
//!   [LINEWEIGHT <mm|BYLAYER>] [BORDERCOLOR <aci|BYLAYER>]
//!   [BORDER <TOP|RIGHT|BOTTOM|LEFT|ALL> <ON|OFF|SINGLE|DOUBLE> [<spacing>]]
//!   [TITLE <ON|OFF>] [HEADER <ON|OFF>]` — the style write. `ROW` scopes the
//!   **following** row-scoped fields (`HEIGHT`, `TEXTSTYLE`, `ALIGN`, `COLOR`,
//!   `FILL`, `LINEWEIGHT`, `BORDERCOLOR`, `BORDER`) to one row type; without it
//!   they reach all three value sets.
//! * `TABLEEXPORT <path.csv>` — one CSV file; the whole remainder is the path
//!   (see `super::table_export`).

#![allow(unused_imports, unused_macros)]
use cad_app::{
    table_entity::TableGridOperation, TableCellAddress, TableCellBorderCommand, TableCellLockScope,
    TableColorValue, TableCreateCommand, TableDataFormatCommand, TableEditCommand,
    TableLineweightValue, TableMarginValue, TablePayload, TableRowStyleCommand, TableStyleCommand,
    TableStyleEdge, TableStyleRowScope,
};
use cad_domain::{
    Point3, TableCellAlignment, TableCellFormat, TableCellMargins, TableDirection, TableRowKind,
    TableUnitType,
};

use super::arguments::{parse_positive_decimal, parse_signed_decimal};

mod table_selector;
mod tabledit_format_refusal;
pub(crate) use table_selector::{
    is_format_field, parse_cell_border, parse_cell_color, parse_cell_margin,
    parse_positive_integer, parse_tabledit_format, split_first_token,
};
pub use table_selector::{
    parse_table_create_argument, parse_tabledit_argument, parse_tabledit_option_argument,
    DASH_TABLE_SELECTOR, MATCHCELL_SELECTOR, TABLEDIT_SELECTOR, TABLEEXPORT_SELECTOR,
    TABLESTYLE_SELECTOR, TABLE_SELECTOR,
};
pub(crate) use tabledit_format_refusal::{
    current_row_group, is_numberish, is_tablestyle_field, parse_non_negative_decimal, parse_on_off,
    parse_style_edge,
};
pub use tabledit_format_refusal::{
    invalid_matchcell_argument_reason, invalid_tablestyle_argument_reason,
    parse_matchcell_argument, parse_tablestyle_argument, tabledit_format_refusal,
};
