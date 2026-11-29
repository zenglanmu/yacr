#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(History::undo_depth)
        .unwrap_or(0)
}
pub(crate) fn create_payload(
    rows: u32,
    cols: u32,
    col_width: f64,
    row_height: f64,
    origin: Point3,
) -> CommandPayload {
    CommandPayload::TableCreate(Box::new(TableCreateCommand {
        rows,
        cols,
        col_width,
        row_height,
        origin,
    }))
}
pub(crate) fn edit_payload(row: u32, col: u32, text: &str) -> CommandPayload {
    CommandPayload::TableEdit(Box::new(TableEditCommand {
        row,
        col,
        text: text.into(),
    }))
}
pub(crate) fn create_table(
    app: &mut Application,
    session: &mut SessionState,
    rows: u32,
    cols: u32,
    col_width: f64,
    row_height: f64,
    origin: Point3,
) -> EntityId {
    let outcome = execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::TableCreate),
        create_payload(rows, cols, col_width, row_height, origin),
    )
    .expect("TABLE creates one table");
    assert_eq!(outcome.objects.len(), 1);
    EntityId(outcome.objects[0].0)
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
/// Everything a refusal must leave untouched.
pub(crate) fn assert_no_write(app: &Application, before_revision: Revision, before_undo: usize) {
    assert_eq!(
        revision(app),
        before_revision,
        "a refusal bumps no revision"
    );
    assert_eq!(undo_depth(app), before_undo, "a refusal records no undo");
}
#[test]
pub(crate) fn table_create_builds_the_exact_grid_in_one_undo_step() {
    let (mut app, mut session) = application_with_document();
    session.active_layer = LayerId(3);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableCreate),
        create_payload(3, 2, 5.0, 2.0, p3(10.0, 20.0, 0.0)),
    )
    .expect("TABLE creates one table");
    assert_eq!(outcome.objects.len(), 1, "one table entity");
    let changes = outcome.changes.as_ref().expect("change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1, "exactly one revision bump");
    assert_eq!(changes.changes.len(), 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    let id = EntityId(outcome.objects[0].0);
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .cloned()
        .expect("the stored table");
    assert_eq!(entity.layer, LayerId(3), "created on the active layer");
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.object.type_key, "AcDbTable");
    let table = stored_table_of(&app, id);
    assert_eq!(table.rows().len(), 3);
    assert_eq!(table.columns().len(), 2);
    for column in table.columns() {
        assert!((column.width - 5.0).abs() < 1e-9, "{column:?}");
    }
    for row in table.rows() {
        assert!((row.height - 2.0).abs() < 1e-9, "{row:?}");
    }
    let frame = table.frame();
    assert_eq!(frame.origin, p3(10.0, 20.0, 0.0));
    assert_eq!(frame.horizontal, p3(1.0, 0.0, 0.0));
    assert_eq!(frame.normal, p3(0.0, 0.0, 1.0));
    assert_eq!(table.style_name(), "Standard");
    assert!(table.texts().is_empty(), "every cell starts empty");
    for row in 0..3 {
        for col in 0..2 {
            let cell = table.cell(row, col).expect("the cell");
            assert_eq!(cell.text, "");
            assert_eq!(cell.text_height, cad_domain::DEFAULT_CELL_TEXT_HEIGHT);
            assert_eq!(cell.style_name, "Standard");
            assert_eq!(cell.merge_width, 1);
            assert_eq!(cell.merge_height, 1);
            assert_eq!(cell.borders.top, cad_domain::TableBorder::VISIBLE);
            assert_eq!(cell.borders.right, cad_domain::TableBorder::VISIBLE);
            assert_eq!(cell.borders.bottom, cad_domain::TableBorder::VISIBLE);
            assert_eq!(cell.borders.left, cad_domain::TableBorder::VISIBLE);
        }
    }
    assert!(
        !table.display().is_empty(),
        "the grid has a derived display"
    );

    let created = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "table.created")
        .expect("table.created");
    for needle in ["3", "2", "5", "2", "10", "20"] {
        assert!(created.message.contains(needle), "{}", created.message);
    }

    // UNDO removes the whole table; REDO restores the byte-identical row.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(id)
            .is_none(),
        "undo removes the table"
    );
    assert_eq!(undo_depth(&app), 0);
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(id)
            .unwrap(),
        &entity,
        "redo restores the exact entity"
    );
}
#[test]
pub(crate) fn dash_table_uses_the_dash_diagnostic_code() {
    let (mut app, mut session) = application_with_document();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DashTable),
        create_payload(1, 1, 2.5, 2.5, point(0.0, 0.0)),
    )
    .expect("-TABLE creates the same table");
    assert_eq!(outcome.objects.len(), 1);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "-table.created"),
        "{outcome:?}"
    );
}
#[test]
pub(crate) fn table_create_refusals_write_nothing() {
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let cases: [(CommandPayload, &str); 14] = [
        (
            create_payload(0, 2, 5.0, 2.0, point(0.0, 0.0)),
            "table.invalid_dimensions",
        ),
        (
            create_payload(3, 0, 5.0, 2.0, point(0.0, 0.0)),
            "table.invalid_dimensions",
        ),
        (
            create_payload(1001, 2, 5.0, 2.0, point(0.0, 0.0)),
            "table.create_too_large",
        ),
        (
            create_payload(2, 1001, 5.0, 2.0, point(0.0, 0.0)),
            "table.create_too_large",
        ),
        (
            create_payload(1000, 200, 5.0, 2.0, point(0.0, 0.0)),
            "table.create_too_large",
        ),
        (
            create_payload(3, 2, f64::NAN, 2.0, point(0.0, 0.0)),
            "table.invalid_size",
        ),
        (
            create_payload(3, 2, 0.0, 2.0, point(0.0, 0.0)),
            "table.invalid_size",
        ),
        (
            create_payload(3, 2, -5.0, 2.0, point(0.0, 0.0)),
            "table.invalid_size",
        ),
        (
            create_payload(3, 2, 5.0, f64::INFINITY, point(0.0, 0.0)),
            "table.invalid_size",
        ),
        (
            create_payload(3, 2, 5.0, f64::NAN, point(0.0, 0.0)),
            "table.invalid_size",
        ),
        (
            create_payload(3, 2, 5.0, -2.0, point(0.0, 0.0)),
            "table.invalid_size",
        ),
        (
            create_payload(3, 2, 5.0, 0.0, point(0.0, 0.0)),
            "table.invalid_size",
        ),
        (
            create_payload(3, 2, 5.0, 2.0, p3(f64::NAN, 0.0, 0.0)),
            "table.invalid_origin",
        ),
        (
            create_payload(3, 2, 5.0, 2.0, p3(0.0, f64::INFINITY, 0.0)),
            "table.invalid_origin",
        ),
    ];
    for (payload, code) in cases {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::TableCreate),
            payload,
        )
        .expect_err("the table must be refused");
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with(code)),
            "expected {code}, got {error:?}"
        );
        assert_no_write(&app, before_revision, before_undo);
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .model_space()
            .len(),
        0,
        "no table was inserted"
    );
}
#[test]
pub(crate) fn a_created_table_exports_and_reimports_with_the_same_sizes() {
    let (mut app, mut session) = application_with_document();
    create_table(&mut app, &mut session, 3, 2, 5.0, 2.0, p3(10.0, 20.0, 0.0));
    let (bytes, report) = export(&ExportRequest {
        database: &app.workspace.documents[&DocumentId(1)].drawing,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units: None,
    })
    .expect("the drawing exports");
    let text = std::str::from_utf8(&bytes).expect("ASCII DXF");
    assert!(
        text.lines().any(|line| line.trim() == "TABLE"),
        "a real TABLE record is written, not a flattened display: {report:?}"
    );
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.code == "export.converted.table"),
        "the table exporter owns the record (converted, with its named losses): {report:?}"
    );

    let request = ImportRequest {
        document: DocumentId(2),
        database: DatabaseId(2),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let imported = AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("the exported drawing re-imports");
    let reimported = imported
        .database
        .model_space()
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("the created table re-imports as a TABLE variant");
    assert_eq!(reimported.rows().len(), 3);
    assert_eq!(reimported.columns().len(), 2);
    for column in reimported.columns() {
        assert!((column.width - 5.0).abs() < 1e-9, "{column:?}");
    }
    for row in reimported.rows() {
        assert!((row.height - 2.0).abs() < 1e-9, "{row:?}");
    }
    let frame = reimported.frame();
    assert!((frame.origin.x - 10.0).abs() < 1e-9, "{frame:?}");
    assert!((frame.origin.y - 20.0).abs() < 1e-9, "{frame:?}");
}
