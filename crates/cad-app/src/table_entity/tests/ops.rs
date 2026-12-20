use crate::table_entity::format::TableCellFormat;
use crate::table_entity::grid::{
    TableCell, TableCellMargins, TableColumn, TableDirection, TableGrid, TableGridError, TableRow,
};
use crate::table_entity::ops::{MergeRemapKind, TableGridOperation};
use cad_domain::TableCellState;

fn grid(direction: TableDirection, rows: usize, columns: usize) -> TableGrid {
    TableGrid::uniform(direction, rows, columns, 10.0, 1.0).unwrap()
}

fn texts(grid: &TableGrid) -> Vec<Vec<String>> {
    grid.rows()
        .iter()
        .map(|row| row.cells.iter().map(|cell| cell.text.clone()).collect())
        .collect()
}

fn write_text(grid: &TableGrid, row: usize, column: usize, text: &str) -> TableGrid {
    let mut rows = grid.rows().to_vec();
    rows[row].cells[column].text = text.to_string();
    TableGrid::new(grid.direction(), grid.columns().to_vec(), rows).unwrap()
}

fn write_merge(grid: &TableGrid, row: usize, column: usize, height: u32, width: u32) -> TableGrid {
    let mut rows = grid.rows().to_vec();
    rows[row].cells[column].merge_height = height;
    rows[row].cells[column].merge_width = width;
    TableGrid::new(grid.direction(), grid.columns().to_vec(), rows).unwrap()
}

fn refusal_code<T: std::fmt::Debug>(result: Result<T, TableGridError>) -> &'static str {
    result.expect_err("expected a refusal").code()
}

#[test]
fn all_six_operations_have_stable_labels() {
    let labels: Vec<&str> = [
        TableGridOperation::InsertRowAbove,
        TableGridOperation::InsertRowBelow,
        TableGridOperation::DeleteRow,
        TableGridOperation::InsertColumnLeft,
        TableGridOperation::InsertColumnRight,
        TableGridOperation::DeleteColumn,
    ]
    .into_iter()
    .map(TableGridOperation::label)
    .collect();
    assert_eq!(
        labels,
        vec![
            "insert_row_above",
            "insert_row_below",
            "delete_row",
            "insert_column_left",
            "insert_column_right",
            "delete_column"
        ]
    );
}

#[test]
fn insert_row_above_and_below_down_copy_anchor_height_and_shift_content() {
    let mut base = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::new(10.0, "A"), TableColumn::new(20.0, "B")],
        vec![
            TableRow::new(1.0, vec![TableCell::text("a0"), TableCell::text("b0")]),
            TableRow::new(2.0, vec![TableCell::text("a1"), TableCell::text("b1")]),
            TableRow::new(3.0, vec![TableCell::text("a2"), TableCell::text("b2")]),
        ],
    )
    .unwrap();
    let rows = base.rows().to_vec();
    let mut rows = rows;
    rows[1].cells[0].margins = TableCellMargins::uniform(0.5);
    rows[2].cells[1].margins = TableCellMargins::uniform(0.25);
    rows[1].cells[0].format = TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2");
    base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();

    let (below, change) = base.insert_row_below(1).unwrap();
    assert_eq!(change.operation, TableGridOperation::InsertRowBelow);
    assert_eq!(change.direction, TableDirection::Down);
    assert_eq!(change.inserted_index, Some(2));
    assert_eq!(change.inserted_extent, Some(2.0));
    assert_eq!(change.rows_before, 3);
    assert_eq!(change.rows_after, 4);
    assert_eq!(change.columns_before, 2);
    assert_eq!(change.columns_after, 2);
    assert_eq!(below.row_count(), 4);
    assert_eq!(below.rows()[2].height, 2.0);
    assert_eq!(texts(&below)[2], vec!["", ""]);
    assert_eq!(texts(&below)[3], vec!["a2".to_string(), "b2".to_string()]);
    assert!(!below.rows()[2].cells[0].margins.has_override());
    assert_eq!(below.rows()[2].cells[0].format, TableCellFormat::default());
    // Existing content, margins and formats moved down with their rows.
    assert_eq!(texts(&below)[1], vec!["a1".to_string(), "b1".to_string()]);
    assert_eq!(
        below.rows()[1].cells[0].margins,
        TableCellMargins::uniform(0.5)
    );
    assert_eq!(
        below.rows()[1].cells[0].format,
        TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2")
    );
    assert_eq!(
        below.rows()[3].cells[1].margins,
        TableCellMargins::uniform(0.25)
    );
    assert_eq!(change.margin_cells_before, 2);
    assert_eq!(change.margin_cells_after, 2);
    assert_eq!(change.margin_cells_shifted, 1);
    assert_eq!(change.margin_cells_removed, 0);
    assert!(change.merge_remaps.is_empty());

    let (above, change) = base.insert_row_above(1).unwrap();
    assert_eq!(change.operation, TableGridOperation::InsertRowAbove);
    assert_eq!(change.inserted_index, Some(1));
    assert_eq!(change.inserted_extent, Some(2.0));
    assert_eq!(above.rows()[1].height, 2.0);
    assert_eq!(texts(&above)[2], vec!["a1".to_string(), "b1".to_string()]);
    assert_eq!(texts(&above)[3], vec!["a2".to_string(), "b2".to_string()]);
    assert_eq!(
        above.rows()[2].cells[0].margins,
        TableCellMargins::uniform(0.5)
    );
    assert_eq!(change.margin_cells_shifted, 2);

    // Receiver untouched.
    assert_eq!(base.row_count(), 3);
}

