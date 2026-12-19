//! Pure table cell/format and row/column models.
//!
//! This module is intentionally **not** wired to the database, commands,
//! session state, wire protocol or UI. It provides two independent value
//! models for the core table work:
//!
//! * [`format`] — [`format::TableCellFormat`]: the verbatim
//!   `data_type` / `unit_type` / `format_string` triple, a conservative
//!   render subset with `tabledit.format_conflict` refusals, and the constant
//!   option-visibility matrix in [`visibility`];
//! * [`grid`] / [`ops`] — [`grid::TableGrid`] plus the six pure row/column
//!   operators (`insert_row_above`, `insert_row_below`, `delete_row`,
//!   `insert_column_left`, `insert_column_right`, `delete_column`) that remap
//!   merge spans, margins, row heights and column widths according to the
//!   table direction and return a new grid and a change summary.
//!
//! Nothing here changes the existing `TABLEDIT` command behaviour, adds a
//! format engine/wire field, or raises `FORMAT_MINOR`.

pub mod format;
pub mod grid;
pub mod ops;
pub mod visibility;

pub use format::{
    TableCellDataType, TableCellFormat, TableCellValue, TableFormatError, TableFormatReason,
    TableUnitType, FORMAT_CONFLICT_CODE,
};
pub use grid::{
    MergeAnchor, TableCell, TableCellMargins, TableColumn, TableDirection, TableGrid,
    TableGridError, TableRow,
};
pub use ops::{MergeRemap, MergeRemapKind, TableGridChange, TableGridOperation};
pub use visibility::{
    visibility, CellFormatField, CellFormatVisibility, VISIBILITY_COLUMNS, VISIBILITY_MATRIX,
    VISIBILITY_ROWS,
};

#[cfg(test)]
mod tests;
