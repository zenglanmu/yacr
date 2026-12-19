//! Pure row/column operators on [`TableGrid`].
//!
//! Every operator clones the grid, applies its edit and returns the new grid
//! plus a [`TableGridChange`] summary. Nothing writes a database, session or
//! display state.
//!
//! # The six operations
//!
//! The table-cell contextual tab offers six actions, mirrored one-to-one:
//! `insert_row_above`, `insert_row_below`, `delete_row`,
//! `insert_column_left`, `insert_column_right`, `delete_column`.
//!
//! `Above` / `Below` and `Left` / `Right` are **visual** placements. The grid
//! rows are stored in reading order, so [`TableDirection`] decides the reading
//! index an inserted row takes:
//!
//! | direction | `insert_row_above(anchor)` | `insert_row_below(anchor)` |
//! |-----------|----------------------------|----------------------------|
//! | `Down`    | index `anchor`             | index `anchor + 1`         |
//! | `Up`      | index `anchor + 1`         | index `anchor`             |
//!
//! `insert_column_left(anchor)` inserts at `anchor`; `insert_column_right`
//! inserts at `anchor + 1` (the table direction is vertical and does not
//! change column order).
//!
//! # Merge-span rule table
//!
//! An inserted row/column takes the size of the row/column it was inserted
//! from and is filled with empty cells (default format, inherited margins).
//! Existing margins, formats and texts move with their rows/columns.
//!
//! Let `at` be the inserted row/column index (or `d` the deleted index), and
//! let a merge anchor cover `[a, a + span)` on that axis:
//!
//! | operation | anchor position relative to edit | result |
//! |-----------|----------------------------------|--------|
//! | insert    | `at <= a`                        | anchor shifts to `a + 1`; span unchanged |
//! | insert    | `a < at < a + span`              | anchor stays at `a`; span grows by 1 (the new row/column is absorbed by the merged cell) |
//! | insert    | `at >= a + span`                 | unchanged |
//! | delete    | `d < a`                          | anchor shifts to `a - 1`; span unchanged |
//! | delete    | `d >= a + span`                  | unchanged |
//! | delete    | `d` inside the span, span == 1   | the merge is removed with its only row/column |
//! | delete    | `d == a`, span > 1               | span shrinks by 1; the anchor content (text, margins, format) moves to the next surviving row/column, which becomes the anchor |
//! | delete    | `a < d < a + span`, span > 1     | anchor stays; span shrinks by 1 |
//!
//! A merge whose remaining span becomes 1 on both axes is no longer a merge
//! (the cell keeps its content). Deleting the last row or column is refused so
//! a non-empty grid never collapses to an empty one; the empty `0 x 0` grid
//! and a `1 x 1` grid are preserved as-is by a refusal (the receiver is
//! untouched).
//!
//! # Named refusals
//!
//! * `table.op_out_of_range` — anchor/index outside the grid (or an insertion
//!   index past the end);
//! * `table.op_empty` — a row/column operator on the `0 x 0` grid;
//! * `table.op_last_row` / `table.op_last_column` — deleting the last
//!   row/column;
//! * the structural codes from [`TableGrid::validate`] (`table.merge_out_of_grid`
//!   for a span that extends outside the grid, `table.merge_overlap` for
//!   overlapping anchors, `table.grid_ragged`, `table.grid_invalid_size`,
//!   `table.merge_span`) are re-checked and refused before any edit.
//!
//! Every refused operator leaves the caller's grid unchanged (nothing is
//! mutated in place).

use super::grid::{
    MergeAnchor, TableCell, TableColumn, TableDirection, TableGrid, TableGridError, TableRow,
};

/// The six row/column actions of the table-cell contextual tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableGridOperation {
    InsertRowAbove,
    InsertRowBelow,
    DeleteRow,
    InsertColumnLeft,
    InsertColumnRight,
    DeleteColumn,
}

impl TableGridOperation {
    /// Stable token for reports/tests.
    pub fn label(self) -> &'static str {
        match self {
            TableGridOperation::InsertRowAbove => "insert_row_above",
            TableGridOperation::InsertRowBelow => "insert_row_below",
            TableGridOperation::DeleteRow => "delete_row",
            TableGridOperation::InsertColumnLeft => "insert_column_left",
            TableGridOperation::InsertColumnRight => "insert_column_right",
            TableGridOperation::DeleteColumn => "delete_column",
        }
    }
}