#[test]
fn table_direction_changes_the_reading_index_of_relative_row_inserts() {
    let down = grid(TableDirection::Down, 3, 1);
    let down = write_text(&down, 0, 0, "r0");
    let down = write_text(&down, 1, 0, "r1");
    let down = write_text(&down, 2, 0, "r2");
    let (above, change) = down.insert_row_above(1).unwrap();
    assert_eq!(
        texts(&above),
        vec![vec!["r0"], vec![""], vec!["r1"], vec!["r2"]]
    );
    assert_eq!(change.inserted_index, Some(1));
    let (below, change) = down.insert_row_below(1).unwrap();
    assert_eq!(
        texts(&below),
        vec![vec!["r0"], vec!["r1"], vec![""], vec!["r2"]]
    );
    assert_eq!(change.inserted_index, Some(2));

    let up = grid(TableDirection::Up, 3, 1);
    let up = write_text(&up, 0, 0, "r0");
    let up = write_text(&up, 1, 0, "r1");
    let up = write_text(&up, 2, 0, "r2");
    // Up reads bottom-to-top: visual "above" is a higher reading index.
    let (above, change) = up.insert_row_above(1).unwrap();
    assert_eq!(
        texts(&above),
        vec![vec!["r0"], vec!["r1"], vec![""], vec!["r2"]]
    );
    assert_eq!(change.operation, TableGridOperation::InsertRowAbove);
    assert_eq!(change.direction, TableDirection::Up);
    assert_eq!(change.inserted_index, Some(2));
    let (below, change) = up.insert_row_below(1).unwrap();
    assert_eq!(
        texts(&below),
        vec![vec!["r0"], vec![""], vec!["r1"], vec!["r2"]]
    );
    assert_eq!(change.inserted_index, Some(1));
    // Inserting visually above the top physical row (reading index 2) appends
    // to reading order at index 3.
    let (top, change) = up.insert_row_above(2).unwrap();
    assert_eq!(
        texts(&top),
        vec![vec!["r0"], vec!["r1"], vec!["r2"], vec![""]]
    );
    assert_eq!(change.inserted_index, Some(3));
}

