#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(History::undo_depth)
        .unwrap_or(0)
}
pub(crate) fn create_table(
    app: &mut Application,
    session: &mut SessionState,
    rows: u32,
    cols: u32,
) -> EntityId {
    let outcome = execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::TableCreate),
        CommandPayload::TableCreate(Box::new(TableCreateCommand {
            rows,
            cols,
            col_width: 4.0,
            row_height: 3.0,
            origin: p3(0.0, 0.0, 0.0),
        })),
    )
    .expect("TABLE creates one table");
    let id = EntityId(outcome.objects[0].0);
    session.selection.replace([ref_of(id.0)]);
    id
}
pub(crate) fn stored_table_of(app: &Application, id: EntityId) -> TableGeometry {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("the table entity");
    match &entity.geometry {
        SemanticGeometry::Table(table) => table.as_ref().clone(),
        other => panic!("expected a table, got {other:?}"),
    }
}
pub(crate) fn assert_no_write(app: &Application, before_revision: Revision, before_undo: usize) {
    assert_eq!(
        revision(app),
        before_revision,
        "a refusal bumps no revision"
    );
    assert_eq!(undo_depth(app), before_undo, "a refusal records no undo");
}
pub(crate) fn address(row: u32, col: u32) -> TableCellAddress {
    TableCellAddress { row, col }
}
#[test]
pub(crate) fn tabledit_merge_is_one_undo_step_and_unmerge_reverses_it() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 2, 2);
    let before = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::Table(Box::new(TablePayload::Merge {
            anchor: address(1, 1),
            height: 1,
            width: 2,
        })),
    )
    .expect("MERGE writes");
    assert_eq!(
        outcome.changes.as_ref().expect("change set").after.0,
        before.0 + 1
    );
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tabledit.merge"));
    let merged = stored_table_of(&app, id);
    assert_eq!(merged.cell(0, 0).unwrap().merge_width, 2);
    assert!(merged.is_cell_covered(0, 1));

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::Table(Box::new(TablePayload::Unmerge {
            cell: address(1, 2),
        })),
    )
    .expect("UNMERGE of a covered address writes");
    assert_eq!(undo_depth(&app), undo_before + 2, "one more undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tabledit.merge"));
    assert_eq!(stored_table_of(&app, id).cell(0, 0).unwrap().merge_width, 1);
}
#[test]
pub(crate) fn a_merge_refusal_writes_nothing() {
    let (mut app, mut session) = application_with_document();
    let _id = create_table(&mut app, &mut session, 2, 2);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    // Outside the 1-based address space.
    for anchor in [address(0, 1), address(1, 0), address(3, 1)] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::TableEdit),
            CommandPayload::Table(Box::new(TablePayload::Merge {
                anchor,
                height: 1,
                width: 1,
            })),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.out_of_range")),
            "{anchor:?}: {error:?}"
        );
        assert_no_write(&app, before_revision, before_undo);
    }

    // A span that reaches past the grid, and a zero span.
    for (height, width, code) in [
        (3u32, 1u32, "table.merge_out_of_grid"),
        (0, 1, "table.merge_span"),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::TableEdit),
            CommandPayload::Table(Box::new(TablePayload::Merge {
                anchor: address(1, 1),
                height,
                width,
            })),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(code)),
            "{error:?}"
        );
        assert_no_write(&app, before_revision, before_undo);
    }

    // Unmerging a cell that is not merged.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::Table(Box::new(TablePayload::Unmerge {
            cell: address(1, 1),
        })),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("table.not_merged")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}
#[test]
pub(crate) fn tabledit_style_assigns_the_snapshot_through_the_same_write() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1);
    let undo_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        CommandPayload::Table(Box::new(TablePayload::Style(Box::new(TableStyleCommand {
            name: Some("Report".into()),
            ..TableStyleCommand::default()
        })))),
    )
    .expect("TABLEDIT STYLE writes");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "tablestyle.applied"));
    assert_eq!(stored_table_of(&app, id).style_name(), "Report");
}
#[test]
pub(crate) fn a_table_edit_payload_on_the_wrong_command_is_refused() {
    let (mut app, mut session) = application_with_document();
    let _id = create_table(&mut app, &mut session, 2, 2);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MatchCell),
        CommandPayload::Table(Box::new(TablePayload::Merge {
            anchor: address(1, 1),
            height: 1,
            width: 1,
        })),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("matchcell.payload")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}