/// How one existing merge changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MergeRemapKind {
    /// The anchor's index moved; its span is unchanged.
    Shifted,
    /// A row/column was inserted inside the span; the span grew by 1.
    Expanded,
    /// A row/column inside the span was deleted; the span shrank by 1.
    Shrunk,
    /// The anchor row/column was deleted; the content moved to the next
    /// surviving row/column and the span shrank by 1.
    Reanchored,
    /// The merge's only row/column was deleted; the merge is gone.
    Removed,
}

/// One merge remap recorded in a [`TableGridChange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MergeRemap {
    /// Anchor address before the edit.
    pub before_anchor: (usize, usize),
    /// Anchor address after the edit (`None` when removed).
    pub after_anchor: Option<(usize, usize)>,
    /// Span `(height, width)` before the edit.
    pub before_span: (u32, u32),
    /// Span `(height, width)` after the edit (`None` when removed).
    pub after_span: Option<(u32, u32)>,
    pub kind: MergeRemapKind,
}

/// The change summary returned next to the new grid.
#[derive(Debug, Clone, PartialEq)]
pub struct TableGridChange {
    pub operation: TableGridOperation,
    pub direction: TableDirection,
    pub rows_before: usize,
    pub rows_after: usize,
    pub columns_before: usize,
    pub columns_after: usize,
    /// New row/column index for an insert, in reading order.
    pub inserted_index: Option<usize>,
    /// New row height or column width for an insert.
    pub inserted_extent: Option<f64>,
    /// Removed row/column index for a delete, in reading order.
    pub removed_index: Option<usize>,
    /// Removed row height or column width for a delete.
    pub removed_extent: Option<f64>,
    /// Every merge that shifted, grew, shrank, re-anchored or was removed,
    /// in the old grid's row-major anchor order.
    pub merge_remaps: Vec<MergeRemap>,
    /// Number of cells with at least one margin override before the edit.
    pub margin_cells_before: usize,
    /// Number of cells with at least one margin override after the edit.
    pub margin_cells_after: usize,
    /// Margin-bearing cells whose row/column index moved because of the edit
    /// (re-anchored cells landing on the same index are not counted here;
    /// cells of a deleted row/column are reported through `margin_cells_removed`).
    pub margin_cells_shifted: usize,
    /// Margin-bearing cells removed with the deleted row/column.
    pub margin_cells_removed: usize,
}

impl TableGrid {
    /// Insert a row visually above `anchor_row`.
    pub fn insert_row_above(
        &self,
        anchor_row: usize,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.insert_row_relative(anchor_row, true, TableGridOperation::InsertRowAbove)
    }

    /// Insert a row visually below `anchor_row`.
    pub fn insert_row_below(
        &self,
        anchor_row: usize,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.insert_row_relative(anchor_row, false, TableGridOperation::InsertRowBelow)
    }

    fn insert_row_relative(
        &self,
        anchor_row: usize,
        above: bool,
        operation: TableGridOperation,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.validate()?;
        if self.is_empty() {
            return Err(empty_grid("insert a row", self.direction));
        }
        if anchor_row >= self.row_count() {
            return Err(out_of_range("row anchor", anchor_row, self.row_count()));
        }
        let at = match (self.direction, above) {
            (TableDirection::Down, true) => anchor_row,
            (TableDirection::Down, false) => anchor_row + 1,
            (TableDirection::Up, true) => anchor_row + 1,
            (TableDirection::Up, false) => anchor_row,
        };
        let height = self.rows()[anchor_row].height;
        self.insert_row_at(at, height, operation)
    }

