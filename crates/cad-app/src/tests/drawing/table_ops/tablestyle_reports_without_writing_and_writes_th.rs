#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn tablestyle_reports_without_writing_and_writes_the_style_once() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 2, 2);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    // The bare command is the read-only report.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::None,
    )
    .expect("report");
    assert!(outcome.changes.is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tablestyle.report"));
    assert_no_write(&app, before_revision, before_undo);

    // The write assigns a named snapshot and re-resolves the inheriting cells.
    let command = TableStyleCommand {
        name: Some("Report".into()),
        horizontal_margin: Some(0.2),
        rows: vec![TableRowStyleCommand {
            text_height: Some(4.5),
            text_style_name: Some("Standard".into()),
            borders: vec![(TableStyleEdge::Bottom, false, None)],
            ..TableRowStyleCommand::default()
        }],
        ..TableStyleCommand::default()
    };
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::new(command)))),
    )
    .expect("TABLESTYLE writes");
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tablestyle.applied"));
    let table = stored_table_of(&app, id);
    assert_eq!(table.style_name(), "Report");
    assert!((table.style().text_height - 4.5).abs() < 1e-9);
    assert!((table.style().horizontal_margin - 0.2).abs() < 1e-9);
    assert_eq!(
        table.style().borders.bottom,
        cad_domain::TableBorder::HIDDEN
    );
    // Every cell inherited the old standard values, so every cell follows.
    for row in 0..2 {
        for column in 0..2 {
            let cell = table.cell(row, column).expect("cell");
            assert!((cell.text_height - 4.5).abs() < 1e-9, "({row}, {column})");
            assert_eq!(cell.borders.bottom, cad_domain::TableBorder::HIDDEN);
        }
    }
}
#[test]
pub(crate) fn a_tablestyle_refusal_writes_nothing() {
    let (mut app, mut session) = application_with_document();
    let _id = create_table(&mut app, &mut session, 2, 2);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    // No field to write.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::default()))),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tablestyle.empty")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);

    // A non-positive height and a negative margin.
    for command in [
        TableStyleCommand {
            rows: vec![TableRowStyleCommand {
                text_height: Some(0.0),
                ..TableRowStyleCommand::default()
            }],
            ..TableStyleCommand::default()
        },
        TableStyleCommand {
            horizontal_margin: Some(-0.5),
            ..TableStyleCommand::default()
        },
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::TableStyleList),
            CommandPayload::Table(Box::new(TablePayload::Style(Box::new(command)))),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with("tablestyle.invalid")),
            "{error:?}"
        );
        assert_no_write(&app, before_revision, before_undo);
    }

    // A style that is already exactly the table's own.
    let current = stored_table_of(&app, _id).style().clone();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::new(TableStyleCommand {
            name: Some(current.name.clone()),
            ..TableStyleCommand::default()
        })))),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tablestyle.unchanged")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}
