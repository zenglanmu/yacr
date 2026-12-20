//! `TABLEDIT INSERTROW ABOVE|BELOW`, `DELETEROW`, `INSERTCOL LEFT|RIGHT` and
//! `DELETECOL` contracts: the current `tableCell` anchors one pure grid
//! operator, the whole table definition is rewritten in one transaction / one
//! undo step, existing cell style/text and the table style snapshot survive,
//! merge spans follow the pure rule table, and every refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::app_drawing::table_payload::{
    TableCellAddress, TableCellBorderCommand, TableColorValue, TableLineweightValue,
    TableMarginValue, TablePayload, TableStyleCommand,
};
use crate::table_cell::TableCellSelection;
use crate::table_entity::TableGridOperation;
use cad_domain::{
    TableCellAlignment, TableCellGeometry, TableCellMargins, TableGeometry, TableParts,
    TableRowGeometry,
};

fn create_selected_table(
    app: &mut Application,
    session: &mut SessionState,
    rows: u32,
    cols: u32,
) -> EntityId {
    let id = create_table(app, session, rows, cols, 4.0, 3.0, p3(0.0, 0.0, 0.0));
    session.selection.replace([ref_of(id.0)]);
    id
}

fn execute_table_payload(
    app: &mut Application,
    session: &mut SessionState,
    payload: TablePayload,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::Table(Box::new(payload)),
    )
}

fn text_cell(app: &mut Application, session: &mut SessionState, row: u32, col: u32, text: &str) {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(row, col, text),
    )
    .expect("TABLEDIT writes the cell text");
}

fn anchor(app: &mut Application, session: &mut SessionState, id: EntityId, row: u32, col: u32) {
    session.set_table_cell(Some(TableCellSelection::new(id, row, col)));
    let _ = app;
}

fn assert_undo_round_trip(
    app: &mut Application,
    session: &mut SessionState,
    id: EntityId,
    before: &TableGeometry,
    after: &TableGeometry,
) {
    execute(app, session, CommandId::Undo, CommandPayload::None)
        .expect("UNDO reverts the row/column edit");
    assert_eq!(
        stored_table_of(app, id),
        *before,
        "undo restores the exact table"
    );
    execute(app, session, CommandId::Redo, CommandPayload::None)
        .expect("REDO reapplies the row/column edit");
    assert_eq!(
        stored_table_of(app, id),
        *after,
        "redo restores the exact new table"
    );
}

fn app_with_stored_table(table: TableGeometry) -> (Application, SessionState, EntityId) {
    let (mut app, _) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbTable".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Table(Box::new(table)),
            draw_order: 0,
        })
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("the open document")
        .drawing = Arc::new(builder.finish().unwrap());
    let session = SessionState::new(DocumentId(1), AppMode::Work);
    (app, session, EntityId(1))
}