#[test]
fn insert_column_left_and_right_copy_anchor_width_and_shift_content() {
    let base = TableGrid::new(
        TableDirection::Down,
        vec![
            TableColumn::new(5.0, "A"),
            TableColumn::new(6.0, "B"),
            TableColumn::new(7.0, "C"),
        ],
        vec![
            TableRow::new(
                1.0,
                vec![
                    TableCell::text("a"),
                    TableCell::text("b"),
                    TableCell::text("c"),
                ],
            ),
            TableRow::new(
                2.0,
                vec![
                    TableCell::text("d"),
                    TableCell::text("e"),
                    TableCell::text("f"),
                ],
            ),
        ],
    )
    .unwrap();
    let mut rows = base.rows().to_vec();
    rows[0].cells[1].margins = TableCellMargins::uniform(0.4);
    let base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();

    let (left, change) = base.insert_column_left(1).unwrap();
    assert_eq!(change.operation, TableGridOperation::InsertColumnLeft);
    assert_eq!(change.inserted_index, Some(1));
    assert_eq!(change.inserted_extent, Some(6.0));
    assert_eq!(left.column_count(), 4);
    assert_eq!(left.columns()[1].width, 6.0);
    assert_eq!(left.columns()[1].name, "");
    assert_eq!(texts(&left)[0], vec!["a", "", "b", "c"]);
    assert_eq!(texts(&left)[1], vec!["d", "", "e", "f"]);
    assert_eq!(left.columns()[0].width, 5.0);
    assert_eq!(left.columns()[2].width, 6.0);
    assert_eq!(left.columns()[3].width, 7.0);
    assert_eq!(
        left.rows()[0].cells[2].margins,
        TableCellMargins::uniform(0.4)
    );
    assert_eq!(change.margin_cells_shifted, 1);

    let (right, change) = base.insert_column_right(1).unwrap();
    assert_eq!(change.operation, TableGridOperation::InsertColumnRight);
    assert_eq!(change.inserted_index, Some(2));
    assert_eq!(change.inserted_extent, Some(6.0));
    assert_eq!(texts(&right)[0], vec!["a", "b", "", "c"]);
    assert_eq!(right.columns()[2].width, 6.0);
    assert_eq!(right.columns()[3].width, 7.0);
    assert_eq!(change.margin_cells_shifted, 0);

    // Up direction does not reorder columns.
    let up = TableGrid::new(
        TableDirection::Up,
        base.columns().to_vec(),
        base.rows().to_vec(),
    )
    .unwrap();
    let (up_right, change) = up.insert_column_right(0).unwrap();
    assert_eq!(change.direction, TableDirection::Up);
    assert_eq!(texts(&up_right)[0], vec!["a", "", "b", "c"]);
    assert_eq!(up_right.columns()[1].width, 5.0);
}

#[test]
fn delete_row_and_column_remove_extents_and_keep_remaining_order() {
    let base = TableGrid::new(
        TableDirection::Down,
        vec![
            TableColumn::new(5.0, "A"),
            TableColumn::new(6.0, "B"),
            TableColumn::new(7.0, "C"),
        ],
        vec![
            TableRow::new(
                1.0,
                vec![
                    TableCell::text("a"),
                    TableCell::text("b"),
                    TableCell::text("c"),
                ],
            ),
            TableRow::new(
                2.0,
                vec![
                    TableCell::text("d"),
                    TableCell::text("e"),
                    TableCell::text("f"),
                ],
            ),
            TableRow::new(
                3.0,
                vec![
                    TableCell::text("g"),
                    TableCell::text("h"),
                    TableCell::text("i"),
                ],
            ),
        ],
    )
    .unwrap();
    let mut rows = base.rows().to_vec();
    rows[1].cells[1].margins = TableCellMargins::uniform(0.3);
    rows[2].cells[2].margins = TableCellMargins::uniform(0.2);
    let base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();

    let (after_row, change) = base.delete_row(1).unwrap();
    assert_eq!(change.operation, TableGridOperation::DeleteRow);
    assert_eq!(change.removed_index, Some(1));
    assert_eq!(change.removed_extent, Some(2.0));
    assert_eq!(change.rows_before, 3);
    assert_eq!(change.rows_after, 2);
    assert_eq!(
        texts(&after_row),
        vec![
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
            vec!["g".to_string(), "h".to_string(), "i".to_string()]
        ]
    );
    assert_eq!(after_row.rows()[0].height, 1.0);
    assert_eq!(after_row.rows()[1].height, 3.0);
    assert_eq!(change.margin_cells_before, 2);
    assert_eq!(change.margin_cells_after, 1);
    assert_eq!(change.margin_cells_shifted, 1);
    assert_eq!(change.margin_cells_removed, 1);
    assert_eq!(
        after_row.rows()[1].cells[2].margins,
        TableCellMargins::uniform(0.2)
    );

    let (after_column, change) = base.delete_column(1).unwrap();
    assert_eq!(change.operation, TableGridOperation::DeleteColumn);
    assert_eq!(change.removed_index, Some(1));
    assert_eq!(change.removed_extent, Some(6.0));
    assert_eq!(change.columns_before, 3);
    assert_eq!(change.columns_after, 2);
    assert_eq!(
        after_column
            .columns()
            .iter()
            .map(|c| c.name.as_str())
            .collect::<Vec<_>>(),
        vec!["A", "C"]
    );
    assert_eq!(after_column.columns()[0].width, 5.0);
    assert_eq!(after_column.columns()[1].width, 7.0);
    assert_eq!(texts(&after_column)[0], vec!["a", "c"]);
    assert_eq!(texts(&after_column)[1], vec!["d", "f"]);
    assert_eq!(texts(&after_column)[2], vec!["g", "i"]);
    assert_eq!(change.margin_cells_before, 2);
    assert_eq!(change.margin_cells_after, 1);
    assert_eq!(change.margin_cells_shifted, 1);
    assert_eq!(change.margin_cells_removed, 1);
    assert_eq!(
        after_column.rows()[2].cells[1].margins,
        TableCellMargins::uniform(0.2)
    );
}

