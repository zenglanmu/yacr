//! Row/column insertion and deletion through the pure `table_entity` operators.
//!
//! The stored table is a [`TableGeometry`] (cells carry the full domain style,
//! text, merge spans and margins); the pure operators work on
//! [`crate::table_entity::TableGrid`]. This module is the one adapter:
//!
//! 1. project the stored table into a `TableGrid` reading in the style's own
//!    `direction` (text, merge spans, margins, row heights and column widths);
//! 2. apply exactly one pure operator anchored on the **current cell**
//!    (0-based row/column index) so the merge/margin remap rules live in one
//!    place (`table_entity::ops`);
//! 3. rebuild the stored table from the old cells plus the operator result.
//!
//! Every existing cell keeps its whole domain definition (text height, style
//! identity, font, alignment, rotation, borders, text/fill colours). A
//! re-anchored merged cell moves its anchor content to the next surviving
//! row/column exactly as the pure operator does; inserted rows/columns get
//! empty cells with inherited margins; the sparse margin table follows the
//! result grid; the table's frame, style snapshot, name and description are
//! kept. No `FORMAT_MINOR` change is involved: the resulting cells/rows are
//! the same stored shape the table already writes.
//!
//! The pure operators own every structural refusal (`table.op_last_row`,
//! `table.op_last_column`, `table.op_out_of_range`, `table.op_empty`, and the
//! grid structural codes); this module maps them to the ordinary
//! `CadError::InvalidInput` refusal with the same code as the message prefix.

use super::*;
use crate::table_entity::ops::{MergeRemapKind, TableGridChange, TableGridOperation};
use crate::table_entity::{
    TableCell as GridCell, TableCellMargins as GridMargins, TableColumn, TableGrid, TableRow,
};
use cad_domain::{
    TableCellGeometry, TableCellMargins as DomainMargins, TableColumnGeometry, TableGeometry,
    TableParts, TableRowGeometry,
};

/// Apply one row/column operation to `table` anchored at the 0-based current
/// cell `(anchor_row, anchor_col)`.
///
/// The returned geometry is a complete new table (never a partial write); a
/// refusal leaves the caller's table untouched.
pub(crate) fn apply_grid_operation(
    table: &TableGeometry,
    operation: TableGridOperation,
    anchor_row: usize,
    anchor_col: usize,
) -> CadResult<(TableGeometry, TableGridChange)> {
    let grid = grid_from_table(table)?;
    let (updated_grid, change) = apply_operation(&grid, operation, anchor_row, anchor_col)?;
    let updated = table_from_grid(table, &updated_grid, &change)?;
    Ok((updated, change))
}

fn apply_operation(
    grid: &TableGrid,
    operation: TableGridOperation,
    row: usize,
    column: usize,
) -> CadResult<(TableGrid, TableGridChange)> {
    let result = match operation {
        TableGridOperation::InsertRowAbove => grid.insert_row_above(row),
        TableGridOperation::InsertRowBelow => grid.insert_row_below(row),
        TableGridOperation::DeleteRow => grid.delete_row(row),
        TableGridOperation::InsertColumnLeft => grid.insert_column_left(column),
        TableGridOperation::InsertColumnRight => grid.insert_column_right(column),
        TableGridOperation::DeleteColumn => grid.delete_column(column),
    };
    result.map_err(|error| CadError::InvalidInput(error.to_string()))
}

fn grid_from_table(table: &TableGeometry) -> CadResult<TableGrid> {
    let columns: Vec<TableColumn> = table
        .columns()
        .iter()
        .map(|column| TableColumn::new(column.width, column.name.clone()))
        .collect();
    let mut rows = Vec::with_capacity(table.rows().len());
    for (row_index, row) in table.rows().iter().enumerate() {
        let mut cells = Vec::with_capacity(row.cells.len());
        for (column_index, cell) in row.cells.iter().enumerate() {
            let margins = table
                .cell_margins(row_index, column_index)
                .unwrap_or(DomainMargins::INHERIT);
            cells.push(GridCell {
                text: cell.text.clone(),
                merge_height: cell.merge_height,
                merge_width: cell.merge_width,
                margins: grid_margins(margins),
                // The cell format and state travel with the cell through the
                // pure operators; inserted cells get the empty defaults.
                format: cell.format.clone(),
                state: cell.state,
            });
        }
        rows.push(TableRow::new(row.height, cells));
    }
    TableGrid::new(table.style().direction, columns, rows)
        .map_err(|error| CadError::InvalidInput(error.to_string()))
}

