//! Table cell data format and cell locking command contracts:
//! `TABLEDIT FORMAT … DATATYPE/UNIT/FMT`, `TABLEDIT LOCK|UNLOCK`,
//! `MATCHCELL`'s format copy/lock rule and the row/column operators' preserved
//! format/state.

#![allow(unused_imports, unused_macros)]
use super::table_ops::{address, assert_no_write, create_table, stored_table_of, undo_depth};
use super::*;

use cad_domain::{
    TableCellAlignment, TableCellDataType, TableCellFormat, TableCellState, TableGeometry,
    TableUnitType,
};

use crate::app_drawing::table_payload::{
    TableCellAddress, TableCellLockScope, TableDataFormatCommand, TablePayload,
};
use crate::command_payload::TableEditCommand;
use crate::table_cell::TableCellSelection;
use crate::table_entity::TableGridOperation;

fn table_command(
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

fn lock(
    app: &mut Application,
    session: &mut SessionState,
    cell: TableCellAddress,
    lock: bool,
    scope: TableCellLockScope,
) -> CadResult<CommandOutcome> {
    table_command(app, session, TablePayload::Lock { cell, lock, scope })
}

fn format_payload(cell: TableCellAddress, data_format: TableDataFormatCommand) -> TablePayload {
    TablePayload::Format {
        cell,
        alignment: None,
        rotation: None,
        color: None,
        fill: None,
        lineweight: None,
        border_color: None,
        border: None,
        margin: None,
        data_format: Some(data_format),
    }
}

fn text_edit(app: &mut Application, session: &mut SessionState, row: u32, col: u32, text: &str) {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::TableEdit(Box::new(TableEditCommand {
            row,
            col,
            text: text.to_string(),
        })),
    )
    .expect("TABLEDIT writes the cell text");
}

/// Every `Text` child of the table's derived display, in display order.
fn display_texts(table: &TableGeometry) -> Vec<String> {
    table
        .display()
        .iter()
        .filter_map(|child| match child {
            cad_domain::SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn tabledit_format_datatype_unit_fmt_writes_the_triple_in_one_step() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 2, 2);
    let undo_before = undo_depth(&app);
    let outcome = table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::DecimalNumber),
                unit_type: Some(TableUnitType::Distance),
                format_string: Some("%lu2%pr2".to_string()),
            },
        ),
    )
    .expect("FORMAT DATATYPE/UNIT/FMT writes");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tabledit.format"));
    let table = stored_table_of(&app, id);
    let cell = table.cell(0, 0).expect("cell");
    assert_eq!(
        cell.format,
        TableCellFormat::new("Decimal Number", "Distance", "%lu2%pr2")
    );
    assert_eq!(cell.state, TableCellState::NONE);
    // The neighbour keeps the General default.
    assert_eq!(
        table.cell(0, 1).expect("cell").format,
        TableCellFormat::general()
    );

    // `FMT` alone replaces only the format string; `DATATYPE` alone keeps a
    // compatible unit and falls back to Unitless when it is not.
    table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: None,
                unit_type: None,
                format_string: Some("%lu2%pr3".to_string()),
            },
        ),
    )
    .expect("FMT write");
    assert_eq!(
        stored_table_of(&app, id)
            .cell(0, 0)
            .expect("cell")
            .format
            .format_string,
        "%lu2%pr3"
    );
    table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::Text),
                unit_type: None,
                format_string: None,
            },
        ),
    )
    .expect("DATATYPE write");
    let cell = stored_table_of(&app, id).cell(0, 0).cloned().expect("cell");
    assert_eq!(cell.format.data_type, "Text");
    assert_eq!(
        cell.format.unit_type, "Unitless",
        "incompatible Distance -> Unitless"
    );
}

#[test]
fn an_incompatible_explicit_datatype_and_unit_is_refused_without_a_write() {
    let (mut app, mut session) = application_with_document();
    let _id = create_table(&mut app, &mut session, 1, 1);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::Text),
                unit_type: Some(TableUnitType::Distance),
                format_string: None,
            },
        ),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.format_conflict")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}

