//! A pure table grid used by the row/column operators.
//!
//! The grid is a plain value model: it owns no database handle and no session
//! state. Rows are stored in **reading order** (index 0 is the first row a
//! reader meets: the title row when the table has one). [`TableDirection`]
//! decides where that first row is drawn:
//!
//! * `Down` — reading order runs top to bottom (title/header rows at the top);
//! * `Up` — reading order runs bottom to top (title/header rows at the bottom).
//!
//! Merged cells follow the same canonical rule the domain table uses: the
//! **anchor** cell carries `merge_height` / `merge_width` (each at least 1) and
//! an anchor spans `height` rows by `width` columns; every covered address has
//! its own placeholder cell whose span is 1 x 1 and whose content is ignored.
//! A cell is an anchor when either span is greater than 1.
//!
//! Invariants enforced by [`TableGrid::new`] (and re-checked by every
//! operator before it returns):
//!
//! * an empty grid is `0 rows x 0 columns`; otherwise at least one row and one
//!   column exist and every row has exactly one cell per column;
//! * row heights and column widths are finite and positive;
//! * margin overrides are finite when present (absent means "inherit");
//! * merge spans are at least 1, stay inside the grid, and never overlap (a
//!   covered cell may not itself be an anchor).
//!
//! The stable structural refusal codes are:
//!
//! * `table.grid_ragged` — rows and columns disagree;
//! * `table.grid_invalid_size` — non-finite/non-positive width/height or a
//!   non-finite margin;
//! * `table.merge_span` — a zero merge span;
//! * `table.merge_out_of_grid` — an anchor's span reaches past the grid;
//! * `table.merge_overlap` — two anchors cover the same address;
//! * `table.op_out_of_range` — an operator's row/column index is outside the grid;
//! * `table.op_empty` — a row/column operator was asked to edit an empty grid;
//! * `table.op_last_row` / `table.op_last_column` — the operator would remove
//!   the last row/column (a 1 x 1 table stays 1 x 1).

use std::fmt;

use cad_domain::TableCellState;

use super::format::TableCellFormat;

/// Which way the table reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableDirection {
    /// Reading order top to bottom; the title/header rows are at the top.
    Down,
    /// Reading order bottom to top; the title/header rows are at the bottom.
    Up,
}

impl TableDirection {
    /// Stable token (`Down` / `Up`).
    pub fn label(self) -> &'static str {
        match self {
            TableDirection::Down => "Down",
            TableDirection::Up => "Up",
        }
    }
}

/// One cell's four independent margin overrides. `None` inherits.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TableCellMargins {
    pub left: Option<f64>,
    pub top: Option<f64>,
    pub right: Option<f64>,
    pub bottom: Option<f64>,
}

impl TableCellMargins {
    /// No overrides: every edge inherits.
    pub const INHERIT: TableCellMargins = TableCellMargins {
        left: None,
        top: None,
        right: None,
        bottom: None,
    };

    /// A uniform inset override on all four edges.
    pub const fn uniform(value: f64) -> Self {
        TableCellMargins {
            left: Some(value),
            top: Some(value),
            right: Some(value),
            bottom: Some(value),
        }
    }

    /// Whether any edge overrides its inherited margin.
    pub fn has_override(&self) -> bool {
        self.left.is_some() || self.top.is_some() || self.right.is_some() || self.bottom.is_some()
    }

    fn validate(&self) -> Result<(), TableGridError> {
        for value in [self.left, self.top, self.right, self.bottom]
            .into_iter()
            .flatten()
        {
            if !value.is_finite() {
                return Err(grid_invalid_size(format!(
                    "cell margin must be finite, got {value}"
                )));
            }
        }
        Ok(())
    }
}

/// One table cell.
#[derive(Debug, Clone, PartialEq)]
pub struct TableCell {
    pub text: String,
    /// Number of rows the cell spans; at least 1. Meaningful on an anchor.
    pub merge_height: u32,
    /// Number of columns the cell spans; at least 1. Meaningful on an anchor.
    pub merge_width: u32,
    pub margins: TableCellMargins,
    pub format: TableCellFormat,
    /// The cell's state byte (locks / linked flags); moves with the cell.
    pub state: TableCellState,
}

impl Default for TableCell {
    fn default() -> Self {
        TableCell::empty()
    }
}

impl TableCell {
    /// An empty, unmerged cell with inherited margins and the default format.
    pub fn empty() -> Self {
        TableCell {
            text: String::new(),
            merge_height: 1,
            merge_width: 1,
            margins: TableCellMargins::INHERIT,
            format: TableCellFormat::default(),
            state: TableCellState::NONE,
        }
    }

