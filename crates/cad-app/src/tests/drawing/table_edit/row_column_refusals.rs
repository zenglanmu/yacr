
#[test]
pub(crate) fn row_column_refusals_write_nothing() {
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 2, 2);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    // No current cell yet: the selection alone is not a cell address.
    assert!(
        session.table_cell().is_none(),
        "a fresh selection has no tableCell"
    );
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertRowAbove),
    )
    .expect_err("no current cell is refused");
    assert!(error.to_string().contains("tabledit.no_cell"), "{error}");
    assert_no_write(&app, before_revision, before_undo);

    // A cell from another entity is not the selected table's cell.
    session.set_table_cell(Some(TableCellSelection::new(EntityId(id.0 + 1), 1, 1)));
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteRow),
    )
    .expect_err("a foreign current cell is refused");
    assert!(error.to_string().contains("tabledit.no_cell"), "{error}");
    assert_no_write(&app, before_revision, before_undo);

    // A stale address outside the live grid is refused, never clamped.
    session.set_table_cell(Some(TableCellSelection::new(id, 3, 1)));
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteColumn),
    )
    .expect_err("an out-of-grid current cell is refused");
    assert!(
        error.to_string().contains("tabledit.out_of_range"),
        "{error}"
    );
    assert_no_write(&app, before_revision, before_undo);

    // No selection is the shared pre-selection refusal.
    session.set_table_cell(Some(TableCellSelection::new(id, 1, 1)));
    session.selection.clear();
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertColumnLeft),
    )
    .expect_err("no selection is refused");
    assert!(
        error.to_string().contains("tabledit.no_selection"),
        "{error}"
    );
    assert_no_write(&app, before_revision, before_undo);

    // The pure operator's last-row / last-column refusals pass through with
    // their own stable names and write nothing.
    let one_row = create_selected_table(&mut app, &mut session, 1, 2);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    session.set_table_cell(Some(TableCellSelection::new(one_row, 1, 1)));
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteRow),
    )
    .expect_err("the last row cannot be deleted");
    assert!(error.to_string().contains("table.op_last_row"), "{error}");
    assert_no_write(&app, before_revision, before_undo);

    let one_column = create_selected_table(&mut app, &mut session, 2, 1);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    session.set_table_cell(Some(TableCellSelection::new(one_column, 1, 1)));
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteColumn),
    )
    .expect_err("the last column cannot be deleted");
    assert!(
        error.to_string().contains("table.op_last_column"),
        "{error}"
    );
    assert_no_write(&app, before_revision, before_undo);

    // The creation caps still bound an insertion: 1000 rows is the maximum, so
    // inserting one more row is refused before any write.
    let tall = create_selected_table(&mut app, &mut session, 1000, 1);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    session.set_table_cell(Some(TableCellSelection::new(tall, 1, 1)));
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertRowAbove),
    )
    .expect_err("inserting past 1000 rows is refused");
    assert!(error.to_string().contains("tabledit.too_large"), "{error}");
    assert_no_write(&app, before_revision, before_undo);
}

#[test]
pub(crate) fn empty_or_ragged_table_is_refused_by_name() {
    let empty = TableGeometry::from_import(TableParts {
        frame: cad_domain::TableFrame::default(),
        columns: Vec::new(),
        rows: Vec::new(),
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    });
    let (mut app, mut session, id) = app_with_stored_table(empty);
    session.selection.replace([ref_of(id.0)]);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertRowAbove),
    )
    .expect_err("an empty table has no row to edit");
    assert!(error.to_string().contains("table.op_empty"), "{error}");
    assert_no_write(&app, before_revision, before_undo);

    let ragged = TableGeometry::from_import(TableParts {
        frame: cad_domain::TableFrame::default(),
        columns: Vec::new(),
        rows: vec![TableRowGeometry {
            height: 3.0,
            cells: Vec::new(),
        }],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    });
    let (mut app, mut session, id) = app_with_stored_table(ragged);
    session.selection.replace([ref_of(id.0)]);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteColumn),
    )
    .expect_err("a ragged table is refused");
    assert!(error.to_string().contains("table.grid_ragged"), "{error}");
    assert_no_write(&app, before_revision, before_undo);
}