#[test]
pub(crate) fn insert_row_above_and_below_keep_cell_definitions_in_one_undo_step() {
    // Above: the anchor's whole definition moves down; a blank row takes the
    // anchor row's height and inherited margins.
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 2, 2);
    text_cell(&mut app, &mut session, 1, 1, "a");
    text_cell(&mut app, &mut session, 1, 2, "c");
    text_cell(&mut app, &mut session, 2, 2, "b");
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Format {
            cell: TableCellAddress { row: 2, col: 2 },
            alignment: Some(TableCellAlignment::from_label("TL").expect("TL")),
            rotation: Some(45.0f64.to_radians()),
            color: Some(TableColorValue::Aci(1)),
            fill: Some(TableColorValue::Aci(3)),
            lineweight: Some(TableLineweightValue::Millimetres(0.35)),
            border_color: Some(TableColorValue::Aci(6)),
            border: Some(TableCellBorderCommand {
                visible: Some(false),
                spacing: Some(0.25),
            }),
            margin: Some(TableMarginValue::Values(TableCellMargins::new(
                1.0, 2.0, 3.0, 4.0,
            ))),
            data_format: None,
        },
    )
    .expect("TABLEDIT FORMAT stores the anchor style");
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Style(Box::new(TableStyleCommand {
            name: Some("Custom".into()),
            ..TableStyleCommand::default()
        })),
    )
    .expect("TABLEDIT STYLE names the table style");
    let before = stored_table_of(&app, id);
    let anchor_cell = before.cell(1, 1).expect("the styled anchor").clone();
    let anchor_margins = before.cell_margins(1, 1).expect("anchor margins");
    assert_eq!(before.style_name(), "Custom");
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    anchor(&mut app, &mut session, id, 2, 2);
    let outcome = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertRowAbove),
    )
    .expect("INSERTROW ABOVE writes one row");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "tabledit.insert_row_above"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(
        outcome.changes.as_ref().expect("change set").after.0,
        revision_before.0 + 1,
        "one revision bump"
    );
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let inserted = stored_table_of(&app, id);
    assert_eq!(inserted.rows().len(), 3);
    assert_eq!(inserted.columns().len(), 2);
    assert_eq!(inserted.cell(0, 0).expect("cell").text, "a");
    assert_eq!(inserted.cell(0, 1).expect("cell").text, "c");
    assert_eq!(inserted.cell(1, 0).expect("cell").text, "");
    assert_eq!(inserted.cell(1, 1).expect("cell").text, "");
    assert_eq!(
        inserted.cell(2, 1).expect("moved anchor"),
        &anchor_cell,
        "the anchor cell keeps its full domain style and text"
    );
    assert_eq!(
        inserted.cell_margins(2, 1),
        Some(anchor_margins),
        "the margin override moves with the cell"
    );
    assert!(
        inserted
            .cell_margins(1, 1)
            .expect("inserted cell")
            .is_inherit(),
        "the inserted row inherits its margins"
    );
    assert_eq!(
        inserted.style_name(),
        "Custom",
        "the table style snapshot survives"
    );
    assert_eq!(inserted.style(), before.style());
    assert_eq!(inserted.frame(), before.frame());
    assert_eq!(inserted.columns(), before.columns());
    assert_eq!(
        inserted.rows()[1].height,
        before.rows()[1].height,
        "the inserted row copies the anchor row's height"
    );
    assert_undo_round_trip(&mut app, &mut session, id, &before, &inserted);

    // Below: the blank row lands after the anchor row.
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 2, 2);
    text_cell(&mut app, &mut session, 1, 1, "a");
    text_cell(&mut app, &mut session, 2, 2, "b");
    let before = stored_table_of(&app, id);
    let undo_before = undo_depth(&app);
    anchor(&mut app, &mut session, id, 2, 2);
    let outcome = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertRowBelow),
    )
    .expect("INSERTROW BELOW writes one row");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "tabledit.insert_row_below"));
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let inserted = stored_table_of(&app, id);
    assert_eq!(inserted.rows().len(), 3);
    assert_eq!(inserted.cell(1, 1).expect("cell").text, "b");
    assert_eq!(inserted.cell(2, 0).expect("cell").text, "");
    assert_eq!(inserted.cell(2, 1).expect("cell").text, "");
    assert_undo_round_trip(&mut app, &mut session, id, &before, &inserted);
}