#[test]
fn lock_and_unlock_separate_content_and_format_and_keep_read_only_bits() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 2);
    let undo_before = undo_depth(&app);
    let outcome = lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::Content,
    )
    .expect("LOCK CONTENT writes");
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tabledit.lock"));
    let table = stored_table_of(&app, id);
    assert_eq!(
        table.cell(0, 0).expect("cell").state,
        TableCellState::CONTENT_LOCKED
    );
    assert_eq!(
        table.cell(0, 1).expect("cell").state,
        TableCellState::NONE,
        "the neighbour is untouched"
    );

    // LOCK FORMAT reaches only the format class.
    lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::Format,
    )
    .expect("LOCK FORMAT writes");
    assert_eq!(
        stored_table_of(&app, id).cell(0, 0).expect("cell").state,
        TableCellState::CONTENT_LOCKED.union(TableCellState::FORMAT_LOCKED)
    );
    // UNLOCK ALL clears both lock bits; the read-only/linked state was never
    // set here, so the result is the neutral state.
    lock(
        &mut app,
        &mut session,
        address(1, 1),
        false,
        TableCellLockScope::All,
    )
    .expect("UNLOCK ALL writes");
    assert_eq!(
        stored_table_of(&app, id).cell(0, 0).expect("cell").state,
        TableCellState::NONE
    );

    // Unlocking an already-unlocked class is `tabledit.unchanged` and writes
    // nothing.
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = lock(
        &mut app,
        &mut session,
        address(1, 1),
        false,
        TableCellLockScope::Content,
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.unchanged")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}

#[test]
fn content_lock_blocks_tabledit_text_and_format_lock_blocks_tabledit_format() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1);
    text_edit(&mut app, &mut session, 1, 1, "draft");
    lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::Content,
    )
    .expect("LOCK CONTENT");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::TableEdit(Box::new(TableEditCommand {
            row: 1,
            col: 1,
            text: "changed".to_string(),
        })),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.content_locked")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
    assert_eq!(
        stored_table_of(&app, id).cell(0, 0).expect("cell").text,
        "draft"
    );
    // A content lock does not block a format edit.
    table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::Text),
                unit_type: Some(TableUnitType::Unitless),
                format_string: Some(String::new()),
            },
        ),
    )
    .expect("format edit under content lock");

    lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::Format,
    )
    .expect("LOCK FORMAT");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = table_command(
        &mut app,
        &mut session,
        TablePayload::Format {
            cell: address(1, 1),
            alignment: Some(TableCellAlignment::from_label("TL").expect("TL")),
            rotation: None,
            color: None,
            fill: None,
            lineweight: None,
            border_color: None,
            border: None,
            margin: None,
            data_format: None,
        },
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.format_locked")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}

#[test]
fn matchcell_copies_format_but_not_state_and_refuses_a_format_locked_target() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 2);
    table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::WholeNumber),
                unit_type: Some(TableUnitType::Unitless),
                format_string: Some("%lu2%th44".to_string()),
            },
        ),
    )
    .expect("source format");
    lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::Content,
    )
    .expect("source content lock");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MatchCell),
        CommandPayload::Table(Box::new(TablePayload::MatchCell {
            source: address(1, 1),
            targets: vec![address(1, 2)],
        })),
    )
    .expect("MATCHCELL copies format");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "matchcell.applied"));
    let table = stored_table_of(&app, id);
    assert_eq!(
        table.cell(0, 1).expect("target").format,
        table.cell(0, 0).expect("source").format,
        "the data format is copied"
    );
    assert_eq!(
        table.cell(0, 1).expect("target").state,
        TableCellState::NONE,
        "the target cell state is not copied"
    );
    assert_eq!(
        table.cell(0, 0).expect("source").state,
        TableCellState::CONTENT_LOCKED
    );

    lock(
        &mut app,
        &mut session,
        address(1, 2),
        true,
        TableCellLockScope::Format,
    )
    .expect("target format lock");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MatchCell),
        CommandPayload::Table(Box::new(TablePayload::MatchCell {
            source: address(1, 1),
            targets: vec![address(1, 2)],
        })),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("matchcell.format_locked")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}

#[test]
fn row_and_column_operators_keep_format_and_state_and_inserted_cells_are_default() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 2);
    text_edit(&mut app, &mut session, 1, 1, "a");
    text_edit(&mut app, &mut session, 1, 2, "b");
    table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::DecimalNumber),
                unit_type: Some(TableUnitType::Unitless),
                format_string: Some("%lu2%pr1".to_string()),
            },
        ),
    )
    .expect("cell format");
    lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::Format,
    )
    .expect("cell format lock");
    session.set_table_cell(Some(TableCellSelection::new(id, 1, 1)));
    table_command(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertColumnRight),
    )
    .expect("INSERTCOL RIGHT");
    let table = stored_table_of(&app, id);
    assert_eq!(table.columns().len(), 3);
    let moved = table.cell(0, 0).expect("original cell");
    assert_eq!(moved.text, "a");
    assert_eq!(
        moved.format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr1")
    );
    assert_eq!(moved.state, TableCellState::FORMAT_LOCKED);
    let inserted = table.cell(0, 1).expect("inserted cell");
    assert_eq!(inserted.format, TableCellFormat::general());
    assert_eq!(inserted.state, TableCellState::NONE);
    let neighbour = table.cell(0, 2).expect("existing neighbour moved right");
    assert_eq!(neighbour.text, "b");

    // Inserting a row below keeps the same cell's format/state on the shifted
    // row and gives the new row default cells.
    session.set_table_cell(Some(TableCellSelection::new(id, 1, 1)));
    table_command(
        &mut app,
        &mut session,
        TablePayload::Grid(TableGridOperation::InsertRowBelow),
    )
    .expect("INSERTROW BELOW");
    let table = stored_table_of(&app, id);
    assert_eq!(table.rows().len(), 2);
    assert_eq!(
        table.cell(0, 0).expect("original cell").format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr1")
    );
    assert_eq!(
        table.cell(1, 0).expect("inserted cell").state,
        TableCellState::NONE
    );
    assert_eq!(
        table.cell(1, 0).expect("inserted cell").format,
        TableCellFormat::general()
    );
}

