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