#[test]
pub(crate) fn insert_column_left_and_right_shift_cells_and_copy_the_anchor_width() {
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 2, 2);
    text_cell(&mut app, &mut session, 1, 1, "a");
    text_cell(&mut app, &mut session, 1, 2, "b");
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Format {
            cell: TableCellAddress { row: 1, col: 2 },
            alignment: Some(TableCellAlignment::from_label("BR").expect("BR")),
            rotation: None,
            color: Some(TableColorValue::Aci(5)),
            fill: None,
            lineweight: None,
            border_color: None,
            border: None,
            margin: Some(TableMarginValue::Values(TableCellMargins::uniform(0.5))),
            data_format: None,
        },
    )
    .expect("style the right-hand cell");
    let before = stored_table_of(&app, id);
    let anchor_cell = before.cell(0, 1).expect("anchor cell").clone();
    let anchor_margins = before.cell_margins(0, 1).expect("anchor margins");
    anchor(&mut app, &mut session, id, 1, 2);
    let outcome = execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertColumnLeft),
    )
    .expect("INSERTCOL LEFT writes one column");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "tabledit.insert_column_left"));
    let inserted = stored_table_of(&app, id);
    assert_eq!(inserted.rows().len(), 2);
    assert_eq!(inserted.columns().len(), 3);
    assert_eq!(inserted.cell(0, 0).expect("cell").text, "a");
    assert_eq!(inserted.cell(0, 1).expect("cell").text, "");
    assert_eq!(
        inserted.cell(0, 2).expect("shifted cell"),
        &anchor_cell,
        "the right cell moves to column 3 with its style"
    );
    assert_eq!(inserted.cell_margins(0, 2), Some(anchor_margins));
    assert!(inserted.cell_margins(0, 1).expect("inserted").is_inherit());
    assert_eq!(inserted.cell(1, 1).expect("cell").text, "");
    assert_eq!(
        inserted.columns()[1].width,
        before.columns()[1].width,
        "the inserted column copies the anchor column's width"
    );
    assert_undo_round_trip(&mut app, &mut session, id, &before, &inserted);

    // Right: the new column lands after the anchor column.
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 2, 2);
    text_cell(&mut app, &mut session, 1, 1, "a");
    text_cell(&mut app, &mut session, 1, 2, "b");
    let before = stored_table_of(&app, id);
    anchor(&mut app, &mut session, id, 1, 2);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertColumnRight),
    )
    .expect("INSERTCOL RIGHT writes one column");
    let inserted = stored_table_of(&app, id);
    assert_eq!(inserted.columns().len(), 3);
    assert_eq!(inserted.cell(0, 1).expect("cell").text, "b");
    assert_eq!(inserted.cell(0, 2).expect("cell").text, "");
    assert_eq!(inserted.cell(1, 2).expect("cell").text, "");
    assert_undo_round_trip(&mut app, &mut session, id, &before, &inserted);
}