#[test]
fn last_row_and_last_column_are_never_deleted() {
    let one = grid(TableDirection::Down, 1, 1);
    assert_eq!(refusal_code(one.delete_row(0)), "table.op_last_row");
    assert_eq!(refusal_code(one.delete_column(0)), "table.op_last_column");
    assert_eq!(one.row_count(), 1);
    assert_eq!(one.column_count(), 1);

    let strip = grid(TableDirection::Down, 1, 2);
    let (after, _) = strip.delete_column(0).unwrap();
    assert_eq!(after.row_count(), 1);
    assert_eq!(after.column_count(), 1);
    assert_eq!(refusal_code(after.delete_row(0)), "table.op_last_row");
    assert_eq!(refusal_code(after.delete_column(0)), "table.op_last_column");

    let tall = grid(TableDirection::Up, 2, 1);
    let (after, _) = tall.delete_row(0).unwrap();
    assert_eq!(after.row_count(), 1);
    assert_eq!(after.column_count(), 1);
    assert_eq!(refusal_code(after.delete_row(0)), "table.op_last_row");
    assert_eq!(refusal_code(after.delete_column(0)), "table.op_last_column");
}

#[test]
fn empty_grid_refuses_every_operator_without_changing() {
    let empty = TableGrid::empty(TableDirection::Down);
    assert!(empty.is_empty());
    assert_eq!(empty.validate(), Ok(()));
    let before = empty.clone();
    assert_eq!(refusal_code(empty.insert_row_above(0)), "table.op_empty");
    assert_eq!(refusal_code(empty.insert_row_below(0)), "table.op_empty");
    assert_eq!(refusal_code(empty.delete_row(0)), "table.op_empty");
    assert_eq!(refusal_code(empty.insert_column_left(0)), "table.op_empty");
    assert_eq!(refusal_code(empty.insert_column_right(0)), "table.op_empty");
    assert_eq!(refusal_code(empty.delete_column(0)), "table.op_empty");
    assert_eq!(empty, before);
    assert!(TableGrid::uniform(TableDirection::Down, 0, 0, 10.0, 1.0).is_err());
    assert!(TableGrid::uniform(TableDirection::Down, 0, 2, 10.0, 1.0).is_err());
    assert!(TableGrid::uniform(TableDirection::Down, 2, 0, 10.0, 1.0).is_err());
}

#[test]
fn out_of_range_operations_are_refused() {
    let base = grid(TableDirection::Down, 2, 2);
    assert_eq!(
        refusal_code(base.insert_row_above(2)),
        "table.op_out_of_range"
    );
    assert_eq!(
        refusal_code(base.insert_row_below(2)),
        "table.op_out_of_range"
    );
    assert_eq!(refusal_code(base.delete_row(2)), "table.op_out_of_range");
    assert_eq!(
        refusal_code(base.insert_column_left(2)),
        "table.op_out_of_range"
    );
    assert_eq!(
        refusal_code(base.insert_column_right(2)),
        "table.op_out_of_range"
    );
    assert_eq!(refusal_code(base.delete_column(2)), "table.op_out_of_range");
    assert_eq!(base.row_count(), 2);
    assert_eq!(base.column_count(), 2);
    // Boundary anchors are valid.
    assert!(base.insert_row_above(1).is_ok());
    assert!(base.insert_row_below(1).is_ok());
    assert!(base.insert_column_left(1).is_ok());
    assert!(base.insert_column_right(1).is_ok());
}

