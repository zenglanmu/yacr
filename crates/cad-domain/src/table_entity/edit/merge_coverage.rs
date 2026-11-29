#![allow(unused_imports, unused_macros)]
use super::*;

/// The set of grid addresses covered by a merge anchor (all but the anchor).
///
/// Shared by the display derivation, the merge writers and the CSV serializer so
/// there is exactly one coverage rule. A malformed span is clamped to the
/// remaining grid: an untrusted source value near `i32::MAX` must never drive a
/// loop.
pub(crate) fn merge_coverage(
    rows: &[crate::TableRowGeometry],
    column_count: usize,
) -> HashSet<(usize, usize)> {
    let mut covered = HashSet::new();
    for (row_index, row) in rows.iter().enumerate() {
        for (column_index, cell) in row.cells.iter().enumerate() {
            let span_w = span(cell.merge_width, column_count, column_index);
            let span_h = span(cell.merge_height, rows.len(), row_index);
            for dr in 0..span_h {
                for dc in 0..span_w {
                    if dr != 0 || dc != 0 {
                        covered.insert((row_index + dr, column_index + dc));
                    }
                }
            }
        }
    }
    covered
}
/// Clamp a stored merge span to the grid cells remaining from `anchor`.
pub(crate) fn span(value: u32, extent: usize, anchor: usize) -> usize {
    (value.max(1) as usize).min(extent.saturating_sub(anchor).max(1))
}
/// The `table.cell_out_of_range` refusal for a 0-based address.
pub(crate) fn out_of_range(row: usize, column: usize, table: &TableGeometry) -> CadError {
    CadError::InvalidInput(format!(
        "table.cell_out_of_range: cell ({row}, {column}) is outside the table's {} rows x {} \
         columns (0-based)",
        table.rows().len(),
        table.columns().len()
    ))
}