/// A 2x2 table whose (0, 0) cell carries its own explicit style: taller text, the
/// `Title` text style and a hidden top border. The other cells inherit the
/// `Standard` style, so a style copy has something real to move.
pub(crate) fn table_with_explicit_cell_app() -> (Application, SessionState) {
    let mut source = cell_parts();
    source.rows[0].cells[0].text = "source".into();
    source.rows[0].cells[0].text_height = 5.0;
    source.rows[0].cells[0].style_name = "Title".into();
    source.rows[0].cells[0].borders.top = cad_domain::TableBorder::HIDDEN;
    source.rows[0].cells[0].alignment = cad_domain::TableCellAlignment::from_dxf_code(3); // TR
    source.rows[0].cells[0].rotation = 0.25;
    source.rows[0].cells[0].text_color = Some([255, 0, 0]);
    source.rows[0].cells[0].fill_color = Some([255, 255, 0]);
    source.rows[0].cells[0].borders.left.color = Some([0, 0, 255]);
    source.rows[0].cells[0].borders.left.lineweight_hundredths = Some(50);
    let geometry = TableGeometry::new(source).expect("valid table");

    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(1, SemanticGeometry::Table(Box::new(geometry)), 0))
        .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([11u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    session.selection.replace([ref_of(1)]);
    (app, session)
}
pub(crate) fn cell_parts() -> TableParts {
    TableParts {
        frame: TableFrame::default(),
        columns: vec![
            TableColumnGeometry {
                width: 4.0,
                name: String::new(),
            },
            TableColumnGeometry {
                width: 4.0,
                name: String::new(),
            },
        ],
        rows: vec![
            TableRowGeometry {
                height: 3.0,
                cells: vec![plain_cell(), plain_cell()],
            },
            TableRowGeometry {
                height: 3.0,
                cells: vec![plain_cell(), plain_cell()],
            },
        ],
        style_name: "Standard".into(),
        name: String::new(),
        description: String::new(),
    }
}
pub(crate) fn plain_cell() -> TableCellGeometry {
    TableCellGeometry {
        text: String::new(),
        text_height: cad_domain::DEFAULT_CELL_TEXT_HEIGHT,
        style_name: "Standard".into(),
        style: StyleId(0),
        font: None,
        alignment: cad_domain::TableCellAlignment::DEFAULT,
        rotation: 0.0,
        merge_width: 1,
        merge_height: 1,
        borders: TableCellBorders::default(),
        text_color: None,
        fill_color: None,
        format: cad_domain::TableCellFormat::default(),
        state: cad_domain::TableCellState::NONE,
    }
}
#[test]
pub(crate) fn matchcell_copies_the_source_cell_style_to_every_target_in_one_step() {
    let (mut app, mut session) = table_with_explicit_cell_app();
    let undo_before = undo_depth(&app);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MatchCell),
        CommandPayload::Table(Box::new(TablePayload::MatchCell {
            source: address(1, 1),
            targets: vec![address(2, 2), address(1, 2)],
        })),
    )
    .expect("MATCHCELL writes");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(
        outcome.changes.as_ref().expect("change set").after.0,
        before.0 + 1
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "matchcell.applied"));
    let table = stored_table_of(&app, EntityId(1));
    let source = table.cell(0, 0).expect("source").clone();
    for (row, column) in [(1, 1), (0, 1)] {
        let target = table.cell(row, column).expect("target");
        assert_eq!(target.text_height, source.text_height);
        assert_eq!(target.style_name, source.style_name);
        assert_eq!(target.style, source.style);
        assert_eq!(target.borders, source.borders);
        assert_eq!(target.alignment, source.alignment);
        assert_eq!(target.text_color, source.text_color);
        assert_eq!(target.fill_color, source.fill_color);
        assert_eq!(target.rotation, source.rotation);
        // A format copy never moves text.
        assert_eq!(target.text, "");
    }
    assert_eq!(table.cell(0, 0).unwrap().text, "source");
}
#[test]
pub(crate) fn matchcell_refuses_a_missing_target_or_an_out_of_range_cell() {
    let (mut app, mut session) = table_with_explicit_cell_app();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MatchCell),
        CommandPayload::Table(Box::new(TablePayload::MatchCell {
            source: address(1, 1),
            targets: Vec::new(),
        })),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("matchcell.no_targets")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::MatchCell),
        CommandPayload::Table(Box::new(TablePayload::MatchCell {
            source: address(1, 1),
            targets: vec![address(3, 1)],
        })),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("matchcell.out_of_range")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}