#[test]
fn constructor_validation_refuses_malformed_grids_and_merges() {
    let ragged = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(10.0), TableColumn::sized(10.0)],
        vec![TableRow::new(1.0, vec![TableCell::empty()])],
    );
    assert_eq!(refusal_code(ragged), "table.grid_ragged");

    let half_empty = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(10.0)],
        Vec::new(),
    );
    assert_eq!(refusal_code(half_empty), "table.grid_ragged");

    let bad_width = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(0.0)],
        vec![TableRow::filled(1.0, 1)],
    );
    assert_eq!(refusal_code(bad_width), "table.grid_invalid_size");

    let bad_height = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(10.0)],
        vec![TableRow::filled(f64::NAN, 1)],
    );
    assert_eq!(refusal_code(bad_height), "table.grid_invalid_size");

    let bad_margin = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(10.0)],
        vec![TableRow::new(
            1.0,
            vec![TableCell::empty().with_margins(TableCellMargins {
                left: Some(f64::INFINITY),
                ..TableCellMargins::INHERIT
            })],
        )],
    );
    assert_eq!(refusal_code(bad_margin), "table.grid_invalid_size");

    let zero_span = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(10.0)],
        vec![TableRow::new(
            1.0,
            vec![TableCell::empty().with_merge(0, 1)],
        )],
    );
    assert_eq!(refusal_code(zero_span), "table.merge_span");

    let out_of_grid = grid(TableDirection::Down, 2, 2);
    let rows = out_of_grid.rows().to_vec();
    let mut rows = rows;
    rows[1].cells[1].merge_height = 2;
    rows[1].cells[1].merge_width = 2;
    let out_of_grid = TableGrid::new(
        out_of_grid.direction(),
        out_of_grid.columns().to_vec(),
        rows,
    );
    assert_eq!(refusal_code(out_of_grid), "table.merge_out_of_grid");

    let overlap_base = grid(TableDirection::Down, 3, 3);
    let overlap = write_merge(&overlap_base, 0, 0, 2, 2);
    let mut rows = overlap.rows().to_vec();
    rows[1].cells[1].merge_height = 2;
    rows[1].cells[1].merge_width = 2;
    let overlap = TableGrid::new(overlap.direction(), overlap.columns().to_vec(), rows);
    assert_eq!(refusal_code(overlap), "table.merge_overlap");
}

#[test]
fn inserting_inside_a_merge_expands_it_and_outside_shifts_or_keeps_it() {
    let base = grid(TableDirection::Down, 2, 2);
    let base = write_merge(&base, 0, 0, 2, 2);
    assert!(base.is_covered(1, 1));
    assert_eq!(base.merge_anchor(1, 1), Some((0, 0)));

    let (inside, change) = base.insert_row_below(0).unwrap();
    assert_eq!(inside.row_count(), 3);
    assert_eq!(inside.rows()[0].cells[0].merge_height, 3);
    assert_eq!(inside.rows()[0].cells[0].merge_width, 2);
    assert_eq!(inside.merge_anchor(2, 1), Some((0, 0)));
    assert!(inside.is_covered(2, 0));
    assert_eq!(
        change.merge_remaps,
        vec![crate::table_entity::ops::MergeRemap {
            before_anchor: (0, 0),
            after_anchor: Some((0, 0)),
            before_span: (2, 2),
            after_span: Some((3, 2)),
            kind: MergeRemapKind::Expanded,
        }]
    );

    // Inserting at the anchor's own index shifts the anchor down.
    let (before, change) = base.insert_row_above(0).unwrap();
    assert_eq!(before.rows()[1].cells[0].merge_height, 2);
    assert_eq!(before.rows()[1].cells[0].merge_width, 2);
    assert_eq!(before.merge_anchor(2, 1), Some((1, 0)));
    assert!(!before.is_covered(0, 0));
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Shifted);
    assert_eq!(change.merge_remaps[0].after_anchor, Some((1, 0)));
    assert_eq!(change.merge_remaps[0].after_span, Some((2, 2)));

    // Inserting immediately after the merge range leaves it unchanged.
    let (after, change) = base.insert_row_above(1).unwrap();
    // `above(1)` in Down inserts at index 1, which is inside rows 0..2, so it
    // expands; use `below(1)` (index 2) for the boundary-after case.
    assert_eq!(after.rows()[0].cells[0].merge_height, 3);
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Expanded);
    let (after_range, change) = base.insert_row_below(1).unwrap();
    assert_eq!(after_range.rows()[0].cells[0].merge_height, 2);
    assert_eq!(after_range.rows()[0].cells[0].merge_width, 2);
    assert!(change.merge_remaps.is_empty());

    // Horizontal merge expansion and shift.
    let wide = write_merge(&grid(TableDirection::Down, 2, 2), 0, 0, 1, 2);
    let (wide_inside, change) = wide.insert_column_right(0).unwrap();
    assert_eq!(wide_inside.rows()[0].cells[0].merge_height, 1);
    assert_eq!(wide_inside.rows()[0].cells[0].merge_width, 3);
    assert!(wide_inside.is_covered(0, 2));
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Expanded);
    assert_eq!(change.merge_remaps[0].after_span, Some((1, 3)));
    let (wide_shift, change) = wide.insert_column_left(0).unwrap();
    assert_eq!(wide_shift.rows()[0].cells[1].merge_width, 2);
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Shifted);
    assert_eq!(change.merge_remaps[0].after_anchor, Some((0, 1)));
    let (wide_after, change) = wide.insert_column_right(1).unwrap();
    assert_eq!(wide_after.rows()[0].cells[0].merge_width, 2);
    assert!(change.merge_remaps.is_empty());
}