    /// An unmerged cell holding text.
    pub fn text(text: impl Into<String>) -> Self {
        TableCell {
            text: text.into(),
            ..TableCell::empty()
        }
    }

    /// Set the merge span (rows, columns); at least 1 each.
    pub fn with_merge(mut self, height: u32, width: u32) -> Self {
        self.merge_height = height;
        self.merge_width = width;
        self
    }

    /// Set the margin overrides.
    pub fn with_margins(mut self, margins: TableCellMargins) -> Self {
        self.margins = margins;
        self
    }

    /// Set the format triple.
    pub fn with_format(mut self, format: TableCellFormat) -> Self {
        self.format = format;
        self
    }

    /// Set the cell state byte.
    pub fn with_state(mut self, state: TableCellState) -> Self {
        self.state = state;
        self
    }
}

/// One table column.
#[derive(Debug, Clone, PartialEq)]
pub struct TableColumn {
    pub width: f64,
    pub name: String,
}

impl TableColumn {
    /// A column with a width and a name.
    pub fn new(width: f64, name: impl Into<String>) -> Self {
        TableColumn {
            width,
            name: name.into(),
        }
    }

    /// A column with a width and an empty name.
    pub fn sized(width: f64) -> Self {
        TableColumn::new(width, "")
    }
}

/// One table row.
#[derive(Debug, Clone, PartialEq)]
pub struct TableRow {
    pub height: f64,
    pub cells: Vec<TableCell>,
}

impl TableRow {
    /// A row with a height and explicit cells.
    pub fn new(height: f64, cells: Vec<TableCell>) -> Self {
        TableRow { height, cells }
    }

    /// A row of empty cells.
    pub fn filled(height: f64, column_count: usize) -> Self {
        TableRow {
            height,
            cells: (0..column_count).map(|_| TableCell::empty()).collect(),
        }
    }
}

/// A merge anchor discovered from the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MergeAnchor {
    pub row: usize,
    pub column: usize,
    pub height: u32,
    pub width: u32,
}

/// A pure table grid.
#[derive(Debug, Clone, PartialEq)]
pub struct TableGrid {
    pub(super) direction: TableDirection,
    pub(super) columns: Vec<TableColumn>,
    pub(super) rows: Vec<TableRow>,
}

impl TableGrid {
    /// Build a validated grid.
    pub fn new(
        direction: TableDirection,
        columns: Vec<TableColumn>,
        rows: Vec<TableRow>,
    ) -> Result<Self, TableGridError> {
        let grid = TableGrid {
            direction,
            columns,
            rows,
        };
        grid.validate()?;
        Ok(grid)
    }

    /// The empty 0 x 0 grid (no direction-specific rows yet).
    pub fn empty(direction: TableDirection) -> Self {
        TableGrid {
            direction,
            columns: Vec::new(),
            rows: Vec::new(),
        }
    }

    /// A rectangular grid of empty cells with uniform sizes.
    pub fn uniform(
        direction: TableDirection,
        rows: usize,
        columns: usize,
        column_width: f64,
        row_height: f64,
    ) -> Result<Self, TableGridError> {
        if rows == 0 || columns == 0 {
            return Err(TableGridError::new(
                "table.grid_ragged",
                format!(
                    "a uniform table needs at least one row and one column, got {rows} x {columns}"
                ),
            ));
        }
        let column_count = columns;
        let columns: Vec<TableColumn> = (0..column_count)
            .map(|index| TableColumn::new(column_width, format!("C{}", index + 1)))
            .collect();
        let rows: Vec<TableRow> = (0..rows)
            .map(|_| TableRow::filled(row_height, column_count))
            .collect();
        TableGrid::new(direction, columns, rows)
    }

    /// The table direction.
    pub fn direction(&self) -> TableDirection {
        self.direction
    }

    /// The columns in left-to-right order.
    pub fn columns(&self) -> &[TableColumn] {
        &self.columns
    }

    /// The rows in reading order.
    pub fn rows(&self) -> &[TableRow] {
        &self.rows
    }