#[test]
pub(crate) fn the_post_creation_table_commands_need_one_selected_table() {
    let (mut app, mut session) = application_with_document();
    let _id = create_table(&mut app, &mut session, 2, 2);
    session.selection.clear();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    for (ext, payload, code) in [
        (
            ExtendedCommandId::TableEdit,
            TablePayload::Merge {
                anchor: address(1, 1),
                height: 1,
                width: 2,
            },
            "tabledit.no_selection",
        ),
        (
            ExtendedCommandId::MatchCell,
            TablePayload::MatchCell {
                source: address(1, 1),
                targets: vec![address(2, 2)],
            },
            "matchcell.no_selection",
        ),
        (
            ExtendedCommandId::TableStyleList,
            TablePayload::Style(Box::new(TableStyleCommand {
                rows: vec![TableRowStyleCommand {
                    text_height: Some(4.0),
                    ..TableRowStyleCommand::default()
                }],
                ..TableStyleCommand::default()
            })),
            "tablestyle.no_selection",
        ),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ext),
            CommandPayload::Table(Box::new(payload)),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(code)),
            "{code}: {error:?}"
        );
        assert_no_write(&app, before_revision, before_undo);
    }
}
#[test]
pub(crate) fn tabledit_format_sets_alignment_and_rotation_in_one_undo_step() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 2, 2);
    let undo_before = undo_depth(&app);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::Table(Box::new(TablePayload::Format {
            cell: address(1, 2),
            alignment: Some(cad_domain::TableCellAlignment::from_dxf_code(7)), // BL
            rotation: Some(0.5),
            color: None,
            fill: None,
            lineweight: None,
            border_color: None,
            border: None,
            margin: None,
            data_format: None,
        })),
    )
    .expect("TABLEDIT FORMAT writes");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(
        outcome.changes.as_ref().expect("change set").after.0,
        before.0 + 1
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tabledit.format"));
    let cell = stored_table_of(&app, id).cell(0, 1).cloned().expect("cell");
    assert_eq!(cell.alignment.dxf_code(), 7);
    assert_eq!(cell.rotation, 0.5);
    // The neighbour is untouched.
    let neighbour = stored_table_of(&app, id).cell(0, 0).cloned().expect("cell");
    assert_eq!(neighbour.alignment, cad_domain::TableCellAlignment::DEFAULT);
    assert_eq!(neighbour.rotation, 0.0);

    // `ALIGN` and `ROTATION` alone each write their own field only.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::Table(Box::new(TablePayload::Format {
            cell: address(1, 2),
            alignment: None,
            rotation: Some(0.75),
            color: None,
            fill: None,
            lineweight: None,
            border_color: None,
            border: None,
            margin: None,
            data_format: None,
        })),
    )
    .expect("a rotation-only write");
    let cell = stored_table_of(&app, id).cell(0, 1).cloned().expect("cell");
    assert_eq!(cell.alignment.dxf_code(), 7, "the alignment is kept");
    assert_eq!(cell.rotation, 0.75);
    assert_eq!(undo_depth(&app), undo_before + 2, "one step per write");
}
#[test]
pub(crate) fn a_tabledit_format_refusal_writes_nothing() {
    let (mut app, mut session) = application_with_document();
    let _id = create_table(&mut app, &mut session, 2, 2);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    for (payload, code) in [
        (
            TablePayload::Format {
                cell: address(1, 1),
                alignment: None,
                rotation: None,
                color: None,
                fill: None,
                lineweight: None,
                border_color: None,
                border: None,
                margin: None,
                data_format: None,
            },
            "tabledit.format_empty",
        ),
        (
            TablePayload::Format {
                cell: address(3, 1),
                alignment: Some(cad_domain::TableCellAlignment::DEFAULT),
                rotation: None,
                color: None,
                fill: None,
                lineweight: None,
                border_color: None,
                border: None,
                margin: None,
                data_format: None,
            },
            "tabledit.out_of_range",
        ),
        (
            TablePayload::Format {
                cell: address(1, 1),
                alignment: Some(cad_domain::TableCellAlignment::DEFAULT),
                rotation: Some(0.0),
                color: None,
                fill: None,
                lineweight: None,
                border_color: None,
                border: None,
                margin: None,
                data_format: None,
            },
            "tabledit.unchanged",
        ),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::TableEdit),
            CommandPayload::Table(Box::new(payload)),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(code)),
            "{code}: {error:?}"
        );
        assert_no_write(&app, before_revision, before_undo);
    }
}
#[test]
pub(crate) fn a_tablestyle_row_scope_writes_only_that_row_value_set() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 3, 1);
    let undo_before = undo_depth(&app);
    let command = TableStyleCommand {
        rows: vec![TableRowStyleCommand {
            scope: Some(TableStyleRowScope::One(TableRowKind::Title)),
            text_height: Some(6.0),
            alignment: Some(cad_domain::TableCellAlignment::from_dxf_code(2)), // TC
            ..TableRowStyleCommand::default()
        }],
        ..TableStyleCommand::default()
    };
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::new(command)))),
    )
    .expect("a row-scoped TABLESTYLE write");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let table = stored_table_of(&app, id);
    let style = table.style();
    assert_eq!(style.row_style(TableRowKind::Title).text_height, 6.0);
    assert_eq!(
        style.data_row().text_height,
        cad_domain::DEFAULT_CELL_TEXT_HEIGHT,
        "the data row is untouched"
    );
    // Row 0 is the title row, so only its cells re-resolve.
    assert_eq!(table.cell(0, 0).unwrap().text_height, 6.0);
    assert_eq!(
        table.cell(0, 0).unwrap().alignment.dxf_code(),
        2,
        "the title row's alignment reached its cells"
    );
    assert_eq!(
        table.cell(1, 0).unwrap().text_height,
        cad_domain::DEFAULT_CELL_TEXT_HEIGHT
    );
    assert_eq!(
        table.cell(1, 0).unwrap().alignment,
        cad_domain::TableCellAlignment::DEFAULT
    );
}


#[test]
pub(crate) fn tablestyle_direction_and_row_format_are_applied_and_inherited() {
    use cad_domain::{TableDirection, TableRowKind};
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 2, 1);

    // The bare report names the direction.
    let report = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::None,
    )
    .expect("report");
    let message = report
        .diagnostics
        .iter()
        .find(|row| row.code == "tablestyle.report")
        .expect("report row")
        .message
        .clone();
    assert!(message.contains("direction down"), "{message}");

    let format = cad_domain::TableCellFormat::new("Decimal Number", "Unitless", "%lu2%pr2");
    let command = TableStyleCommand {
        direction: Some(TableDirection::Up),
        rows: vec![TableRowStyleCommand {
            scope: Some(TableStyleRowScope::One(TableRowKind::Data)),
            format: Some(format.clone()),
            ..TableRowStyleCommand::default()
        }],
        ..TableStyleCommand::default()
    };
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableStyleList),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::new(command)))),
    )
    .expect("TABLESTYLE writes direction and row format");
    let table = stored_table_of(&app, id);
    assert_eq!(table.style().direction, TableDirection::Up);
    assert_eq!(table.style().data_row_format, format);
    // Every cell inherited the old default format, so every cell follows.
    for row in 0..2 {
        assert_eq!(table.cell(row, 0).expect("cell").format, format);
    }
}