#[test]
fn deleting_inside_a_merge_shrinks_it_and_keeps_the_anchor() {
    let base = grid(TableDirection::Down, 3, 2);
    let base = write_merge(&base, 0, 0, 3, 1);
    let mut rows = base.rows().to_vec();
    rows[0].cells[0].text = "anchor".to_string();
    rows[0].cells[0].margins = TableCellMargins::uniform(0.7);
    rows[0].cells[0].format = TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr1");
    let base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();

    let (shrunk, change) = base.delete_row(1).unwrap();
    assert_eq!(shrunk.row_count(), 2);
    assert_eq!(shrunk.rows()[0].cells[0].merge_height, 2);
    assert_eq!(shrunk.rows()[0].cells[0].merge_width, 1);
    assert_eq!(shrunk.rows()[0].cells[0].text, "anchor");
    assert_eq!(
        shrunk.rows()[0].cells[0].margins,
        TableCellMargins::uniform(0.7)
    );
    assert_eq!(
        shrunk.rows()[0].cells[0].format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr1")
    );
    assert_eq!(shrunk.merge_anchor(1, 0), Some((0, 0)));
    assert_eq!(change.merge_remaps.len(), 1);
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Shrunk);
    assert_eq!(change.merge_remaps[0].before_span, (3, 1));
    assert_eq!(change.merge_remaps[0].after_span, Some((2, 1)));
    assert_eq!(change.merge_remaps[0].after_anchor, Some((0, 0)));
}

#[test]
fn deleting_the_anchor_row_reanchors_and_preserves_content() {
    let base = grid(TableDirection::Down, 3, 2);
    let base = write_merge(&base, 0, 0, 3, 1);
    let mut rows = base.rows().to_vec();
    rows[0].cells[0].text = "anchor".to_string();
    rows[0].cells[0].margins = TableCellMargins::uniform(0.7);
    rows[0].cells[0].format = TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr1");
    rows[1].cells[0].text = "placeholder".to_string();
    let base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();

    let (reanchored, change) = base.delete_row(0).unwrap();
    assert_eq!(reanchored.row_count(), 2);
    assert_eq!(reanchored.rows()[0].cells[0].merge_height, 2);
    assert_eq!(reanchored.rows()[0].cells[0].merge_width, 1);
    assert_eq!(reanchored.rows()[0].cells[0].text, "anchor");
    assert_eq!(
        reanchored.rows()[0].cells[0].margins,
        TableCellMargins::uniform(0.7)
    );
    assert_eq!(
        reanchored.rows()[0].cells[0].format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr1")
    );
    assert_eq!(reanchored.merge_anchor(1, 0), Some((0, 0)));
    assert_eq!(change.merge_remaps.len(), 1);
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Reanchored);
    assert_eq!(change.merge_remaps[0].before_anchor, (0, 0));
    assert_eq!(change.merge_remaps[0].after_anchor, Some((0, 0)));
    assert_eq!(change.merge_remaps[0].before_span, (3, 1));
    assert_eq!(change.merge_remaps[0].after_span, Some((2, 1)));
}

#[test]
fn deleting_a_two_span_anchor_degrades_the_merge_to_one_cell() {
    let base = grid(TableDirection::Down, 2, 1);
    let base = write_merge(&base, 0, 0, 2, 1);
    let mut rows = base.rows().to_vec();
    rows[0].cells[0].text = "keep".to_string();
    let base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();
    let (after, change) = base.delete_row(0).unwrap();
    assert_eq!(after.row_count(), 1);
    assert_eq!(after.rows()[0].cells[0].merge_height, 1);
    assert_eq!(after.rows()[0].cells[0].merge_width, 1);
    assert_eq!(after.rows()[0].cells[0].text, "keep");
    assert!(after.merge_anchors().is_empty());
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Reanchored);
    assert_eq!(change.merge_remaps[0].after_span, Some((1, 1)));
}

