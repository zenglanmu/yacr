#![allow(unused_imports, unused_macros)]
use super::*;

/// Structural validation shared by [`TableGeometry::new`].
pub(crate) fn validate_parts(parts: &TableParts) -> CadResult<()> {
    let frame = parts.frame;
    if !is_finite_point(frame.origin)
        || !is_finite_point(frame.horizontal)
        || !is_finite_point(frame.normal)
    {
        return Err(CadError::InvalidInput(
            "table.structure: the plane frame contains a non-finite value".into(),
        ));
    }
    if length(frame.horizontal) < 1e-9 || length(frame.normal) < 1e-9 {
        return Err(CadError::InvalidInput(
            "table.structure: the plane frame is degenerate".into(),
        ));
    }
    if parts.columns.is_empty() {
        return Err(CadError::InvalidInput(
            "table.structure: a table needs at least one column".into(),
        ));
    }
    if parts.rows.is_empty() {
        return Err(CadError::InvalidInput(
            "table.structure: a table needs at least one row".into(),
        ));
    }
    let mut total_width = 0.0;
    for column in &parts.columns {
        if !column.width.is_finite() || column.width < 0.0 {
            return Err(CadError::InvalidInput(
                "table.structure: column widths must be finite and non-negative".into(),
            ));
        }
        total_width += column.width;
    }
    let mut total_height = 0.0;
    for row in &parts.rows {
        if !row.height.is_finite() || row.height < 0.0 {
            return Err(CadError::InvalidInput(
                "table.structure: row heights must be finite and non-negative".into(),
            ));
        }
        total_height += row.height;
    }
    if total_width <= 0.0 || total_height <= 0.0 {
        return Err(CadError::InvalidInput(
            "table.structure: the table must have a positive extent".into(),
        ));
    }
    for (row_index, row) in parts.rows.iter().enumerate() {
        for (column_index, cell) in row.cells.iter().enumerate() {
            if column_index >= parts.columns.len() {
                return Err(CadError::InvalidInput(format!(
                    "table.structure: row {row_index} has a cell in column {column_index}, \
                     beyond the table's {} columns",
                    parts.columns.len()
                )));
            }
            let span_w = cell.merge_width.max(1) as usize;
            let span_h = cell.merge_height.max(1) as usize;
            if column_index + span_w > parts.columns.len() || row_index + span_h > parts.rows.len()
            {
                return Err(CadError::InvalidInput(format!(
                    "table.structure: the merge at ({row_index}, {column_index}) spans \
                     {span_w}x{span_h}, outside the {}x{} grid",
                    parts.rows.len(),
                    parts.columns.len()
                )));
            }
            if !cell.text_height.is_finite() || cell.text_height <= 0.0 {
                return Err(CadError::InvalidInput(
                    "table.structure: cell text heights must be finite and positive".into(),
                ));
            }
            if !cell.rotation.is_finite() {
                return Err(CadError::InvalidInput(
                    "table.structure: cell text rotations must be finite".into(),
                ));
            }
            for border in [
                &cell.borders.top,
                &cell.borders.right,
                &cell.borders.bottom,
                &cell.borders.left,
            ] {
                validate_border(border)?;
            }
        }
    }
    // Merge ranges must not overlap. Rows are visited top to bottom and cells
    // left to right, so a cell already inside an earlier anchor is a covered
    // cell (skipped); an anchor that reaches into an already-covered cell is an
    // overlap and is rejected rather than given a silent precedence.
    let mut covered = vec![vec![false; parts.columns.len()]; parts.rows.len()];
    for (row_index, row) in parts.rows.iter().enumerate() {
        for (column_index, cell) in row.cells.iter().enumerate() {
            if covered[row_index][column_index] {
                continue;
            }
            let span_w = cell.merge_width.max(1) as usize;
            let span_h = cell.merge_height.max(1) as usize;
            for dr in 0..span_h {
                for dc in 0..span_w {
                    let (r, c) = (row_index + dr, column_index + dc);
                    if covered[r][c] {
                        return Err(CadError::InvalidInput(format!(
                            "table.structure: the merge at ({row_index}, {column_index}) \
                             overlaps the merge covering ({r}, {c})"
                        )));
                    }
                    covered[r][c] = true;
                }
            }
        }
    }
    Ok(())
}
