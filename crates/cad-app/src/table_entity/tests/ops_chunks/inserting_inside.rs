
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