#[test]
fn deleting_the_only_row_of_a_horizontal_merge_removes_it() {
    // A 1-row horizontal merge in row 0, with a normal row below.
    let base = grid(TableDirection::Down, 2, 2);
    let base = write_merge(&base, 0, 0, 1, 2);
    let mut rows = base.rows().to_vec();
    rows[0].cells[0].text = "title".to_string();
    let base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();
    let (after, change) = base.delete_row(0).unwrap();
    assert_eq!(after.row_count(), 1);
    assert!(after.merge_anchors().is_empty());
    assert_eq!(texts(&after), vec![vec!["", ""]]);
    assert_eq!(change.merge_remaps.len(), 1);
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Removed);
    assert_eq!(change.merge_remaps[0].after_anchor, None);
    assert_eq!(change.merge_remaps[0].after_span, None);
}

#[test]
fn column_delete_shrinks_reanchors_and_removes_merges() {
    let base = grid(TableDirection::Down, 2, 3);
    let base = write_merge(&base, 0, 0, 1, 3);
    let mut rows = base.rows().to_vec();
    rows[0].cells[0].text = "wide".to_string();
    rows[0].cells[0].margins = TableCellMargins::uniform(0.2);
    let base = TableGrid::new(base.direction(), base.columns().to_vec(), rows).unwrap();

    let (shrunk, change) = base.delete_column(1).unwrap();
    assert_eq!(shrunk.column_count(), 2);
    assert_eq!(shrunk.rows()[0].cells[0].merge_width, 2);
    assert_eq!(shrunk.rows()[0].cells[0].merge_height, 1);
    assert_eq!(shrunk.rows()[0].cells[0].text, "wide");
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Shrunk);
    assert_eq!(change.merge_remaps[0].after_span, Some((1, 2)));

    let (reanchored, change) = base.delete_column(0).unwrap();
    assert_eq!(reanchored.column_count(), 2);
    assert_eq!(reanchored.rows()[0].cells[0].merge_width, 2);
    assert_eq!(reanchored.rows()[0].cells[0].text, "wide");
    assert_eq!(
        reanchored.rows()[0].cells[0].margins,
        TableCellMargins::uniform(0.2)
    );
    assert_eq!(reanchored.merge_anchor(0, 1), Some((0, 0)));
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Reanchored);
    assert_eq!(change.merge_remaps[0].after_span, Some((1, 2)));

    // A vertical merge that occupies only the deleted column is removed.
    let vertical = grid(TableDirection::Up, 2, 2);
    let vertical = write_merge(&vertical, 0, 1, 2, 1);
    let (after, change) = vertical.delete_column(1).unwrap();
    assert_eq!(after.column_count(), 1);
    assert!(after.merge_anchors().is_empty());
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Removed);
}

#[test]
fn deleting_outside_a_merge_shifts_or_keeps_the_anchor() {
    let base = grid(TableDirection::Down, 3, 2);
    let base = write_merge(&base, 1, 0, 2, 1);
    // Delete row 0: anchor shifts up.
    let (shifted, change) = base.delete_row(0).unwrap();
    assert_eq!(shifted.merge_anchor(1, 0), Some((0, 0)));
    assert_eq!(shifted.rows()[0].cells[0].merge_height, 2);
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Shifted);
    assert_eq!(change.merge_remaps[0].after_anchor, Some((0, 0)));
    assert_eq!(change.merge_remaps[0].after_span, Some((2, 1)));
    // Inserting between anchors at 1..3 expands; deleting the last row (index
    // 2) is inside the span and shrinks.
    let (shrunk, change) = base.delete_row(2).unwrap();
    assert_eq!(shrunk.rows()[1].cells[0].merge_height, 1);
    assert_eq!(shrunk.rows()[1].cells[0].merge_width, 1);
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Shrunk);
    // Deleting a row before the merge is the only shift case; delete row 0 of
    // a grid whose merge is at row 0 is not a shift. Add a fresh shift case.
    let base2 = grid(TableDirection::Down, 3, 2);
    let base2 = write_merge(&base2, 0, 0, 2, 1);
    let (deleted, change) = base2.delete_row(2).unwrap();
    assert_eq!(deleted.rows()[0].cells[0].merge_height, 2);
    assert!(change.merge_remaps.is_empty());
}