fn table_from_grid(
    old: &TableGeometry,
    grid: &TableGrid,
    change: &TableGridChange,
) -> CadResult<TableGeometry> {
    let old_rows = old.rows().len();
    let old_columns = old.columns().len();
    let new_rows = grid.row_count();
    let new_columns = grid.column_count();

    let row_map = row_map(old_rows, change);
    let column_map = column_map(old_columns, change);
    let mut cells: Vec<Vec<Option<TableCellGeometry>>> = vec![vec![None; new_columns]; new_rows];
    for (old_row, row) in old.rows().iter().enumerate() {
        let Some(new_row) = row_map[old_row] else {
            continue;
        };
        for (old_column, cell) in row.cells.iter().enumerate() {
            let Some(new_column) = column_map[old_column] else {
                continue;
            };
            cells[new_row][new_column] = Some(cell.clone());
        }
    }

    // A deleted merge anchor moves its whole anchor content to the surviving
    // row/column the pure operator chose; the copied span comes from the change.
    for remap in &change.merge_remaps {
        if remap.kind != MergeRemapKind::Reanchored {
            continue;
        }
        let (Some((target_row, target_column)), Some((height, width))) =
            (remap.after_anchor, remap.after_span)
        else {
            continue;
        };
        let Some(source) = old.cell(remap.before_anchor.0, remap.before_anchor.1) else {
            continue;
        };
        if let Some(slot) = cells
            .get_mut(target_row)
            .and_then(|row| row.get_mut(target_column))
        {
            let mut moved = source.clone();
            moved.merge_height = height;
            moved.merge_width = width;
            *slot = Some(moved);
        }
    }

    // Inserted rows/columns are empty cells; every None slot is an inserted
    // cell (existing cells were placed by the maps above).
    for row in &mut cells {
        for cell in row.iter_mut() {
            if cell.is_none() {
                *cell = Some(empty_cell());
            }
        }
    }
    // The result grid is the authority for merge spans (expanded, shrunk,
    // shifted, re-anchored or removed).
    for row in &mut cells {
        for cell in row.iter_mut().flatten() {
            cell.merge_height = 1;
            cell.merge_width = 1;
        }
    }
    for anchor in grid.merge_anchors() {
        if let Some(cell) = cells
            .get_mut(anchor.row)
            .and_then(|row| row.get_mut(anchor.column))
            .and_then(|cell| cell.as_mut())
        {
            cell.merge_height = anchor.height;
            cell.merge_width = anchor.width;
        }
    }

    let columns: Vec<TableColumnGeometry> = grid
        .columns()
        .iter()
        .map(|column| TableColumnGeometry {
            width: column.width,
            name: column.name.clone(),
        })
        .collect();
    let rows: Vec<TableRowGeometry> = grid
        .rows()
        .iter()
        .zip(cells)
        .map(|(grid_row, row_cells)| TableRowGeometry {
            height: grid_row.height,
            cells: row_cells
                .into_iter()
                .zip(grid_row.cells.iter())
                .map(|(cell, grid_cell)| {
                    let mut cell = cell.expect("every result cell was filled above");
                    // The pure operator result is the authority for the moved
                    // format/state (a re-anchored merge moved its whole cell;
                    // an inserted row/column cell keeps the empty defaults).
                    cell.format = grid_cell.format.clone();
                    cell.state = grid_cell.state;
                    cell
                })
                .collect(),
        })
        .collect();
    let parts = TableParts {
        frame: old.frame(),
        columns,
        rows,
        style_name: old.style_name().to_string(),
        name: old.name().to_string(),
        description: old.description().to_string(),
    };
    let geometry = TableGeometry::from_import_with_style(parts, old.style().clone());
    let margin_entries: Vec<((usize, usize), DomainMargins)> = grid
        .rows()
        .iter()
        .enumerate()
        .flat_map(|(row_index, row)| {
            row.cells
                .iter()
                .enumerate()
                .filter_map(move |(column_index, cell)| {
                    cell.margins
                        .has_override()
                        .then(|| ((row_index, column_index), domain_margins(cell.margins)))
                })
        })
        .collect();
    if margin_entries.is_empty() {
        Ok(geometry)
    } else {
        geometry.with_cell_margins_bulk(margin_entries)
    }
}

fn row_map(old_rows: usize, change: &TableGridChange) -> Vec<Option<usize>> {
    match change.operation {
        TableGridOperation::InsertRowAbove | TableGridOperation::InsertRowBelow => {
            let at = change
                .inserted_index
                .expect("a pure row insert reports its inserted index");
            (0..old_rows)
                .map(|old| Some(if old >= at { old + 1 } else { old }))
                .collect()
        }
        TableGridOperation::DeleteRow => {
            let deleted = change
                .removed_index
                .expect("a pure row delete reports its removed index");
            (0..old_rows)
                .map(|old| {
                    if old == deleted {
                        None
                    } else if old > deleted {
                        Some(old - 1)
                    } else {
                        Some(old)
                    }
                })
                .collect()
        }
        _ => (0..old_rows).map(Some).collect(),
    }
}

fn column_map(old_columns: usize, change: &TableGridChange) -> Vec<Option<usize>> {
    match change.operation {
        TableGridOperation::InsertColumnLeft | TableGridOperation::InsertColumnRight => {
            let at = change
                .inserted_index
                .expect("a pure column insert reports its inserted index");
            (0..old_columns)
                .map(|old| Some(if old >= at { old + 1 } else { old }))
                .collect()
        }
        TableGridOperation::DeleteColumn => {
            let deleted = change
                .removed_index
                .expect("a pure column delete reports its removed index");
            (0..old_columns)
                .map(|old| {
                    if old == deleted {
                        None
                    } else if old > deleted {
                        Some(old - 1)
                    } else {
                        Some(old)
                    }
                })
                .collect()
        }
        _ => (0..old_columns).map(Some).collect(),
    }
}

fn grid_margins(margins: DomainMargins) -> GridMargins {
    GridMargins {
        left: margins.left,
        top: margins.top,
        right: margins.right,
        bottom: margins.bottom,
    }
}

fn domain_margins(margins: GridMargins) -> DomainMargins {
    DomainMargins {
        left: margins.left,
        top: margins.top,
        right: margins.right,
        bottom: margins.bottom,
    }
}
