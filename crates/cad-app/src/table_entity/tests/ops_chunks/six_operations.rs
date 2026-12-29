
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
