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

include!("table_grid.rs");
include!("insert_row.rs");