#[test]
fn tabledit_format_renders_the_formatted_value_and_keeps_the_raw_text_and_property_value() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1);
    text_edit(&mut app, &mut session, 1, 1, "1234.5");
    // Prime the revision-tagged bounds memo with the raw text's extent.
    let bounds_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .bounds()
        .expect("the table has an extent");
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);
    let outcome = table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::DecimalNumber),
                unit_type: Some(TableUnitType::Unitless),
                format_string: Some("%lu2%pr2".to_string()),
            },
        ),
    )
    .expect("FORMAT DATATYPE/UNIT/FMT writes");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    // The update announces the table as a changed representation, so any scene
    // cache built from the old revision is invalidated by the revision bump.
    let changes = outcome.changes.as_ref().expect("a change set");
    let announced = changes
        .changes
        .iter()
        .find_map(|change| match change {
            cad_db::ObjectChange::Update(object, mask) if object.0 == id.0 => {
                Some(mask.invalidates_representation())
            }
            _ => None,
        })
        .expect("the table entity is announced");
    assert!(
        announced,
        "a format edit must invalidate the entity's derived representation"
    );
    assert_eq!(changes.before, before_revision);
    assert_eq!(changes.after, revision(&app));
    // The formatted text ("1234.50", one character wider than "1234.5") must
    // be reflected by the next bounds read, not served from the old memo.
    let bounds_after = app.workspace.documents[&DocumentId(1)]
        .drawing
        .bounds()
        .expect("the table has an extent");
    assert!(
        bounds_after.1.x > bounds_before.1.x,
        "the formatted display extent must replace the stale memo: before {:?}, after {:?}",
        bounds_before,
        bounds_after
    );

    let table = stored_table_of(&app, id);
    let cell = table.cell(0, 0).expect("cell");
    assert_eq!(cell.text, "1234.5", "the stored raw value is untouched");
    assert_eq!(
        cell.format,
        TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2")
    );
    assert_eq!(
        cell.state,
        TableCellState::NONE,
        "the state stays unchanged"
    );
    // Properties / FIND / CSV read the stored raw text, never the derived
    // display string.
    assert_eq!(table.texts(), vec!["1234.5".to_string()]);
    assert_eq!(
        display_texts(&table),
        vec!["1234.50".to_string()],
        "the derived display shows the formatted value"
    );
    assert!(table.cell_format_fallbacks().is_empty());

    // Editing the raw text re-renders through the same stored format; the
    // stored value is still exactly what was typed.
    text_edit(&mut app, &mut session, 1, 1, "7.256");
    let table = stored_table_of(&app, id);
    assert_eq!(table.cell(0, 0).expect("cell").text, "7.256");
    assert_eq!(display_texts(&table), vec!["7.26".to_string()]);
}

#[test]
fn unsupported_format_and_locks_leave_the_display_raw_or_formatted_as_appropriate() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1);
    text_edit(&mut app, &mut session, 1, 1, "50");
    table_command(
        &mut app,
        &mut session,
        format_payload(
            address(1, 1),
            TableDataFormatCommand {
                data_type: Some(TableCellDataType::Percentage),
                unit_type: Some(TableUnitType::Percentage),
                format_string: Some(String::new()),
            },
        ),
    )
    .expect("Percentage format is stored verbatim");
    let table = stored_table_of(&app, id);
    assert_eq!(table.cell(0, 0).expect("cell").text, "50");
    assert_eq!(
        table.cell(0, 0).expect("cell").format.data_type,
        "Percentage"
    );
    assert_eq!(
        display_texts(&table),
        vec!["50".to_string()],
        "an unsupported data type keeps the raw text"
    );
    let fallbacks = table.cell_format_fallbacks();
    assert_eq!(fallbacks.len(), 1, "{fallbacks:?}");
    assert_eq!(
        fallbacks[0].error.reason,
        cad_domain::TableFormatReason::UnsupportedDataType
    );

    // A lock is edit policy only: it changes neither the stored value nor the
    // display.
    let before = display_texts(&table);
    lock(
        &mut app,
        &mut session,
        address(1, 1),
        true,
        TableCellLockScope::All,
    )
    .expect("LOCK ALL writes");
    let table = stored_table_of(&app, id);
    assert_eq!(
        table.cell(0, 0).expect("cell").state,
        TableCellState::CONTENT_LOCKED.union(TableCellState::FORMAT_LOCKED)
    );
    assert_eq!(table.cell(0, 0).expect("cell").text, "50");
    assert_eq!(display_texts(&table), before);
}