#[test]
pub(crate) fn delete_row_and_column_keep_survivors_and_follow_the_merge_rules() {
    // Delete a plain row and a plain column: survivors keep their content and
    // the deleted line's cells disappear.
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 3, 2);
    text_cell(&mut app, &mut session, 1, 1, "r1c1");
    text_cell(&mut app, &mut session, 2, 1, "r2c1");
    text_cell(&mut app, &mut session, 3, 1, "r3c1");
    let before = stored_table_of(&app, id);
    anchor(&mut app, &mut session, id, 2, 1);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteRow),
    )
    .expect("DELETEROW removes the anchor row");
    let after = stored_table_of(&app, id);
    assert_eq!(after.rows().len(), 2);
    assert_eq!(after.cell(0, 0).expect("cell").text, "r1c1");
    assert_eq!(after.cell(1, 0).expect("cell").text, "r3c1");
    assert_undo_round_trip(&mut app, &mut session, id, &before, &after);

    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 1, 3);
    text_cell(&mut app, &mut session, 1, 1, "c1");
    text_cell(&mut app, &mut session, 1, 2, "c2");
    text_cell(&mut app, &mut session, 1, 3, "c3");
    let before = stored_table_of(&app, id);
    anchor(&mut app, &mut session, id, 1, 2);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteColumn),
    )
    .expect("DELETECOL removes the anchor column");
    let after = stored_table_of(&app, id);
    assert_eq!(after.columns().len(), 2);
    assert_eq!(after.cell(0, 0).expect("cell").text, "c1");
    assert_eq!(after.cell(0, 1).expect("cell").text, "c3");
    assert_undo_round_trip(&mut app, &mut session, id, &before, &after);

    // Re-anchor: deleting the anchor row of a 2 x 2 merge moves the anchor
    // content/style/margin to the next surviving row; the span shrinks to 1 x 2.
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 2, 2);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Merge {
            anchor: TableCellAddress { row: 1, col: 1 },
            height: 2,
            width: 2,
        },
    )
    .expect("merge 2 x 2");
    text_cell(&mut app, &mut session, 1, 1, "anchor");
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Format {
            cell: TableCellAddress { row: 1, col: 1 },
            alignment: Some(TableCellAlignment::from_label("TL").expect("TL")),
            rotation: None,
            color: Some(TableColorValue::Aci(2)),
            fill: None,
            lineweight: None,
            border_color: None,
            border: None,
            margin: Some(TableMarginValue::Values(TableCellMargins::uniform(0.25))),
            data_format: None,
        },
    )
    .expect("style the merge anchor");
    let before = stored_table_of(&app, id);
    let anchor_style = before.cell(0, 0).expect("anchor").clone();
    anchor(&mut app, &mut session, id, 1, 1);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteRow),
    )
    .expect("DELETEROW removes the merge anchor row");
    let after = stored_table_of(&app, id);
    assert_eq!(after.rows().len(), 1);
    assert_eq!(after.columns().len(), 2);
    let reanchored = after.cell(0, 0).expect("re-anchored cell");
    assert_eq!(reanchored.text, "anchor");
    assert_eq!(reanchored.alignment, anchor_style.alignment);
    assert_eq!(reanchored.text_color, anchor_style.text_color);
    assert_eq!(reanchored.merge_height, 1);
    assert_eq!(reanchored.merge_width, 2);
    assert!(after.is_cell_covered(0, 1));
    assert_eq!(
        after.cell_margins(0, 0),
        Some(TableCellMargins::uniform(0.25))
    );
    assert_undo_round_trip(&mut app, &mut session, id, &before, &after);

    // Expand: inserting a column inside a 1 x 2 merge grows the span.
    let (mut app, mut session) = application_with_document();
    let id = create_selected_table(&mut app, &mut session, 2, 3);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Merge {
            anchor: TableCellAddress { row: 1, col: 1 },
            height: 1,
            width: 2,
        },
    )
    .expect("merge 1 x 2");
    text_cell(&mut app, &mut session, 1, 1, "merged");
    anchor(&mut app, &mut session, id, 1, 1);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertColumnRight),
    )
    .expect("INSERTCOL RIGHT inside the merge");
    let expanded = stored_table_of(&app, id);
    assert_eq!(expanded.columns().len(), 4);
    assert_eq!(expanded.cell(0, 0).expect("anchor").merge_width, 3);
    assert_eq!(expanded.cell(0, 0).expect("anchor").merge_height, 1);
    assert_eq!(expanded.cell(0, 0).expect("anchor").text, "merged");

    // Shrink: deleting a covered column inside the merge shrinks it by one
    // (3 -> 2); deleting the remaining covered column shrinks it to 1 x 1,
    // which is no longer a merge and keeps the anchor content.
    anchor(&mut app, &mut session, id, 1, 2);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteColumn),
    )
    .expect("DELETECOL inside the merge");
    let shrunk = stored_table_of(&app, id);
    assert_eq!(shrunk.columns().len(), 3);
    assert_eq!(shrunk.cell(0, 0).expect("anchor").merge_width, 2);
    assert_eq!(shrunk.cell(0, 0).expect("anchor").merge_height, 1);
    assert_eq!(shrunk.cell(0, 0).expect("anchor").text, "merged");
    assert!(shrunk.is_cell_covered(0, 1));
    anchor(&mut app, &mut session, id, 1, 2);
    execute_table_payload(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::DeleteColumn),
    )
    .expect("DELETECOL shrinks the merge to one column");
    let unmerged = stored_table_of(&app, id);
    assert_eq!(unmerged.columns().len(), 2);
    assert_eq!(unmerged.cell(0, 0).expect("anchor").merge_width, 1);
    assert_eq!(unmerged.cell(0, 0).expect("anchor").merge_height, 1);
    assert_eq!(unmerged.cell(0, 0).expect("anchor").text, "merged");
    assert!(!unmerged.is_cell_covered(0, 1));
}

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