/// A 2x2 table whose style carries a different colour, lineweight and
/// double-line spacing on every border edge, so a `BORDER ALL …` write has to
/// keep each edge's own appearance instead of copying the top edge.
pub(crate) fn table_with_divergent_style_app() -> (Application, SessionState) {
    let style = cad_domain::TableStyleValues {
        borders: TableCellBorders {
            top: cad_domain::TableBorder {
                visible: true,
                double_spacing: 0.25,
                color: Some([255, 0, 0]),
                lineweight_hundredths: Some(25),
            },
            right: cad_domain::TableBorder {
                visible: true,
                double_spacing: 0.0,
                color: Some([0, 255, 0]),
                lineweight_hundredths: Some(50),
            },
            bottom: cad_domain::TableBorder {
                visible: true,
                double_spacing: 0.1,
                color: Some([0, 0, 255]),
                lineweight_hundredths: Some(70),
            },
            left: cad_domain::TableBorder {
                visible: true,
                double_spacing: 0.0,
                color: Some([255, 255, 0]),
                lineweight_hundredths: Some(25),
            },
        },
        ..cad_domain::TableStyleValues::standard()
    };
    let geometry = TableGeometry::from_import_with_style(cell_parts(), style);

    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(1, SemanticGeometry::Table(Box::new(geometry)), 0))
        .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([11u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    session.selection.replace([ref_of(1)]);
    (app, session)
}

#[test]
pub(crate) fn a_tablestyle_border_state_write_keeps_each_edges_own_appearance() {
    let (mut app, mut session) = table_with_divergent_style_app();
    let id = EntityId(1);
    let before = revision(&app);
    let undo_before = undo_depth(&app);

    // Hide every edge; each edge keeps its own colour, lineweight and spacing.
    let command = TableStyleCommand {
        rows: vec![TableRowStyleCommand {
            scope: Some(TableStyleRowScope::One(TableRowKind::Data)),
            borders: vec![(TableStyleEdge::All, false, None)],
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
    .expect("BORDER ALL OFF writes");
    assert!(revision(&app).0 > before.0, "the write bumps the revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    let hidden = stored_table_of(&app, id).style().borders;
    for (edge, border) in [
        ("top", hidden.top),
        ("right", hidden.right),
        ("bottom", hidden.bottom),
        ("left", hidden.left),
    ] {
        assert!(!border.visible, "{edge} is hidden");
    }
    assert_eq!(hidden.top.color, Some([255, 0, 0]));
    assert_eq!(hidden.top.lineweight_hundredths, Some(25));
    assert!(
        (hidden.top.double_spacing - 0.25).abs() < 1e-9,
        "OFF keeps top spacing"
    );
    assert_eq!(hidden.right.color, Some([0, 255, 0]));
    assert_eq!(hidden.right.lineweight_hundredths, Some(50));
    assert_eq!(hidden.bottom.color, Some([0, 0, 255]));
    assert_eq!(hidden.bottom.lineweight_hundredths, Some(70));
    assert!(
        (hidden.bottom.double_spacing - 0.1).abs() < 1e-9,
        "OFF keeps bottom spacing"
    );
    assert_eq!(hidden.left.color, Some([255, 255, 0]));
    assert_eq!(hidden.left.lineweight_hundredths, Some(25));

    // Show every edge again: `BORDER ALL ON` keeps each edge's own appearance
    // and spacing instead of copying the top edge onto all four.
    let command = TableStyleCommand {
        rows: vec![TableRowStyleCommand {
            scope: Some(TableStyleRowScope::One(TableRowKind::Data)),
            borders: vec![(TableStyleEdge::All, true, None)],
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
    .expect("BORDER ALL ON writes");
    assert_eq!(undo_depth(&app), undo_before + 2, "one more undo step");
    let shown = stored_table_of(&app, id).style().borders;
    for (edge, border) in [
        ("top", shown.top),
        ("right", shown.right),
        ("bottom", shown.bottom),
        ("left", shown.left),
    ] {
        assert!(border.visible, "{edge} is shown");
    }
    assert_eq!(shown.top.color, Some([255, 0, 0]));
    assert_eq!(shown.top.lineweight_hundredths, Some(25));
    assert!(
        (shown.top.double_spacing - 0.25).abs() < 1e-9,
        "ON keeps top spacing"
    );
    assert_eq!(shown.right.color, Some([0, 255, 0]));
    assert_eq!(shown.right.lineweight_hundredths, Some(50));
    assert_eq!(shown.bottom.color, Some([0, 0, 255]));
    assert_eq!(shown.bottom.lineweight_hundredths, Some(70));
    assert!(
        (shown.bottom.double_spacing - 0.1).abs() < 1e-9,
        "ON keeps bottom spacing"
    );
    assert_eq!(shown.left.color, Some([255, 255, 0]));
    assert_eq!(shown.left.lineweight_hundredths, Some(25));
    // The write keeps the table's derived display: the border re-resolution
    // still renders (a style write must not drop the table geometry).
    let table = stored_table_of(&app, id);
    assert!(
        table.display().iter().count() > 0,
        "the table still derives a display after the border-state write"
    );
}