    fn insert_row_at(
        &self,
        at: usize,
        height: f64,
        operation: TableGridOperation,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        if at > self.row_count() {
            return Err(out_of_range(
                "row insertion index",
                at,
                self.row_count() + 1,
            ));
        }
        let mut remaps = Vec::new();
        let mut updates = Vec::new();
        for anchor in self.merge_anchors() {
            let (new_row, new_height, kind) = if at <= anchor.row {
                (anchor.row + 1, anchor.height, MergeRemapKind::Shifted)
            } else if at < anchor.row + anchor.height as usize {
                (anchor.row, anchor.height + 1, MergeRemapKind::Expanded)
            } else {
                continue;
            };
            remaps.push(remap(
                anchor,
                Some((new_row, anchor.column)),
                Some((new_height, anchor.width)),
                kind,
            ));
            updates.push((new_row, anchor.column, new_height, anchor.width));
        }
        let mut rows = self.rows().to_vec();
        rows.insert(at, TableRow::filled(height, self.column_count()));
        apply_span_updates(&mut rows, &updates);
        let grid = TableGrid::new(self.direction, self.columns().to_vec(), rows)?;
        let margin_before = self.margin_cell_count();
        let margin_after = grid.margin_cell_count();
        let shifted = self.margin_cells_in_rows_from(at);
        let change = TableGridChange {
            operation,
            direction: self.direction,
            rows_before: self.row_count(),
            rows_after: grid.row_count(),
            columns_before: self.column_count(),
            columns_after: grid.column_count(),
            inserted_index: Some(at),
            inserted_extent: Some(height),
            removed_index: None,
            removed_extent: None,
            merge_remaps: remaps,
            margin_cells_before: margin_before,
            margin_cells_after: margin_after,
            margin_cells_shifted: shifted,
            margin_cells_removed: 0,
        };
        Ok((grid, change))
    }