#[test]
fn multi_merge_grids_stay_valid_across_every_single_operation() {
    let base = grid(TableDirection::Down, 4, 4);
    let base = write_merge(&base, 0, 0, 2, 2);
    let base = write_merge(&base, 2, 1, 1, 2);
    let base = write_merge(&base, 1, 3, 2, 1);
    assert_eq!(base.validate(), Ok(()));
    for direction in [TableDirection::Down, TableDirection::Up] {
        let grid =
            TableGrid::new(direction, base.columns().to_vec(), base.rows().to_vec()).unwrap();
        for row in 0..grid.row_count() {
            let (above, _) = grid.insert_row_above(row).unwrap();
            assert_eq!(above.validate(), Ok(()), "insert above {row} {direction:?}");
            let (below, _) = grid.insert_row_below(row).unwrap();
            assert_eq!(below.validate(), Ok(()), "insert below {row} {direction:?}");
            let (deleted, _) = grid.delete_row(row).unwrap();
            assert_eq!(deleted.validate(), Ok(()), "delete row {row} {direction:?}");
        }
        for column in 0..grid.column_count() {
            let (left, _) = grid.insert_column_left(column).unwrap();
            assert_eq!(left.validate(), Ok(()), "insert left {column}");
            let (right, _) = grid.insert_column_right(column).unwrap();
            assert_eq!(right.validate(), Ok(()), "insert right {column}");
            let (deleted, _) = grid.delete_column(column).unwrap();
            assert_eq!(deleted.validate(), Ok(()), "delete column {column}");
        }
    }
}

#[test]
fn two_step_insert_delete_round_trips_the_grid_shape_and_keeps_valid_merges() {
    let base = grid(TableDirection::Down, 3, 3);
    let base = write_merge(&base, 0, 0, 2, 2);
    let base = write_text(&base, 0, 0, "anchor");
    let (inserted, change) = base.insert_row_below(0).unwrap();
    assert_eq!(change.inserted_index, Some(1));
    assert_eq!(inserted.rows()[0].cells[0].merge_height, 3);
    // Delete the row that was inserted; the merge shrinks back to its old span.
    let (restored, change) = inserted.delete_row(1).unwrap();
    assert_eq!(restored.row_count(), base.row_count());
    assert_eq!(restored.rows()[0].cells[0].merge_height, 2);
    assert_eq!(restored.rows()[0].cells[0].merge_width, 2);
    assert_eq!(restored.rows()[0].cells[0].text, "anchor");
    assert_eq!(change.merge_remaps[0].kind, MergeRemapKind::Shrunk);
    assert_eq!(restored.validate(), Ok(()));
}

#[test]
fn operators_keep_format_and_state_on_moved_cells_and_insert_defaults() {
    let format = TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2");
    let cell = TableCell::text("a")
        .with_format(format.clone())
        .with_state(TableCellState::CONTENT_LOCKED);
    let base = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(10.0), TableColumn::sized(10.0)],
        vec![TableRow::new(1.0, vec![cell.clone(), TableCell::empty()])],
    )
    .unwrap();
    let (inserted_column, _) = base.insert_column_right(0).unwrap();
    assert_eq!(inserted_column.rows()[0].cells[0].format, format);
    assert_eq!(
        inserted_column.rows()[0].cells[0].state,
        TableCellState::CONTENT_LOCKED
    );
    assert_eq!(
        inserted_column.rows()[0].cells[1].format,
        TableCellFormat::default(),
        "the inserted column cell keeps the default format"
    );
    assert_eq!(
        inserted_column.rows()[0].cells[1].state,
        TableCellState::NONE
    );
    let (inserted_row, _) = base.insert_row_below(0).unwrap();
    assert_eq!(inserted_row.rows()[0].cells[0].format, format);
    assert_eq!(
        inserted_row.rows()[0].cells[0].state,
        TableCellState::CONTENT_LOCKED
    );
    assert_eq!(
        inserted_row.rows()[1].cells[0].format,
        TableCellFormat::default()
    );
    assert_eq!(inserted_row.rows()[1].cells[0].state, TableCellState::NONE);
    // A re-anchored merged cell carries its whole cell (format and state too).
    let merged = TableGrid::new(
        TableDirection::Down,
        vec![TableColumn::sized(10.0), TableColumn::sized(10.0)],
        vec![
            TableRow::new(1.0, vec![cell.with_merge(1, 2), TableCell::empty()]),
            TableRow::new(1.0, vec![TableCell::empty(), TableCell::empty()]),
        ],
    )
    .unwrap();
    let (deleted, _) = merged.delete_column(0).unwrap();
    assert_eq!(deleted.rows()[0].cells[0].format, format);
    assert_eq!(
        deleted.rows()[0].cells[0].state,
        TableCellState::CONTENT_LOCKED
    );
}