    /// Number of rows.
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// Number of columns.
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// Whether the grid has no rows and no columns.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.columns.is_empty()
    }

    /// The cell at a 0-based reading-order address, if inside the grid.
    pub fn cell(&self, row: usize, column: usize) -> Option<&TableCell> {
        self.rows.get(row)?.cells.get(column)
    }

    /// The merge anchors in row-major order.
    pub fn merge_anchors(&self) -> Vec<MergeAnchor> {
        let mut anchors = Vec::new();
        for (row_index, row) in self.rows.iter().enumerate() {
            for (column_index, cell) in row.cells.iter().enumerate() {
                if cell.merge_height > 1 || cell.merge_width > 1 {
                    anchors.push(MergeAnchor {
                        row: row_index,
                        column: column_index,
                        height: cell.merge_height,
                        width: cell.merge_width,
                    });
                }
            }
        }
        anchors
    }

    /// The anchor address that owns `(row, column)`, or `None` outside the grid.
    pub fn merge_anchor(&self, row: usize, column: usize) -> Option<(usize, usize)> {
        self.cell(row, column)?;
        for anchor in self.merge_anchors() {
            let height = anchor.height as usize;
            let width = anchor.width as usize;
            if row >= anchor.row
                && row < anchor.row + height
                && column >= anchor.column
                && column < anchor.column + width
            {
                return Some((anchor.row, anchor.column));
            }
        }
        Some((row, column))
    }

    /// Whether `(row, column)` is inside the grid and covered by another cell's
    /// merge range.
    pub fn is_covered(&self, row: usize, column: usize) -> bool {
        self.merge_anchor(row, column)
            .map(|anchor| anchor != (row, column))
            .unwrap_or(false)
    }

    /// Number of cells with at least one margin override.
    pub fn margin_cell_count(&self) -> usize {
        self.rows
            .iter()
            .flat_map(|row| row.cells.iter())
            .filter(|cell| cell.margins.has_override())
            .count()
    }

    /// Re-check every invariant.
    pub fn validate(&self) -> Result<(), TableGridError> {
        if self.rows.is_empty() && self.columns.is_empty() {
            return Ok(());
        }
        if self.rows.is_empty() || self.columns.is_empty() {
            return Err(TableGridError::new(
                "table.grid_ragged",
                format!(
                    "a table needs both rows and columns or neither; got {} rows x {} columns",
                    self.rows.len(),
                    self.columns.len()
                ),
            ));
        }
        for column in &self.columns {
            if !column.width.is_finite() || column.width <= 0.0 {
                return Err(grid_invalid_size(format!(
                    "column width must be finite and positive, got {}",
                    column.width
                )));
            }
        }
        for (row_index, row) in self.rows.iter().enumerate() {
            if row.cells.len() != self.columns.len() {
                return Err(TableGridError::new(
                    "table.grid_ragged",
                    format!(
                        "row {row_index} has {} cells but the table has {} columns",
                        row.cells.len(),
                        self.columns.len()
                    ),
                ));
            }
            if !row.height.is_finite() || row.height <= 0.0 {
                return Err(grid_invalid_size(format!(
                    "row height must be finite and positive, got {}",
                    row.height
                )));
            }
            for cell in &row.cells {
                cell.margins.validate()?;
                if cell.merge_height == 0 || cell.merge_width == 0 {
                    return Err(TableGridError::new(
                        "table.merge_span",
                        format!(
                            "merge span must be at least 1 x 1, got {} x {}",
                            cell.merge_height, cell.merge_width
                        ),
                    ));
                }
            }
        }
        let row_count = self.rows.len();
        let column_count = self.columns.len();
        let mut owners = vec![None; row_count * column_count];
        for (row_index, row) in self.rows.iter().enumerate() {
            for (column_index, cell) in row.cells.iter().enumerate() {
                if cell.merge_height <= 1 && cell.merge_width <= 1 {
                    continue;
                }
                let height = cell.merge_height as usize;
                let width = cell.merge_width as usize;
                if row_index + height > row_count || column_index + width > column_count {
                    return Err(TableGridError::new(
                        "table.merge_out_of_grid",
                        format!(
                            "merge anchor ({row_index}, {column_index}) spans {height} x {width}, outside the {row_count} x {column_count} grid"
                        ),
                    ));
                }
                for covered_row in row_index..row_index + height {
                    for covered_column in column_index..column_index + width {
                        let index = covered_row * column_count + covered_column;
                        if owners[index].is_some() {
                            return Err(TableGridError::new(
                                "table.merge_overlap",
                                format!(
                                    "merge anchor ({row_index}, {column_index}) overlaps another merge at ({covered_row}, {covered_column})"
                                ),
                            ));
                        }
                        owners[index] = Some((row_index, column_index));
                    }
                }
            }
        }
        Ok(())
    }
}

fn grid_invalid_size(detail: String) -> TableGridError {
    TableGridError::new("table.grid_invalid_size", detail)
}

/// A named refusal from the pure table grid/operators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableGridError {
    code: &'static str,
    detail: String,
}

impl TableGridError {
    /// Build a refusal with a stable code and a human-readable detail.
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        TableGridError {
            code,
            detail: detail.into(),
        }
    }

    /// The stable refusal code.
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// The detail text.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl fmt::Display for TableGridError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for TableGridError {}