    /// Delete a row by reading-order index.
    pub fn delete_row(&self, row: usize) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.validate()?;
        if self.is_empty() {
            return Err(empty_grid("delete a row", self.direction));
        }
        if row >= self.row_count() {
            return Err(out_of_range("row", row, self.row_count()));
        }
        if self.row_count() == 1 {
            return Err(TableGridError::new(
                "table.op_last_row",
                "deleting the last row is refused; a table keeps at least one row",
            ));
        }
        let mut remaps = Vec::new();
        let mut reanchors: Vec<(usize, usize, TableCell)> = Vec::new();
        let mut shrinks: Vec<(usize, usize, u32, u32)> = Vec::new();
        for anchor in self.merge_anchors() {
            let start = anchor.row;
            let end = start + anchor.height as usize;
            if row >= end {
                continue;
            }
            if row < start {
                let new_row = start - 1;
                remaps.push(remap(
                    anchor,
                    Some((new_row, anchor.column)),
                    Some((anchor.height, anchor.width)),
                    MergeRemapKind::Shifted,
                ));
                continue;
            }
            if anchor.height == 1 {
                remaps.push(remap(anchor, None, None, MergeRemapKind::Removed));
                continue;
            }
            let new_height = anchor.height - 1;
            if row == start {
                let new_row = start;
                let mut moved = self.rows()[start].cells[anchor.column].clone();
                moved.merge_height = new_height;
                moved.merge_width = anchor.width;
                reanchors.push((new_row, anchor.column, moved));
                remaps.push(remap(
                    anchor,
                    Some((new_row, anchor.column)),
                    Some((new_height, anchor.width)),
                    MergeRemapKind::Reanchored,
                ));
            } else {
                shrinks.push((start, anchor.column, new_height, anchor.width));
                remaps.push(remap(
                    anchor,
                    Some((start, anchor.column)),
                    Some((new_height, anchor.width)),
                    MergeRemapKind::Shrunk,
                ));
            }
        }
        let mut rows: Vec<TableRow> = self
            .rows()
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != row)
            .map(|(_, row_data)| row_data.clone())
            .collect();
        for (target_row, column, cell) in reanchors {
            if let Some(row_data) = rows.get_mut(target_row) {
                if let Some(slot) = row_data.cells.get_mut(column) {
                    *slot = cell;
                }
            }
        }
        apply_span_updates(&mut rows, &shrinks);
        let grid = TableGrid::new(self.direction, self.columns().to_vec(), rows)?;
        let margin_before = self.margin_cell_count();
        let margin_after = grid.margin_cell_count();
        let shifted = self.margin_cells_in_rows_from(row + 1);
        let change = TableGridChange {
            operation: TableGridOperation::DeleteRow,
            direction: self.direction,
            rows_before: self.row_count(),
            rows_after: grid.row_count(),
            columns_before: self.column_count(),
            columns_after: grid.column_count(),
            inserted_index: None,
            inserted_extent: None,
            removed_index: Some(row),
            removed_extent: Some(self.rows()[row].height),
            merge_remaps: remaps,
            margin_cells_before: margin_before,
            margin_cells_after: margin_after,
            margin_cells_shifted: shifted,
            margin_cells_removed: margin_before.saturating_sub(margin_after),
        };
        Ok((grid, change))
    }

    /// Insert a column visually to the left of `anchor_column`.
    pub fn insert_column_left(
        &self,
        anchor_column: usize,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.insert_column_relative(anchor_column, TableGridOperation::InsertColumnLeft)
    }

    /// Insert a column visually to the right of `anchor_column`.
    pub fn insert_column_right(
        &self,
        anchor_column: usize,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.insert_column_relative(anchor_column, TableGridOperation::InsertColumnRight)
    }

    fn insert_column_relative(
        &self,
        anchor_column: usize,
        operation: TableGridOperation,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.validate()?;
        if self.is_empty() {
            return Err(empty_grid("insert a column", self.direction));
        }
        if anchor_column >= self.column_count() {
            return Err(out_of_range(
                "column anchor",
                anchor_column,
                self.column_count(),
            ));
        }
        let at = match operation {
            TableGridOperation::InsertColumnLeft => anchor_column,
            TableGridOperation::InsertColumnRight => anchor_column + 1,
            _ => anchor_column,
        };
        let width = self.columns()[anchor_column].width;
        self.insert_column_at(at, width, operation)
    }

    fn insert_column_at(
        &self,
        at: usize,
        width: f64,
        operation: TableGridOperation,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        if at > self.column_count() {
            return Err(out_of_range(
                "column insertion index",
                at,
                self.column_count() + 1,
            ));
        }
        let mut remaps = Vec::new();
        let mut updates = Vec::new();
        for anchor in self.merge_anchors() {
            let (new_column, new_width, kind) = if at <= anchor.column {
                (anchor.column + 1, anchor.width, MergeRemapKind::Shifted)
            } else if at < anchor.column + anchor.width as usize {
                (anchor.column, anchor.width + 1, MergeRemapKind::Expanded)
            } else {
                continue;
            };
            remaps.push(remap(
                anchor,
                Some((anchor.row, new_column)),
                Some((anchor.height, new_width)),
                kind,
            ));
            updates.push((anchor.row, new_column, anchor.height, new_width));
        }
        let mut columns = self.columns().to_vec();
        columns.insert(at, TableColumn::new(width, ""));
        let mut rows = self.rows().to_vec();
        for row_data in &mut rows {
            row_data.cells.insert(at, TableCell::empty());
        }
        apply_span_updates(&mut rows, &updates);
        let grid = TableGrid::new(self.direction, columns, rows)?;
        let margin_before = self.margin_cell_count();
        let margin_after = grid.margin_cell_count();
        let shifted = self.margin_cells_in_columns_from(at);
        let change = TableGridChange {
            operation,
            direction: self.direction,
            rows_before: self.row_count(),
            rows_after: grid.row_count(),
            columns_before: self.column_count(),
            columns_after: grid.column_count(),
            inserted_index: Some(at),
            inserted_extent: Some(width),
            removed_index: None,
            removed_extent: None,
            merge_remaps: remaps,
            margin_cells_before: margin_before,
            margin_cells_after: margin_after,
            margin_cells_shifted: shifted,
            margin_cells_removed: 0,
        };
        Ok((grid, change))
    }

    /// Delete a column by index.
    pub fn delete_column(
        &self,
        column: usize,
    ) -> Result<(TableGrid, TableGridChange), TableGridError> {
        self.validate()?;
        if self.is_empty() {
            return Err(empty_grid("delete a column", self.direction));
        }
        if column >= self.column_count() {
            return Err(out_of_range("column", column, self.column_count()));
        }
        if self.column_count() == 1 {
            return Err(TableGridError::new(
                "table.op_last_column",
                "deleting the last column is refused; a table keeps at least one column",
            ));
        }
        let mut remaps = Vec::new();
        let mut reanchors: Vec<(usize, usize, TableCell)> = Vec::new();
        let mut shrinks: Vec<(usize, usize, u32, u32)> = Vec::new();
        for anchor in self.merge_anchors() {
            let start = anchor.column;
            let end = start + anchor.width as usize;
            if column >= end {
                continue;
            }
            if column < start {
                let new_column = start - 1;
                remaps.push(remap(
                    anchor,
                    Some((anchor.row, new_column)),
                    Some((anchor.height, anchor.width)),
                    MergeRemapKind::Shifted,
                ));
                continue;
            }
            if anchor.width == 1 {
                remaps.push(remap(anchor, None, None, MergeRemapKind::Removed));
                continue;
            }
            let new_width = anchor.width - 1;
            if column == start {
                let new_column = start;
                let mut moved = self.rows()[anchor.row].cells[start].clone();
                moved.merge_height = anchor.height;
                moved.merge_width = new_width;
                reanchors.push((anchor.row, new_column, moved));
                remaps.push(remap(
                    anchor,
                    Some((anchor.row, new_column)),
                    Some((anchor.height, new_width)),
                    MergeRemapKind::Reanchored,
                ));
            } else {
                shrinks.push((anchor.row, start, anchor.height, new_width));
                remaps.push(remap(
                    anchor,
                    Some((anchor.row, start)),
                    Some((anchor.height, new_width)),
                    MergeRemapKind::Shrunk,
                ));
            }
        }
        let mut columns = self.columns().to_vec();
        columns.remove(column);
        let old_rows = self.rows();
        let mut rows = old_rows.to_vec();
        for row_data in &mut rows {
            row_data.cells.remove(column);
        }
        // Re-anchored cells are copied from the old grid before the old
        // columns were removed; the row vector is unchanged for a column edit.
        for (target_row, target_column, cell) in reanchors {
            if let Some(row_data) = rows.get_mut(target_row) {
                if let Some(slot) = row_data.cells.get_mut(target_column) {
                    *slot = cell;
                }
            }
        }
        apply_span_updates(&mut rows, &shrinks);
        let grid = TableGrid::new(self.direction, columns, rows)?;
        let margin_before = self.margin_cell_count();
        let margin_after = grid.margin_cell_count();
        let shifted = self.margin_cells_in_columns_from(column + 1);
        let change = TableGridChange {
            operation: TableGridOperation::DeleteColumn,
            direction: self.direction,
            rows_before: self.row_count(),
            rows_after: grid.row_count(),
            columns_before: self.column_count(),
            columns_after: grid.column_count(),
            inserted_index: None,
            inserted_extent: None,
            removed_index: Some(column),
            removed_extent: Some(self.columns()[column].width),
            merge_remaps: remaps,
            margin_cells_before: margin_before,
            margin_cells_after: margin_after,
            margin_cells_shifted: shifted,
            margin_cells_removed: margin_before.saturating_sub(margin_after),
        };
        Ok((grid, change))
    }

    fn margin_cells_in_rows_from(&self, from_row: usize) -> usize {
        self.rows()
            .iter()
            .enumerate()
            .filter(|(index, _)| *index >= from_row)
            .flat_map(|(_, row)| row.cells.iter())
            .filter(|cell| cell.margins.has_override())
            .count()
    }

    fn margin_cells_in_columns_from(&self, from_column: usize) -> usize {
        self.rows()
            .iter()
            .flat_map(|row| row.cells.iter().enumerate())
            .filter(|(index, _)| *index >= from_column)
            .filter(|(_, cell)| cell.margins.has_override())
            .count()
    }
}

fn remap(
    anchor: MergeAnchor,
    after_anchor: Option<(usize, usize)>,
    after_span: Option<(u32, u32)>,
    kind: MergeRemapKind,
) -> MergeRemap {
    MergeRemap {
        before_anchor: (anchor.row, anchor.column),
        after_anchor,
        before_span: (anchor.height, anchor.width),
        after_span,
        kind,
    }
}

fn apply_span_updates(rows: &mut [TableRow], updates: &[(usize, usize, u32, u32)]) {
    for (row, column, height, width) in updates {
        if let Some(cell) = rows
            .get_mut(*row)
            .and_then(|row_data| row_data.cells.get_mut(*column))
        {
            cell.merge_height = *height;
            cell.merge_width = *width;
        }
    }
}

fn empty_grid(what: &str, _direction: TableDirection) -> TableGridError {
    TableGridError::new(
        "table.op_empty",
        format!("cannot {what} on an empty 0 x 0 table"),
    )
}

fn out_of_range(what: &str, index: usize, extent: usize) -> TableGridError {
    TableGridError::new(
        "table.op_out_of_range",
        format!("{what} {index} is outside the valid range 0..{extent}"),
    )
}
