#![allow(unused_imports, unused_macros)]
use super::*;

/// Replacing only part of a `\S` stacked fraction is refused by name: the code
/// has no partial form, so the fraction would silently become plain text.
#[test]
pub(crate) fn find_refuses_a_partial_match_inside_a_stacked_fraction() {
    let (mut app, mut session) = find_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // `x\S1/2;y` draws `x1/2y`; the fraction's own text matches…
    let outcome = run(&mut app, &mut session, CommandId::FindReport, "1/2", None).unwrap();
    assert!(
        report_message(&outcome).contains("1 match(es)"),
        "{}",
        report_message(&outcome)
    );

    // …but replacing only its numerator would drop the `\S` structure.
    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "1",
        Some("10"),
    )
    .unwrap_err();
    match &error {
        CadError::Unsupported(message) => {
            assert!(
                message.starts_with("find.mtext_partial_code: "),
                "{message}"
            );
            assert!(message.contains("\\S1/2;"), "{message}");
            assert!(message.contains("stacked fraction"), "{message}");
            assert!(message.contains("bytes 1..7"), "{message}");
        }
        other => panic!("expected a named refusal, got {other:?}"),
    }
    // Nothing was written and no undo entry was recorded.
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(stored(&app, MTEXT_FRACTION), "x\\S1/2;y");

    // Replacing all of its drawn text is allowed: the user replaced everything
    // the code stood for, so it is stored as literal text.
    run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "1/2",
        Some("3/4"),
    )
    .unwrap();
    assert_eq!(stored(&app, MTEXT_FRACTION), "x3/4y");
    assert_eq!(shown(&app, MTEXT_FRACTION), "x3/4y");
}
/// `^I` draws four spaces and has no "tab plus content" form, so replacing only
/// some of them is refused by name; replacing all four is allowed.
#[test]
pub(crate) fn find_refuses_a_partial_match_inside_a_tab_code() {
    let (mut app, mut session) = find_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // `a^Ib` draws `a    b`; three of those four spaces are part of one token.
    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "   ",
        Some("--"),
    )
    .unwrap_err();
    match &error {
        CadError::Unsupported(message) => {
            assert!(
                message.starts_with("find.mtext_partial_code: "),
                "{message}"
            );
            assert!(message.contains("^I"), "{message}");
            assert!(message.contains("stored tab"), "{message}");
            assert!(message.contains("bytes 1..3"), "{message}");
        }
        other => panic!("expected a named refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(stored(&app, MTEXT_TAB), "a^Ib");

    // The whole tab's drawn text may be replaced.
    run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "    ",
        Some("|"),
    )
    .unwrap();
    assert_eq!(stored(&app, MTEXT_TAB), "a|b");
    assert_eq!(shown(&app, MTEXT_TAB), "a|b");
}
/// A replacement the control-content grammar would draw differently is refused
/// by name rather than stored as text that draws something else.
#[test]
pub(crate) fn find_refuses_a_replacement_that_the_markup_would_redraw() {
    let (mut app, mut session) = find_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // `%%d` inside a replacement would be drawn as `°`, not as typed.
    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "plain",
        Some("a%%db"),
    )
    .unwrap_err();
    match &error {
        CadError::InvalidInput(message) => {
            assert!(
                message.starts_with("find.mtext_replacement_not_literal: "),
                "{message}"
            );
        }
        other => panic!("expected a named refusal, got {other:?}"),
    }
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(stored(&app, MTEXT_BOLD), "{\\fArial|b1;Bold} plain");

    // The same rule protects an `AcDbText`.
    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "Cold",
        Some("a^Ib"),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("find.mtext_replacement_not_literal")),
        "{error:?}"
    );
    assert_eq!(stored(&app, TEXT_RAW), "Cold text");
}

// ---------------------------------------------------------------------------
// Whole-drawing traversal: paper-space layouts, table cells, block definitions.
// ---------------------------------------------------------------------------
pub(crate) const MODEL_TEXT: EntityId = EntityId(31);
pub(crate) const DETAIL_TEXT: EntityId = EntityId(32);
pub(crate) const NOTES_MTEXT: EntityId = EntityId(33);
pub(crate) const SHEET_FRACTION: EntityId = EntityId(34);
pub(crate) const TABLE: EntityId = EntityId(35);
pub(crate) const BLOCK_MEMBER: EntityId = EntityId(41);
pub(crate) const BLOCK_INSERT: EntityId = EntityId(42);
/// An application whose drawing is built by `build` on layer `0`.
pub(crate) fn app_with(
    build: impl FnOnce(&mut DrawingDatabaseBuilder),
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    build(&mut b);
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}
pub(crate) fn layout(id: LayoutId, name: &str) -> Layout {
    Layout {
        id,
        name: name.into(),
        viewports: Vec::new(),
    }
}
pub(crate) fn entity_in_space(
    id: EntityId,
    type_key: &str,
    geometry: SemanticGeometry,
    space: SpaceId,
) -> DbEntity {
    let mut built = entity(id, type_key, geometry);
    built.space = space;
    built
}
/// One model-space TEXT and one paper-space TEXT on layout `Details`.
pub(crate) fn layout_app() -> (Application, SessionState) {
    app_with(|b| {
        b.insert_layout(layout(LayoutId(1), "Details")).unwrap();
        b.insert_entity(entity(MODEL_TEXT, "AcDbText", text("Model text", 0.0)))
            .unwrap();
        b.insert_entity(entity_in_space(
            DETAIL_TEXT,
            "AcDbText",
            text("Sheet title", 10.0),
            SpaceId::Paper(LayoutId(1)),
        ))
        .unwrap();
    })
}
/// The same needle in model space, layout `Details` (TEXT) and layout `Notes`
/// (MTEXT with a paragraph break).
pub(crate) fn multi_space_app() -> (Application, SessionState) {
    app_with(|b| {
        b.insert_layout(layout(LayoutId(1), "Details")).unwrap();
        b.insert_layout(layout(LayoutId(2), "Notes")).unwrap();
        b.insert_entity(entity(MODEL_TEXT, "AcDbText", text("alpha one", 0.0)))
            .unwrap();
        b.insert_entity(entity_in_space(
            DETAIL_TEXT,
            "AcDbText",
            text("alpha two", 0.0),
            SpaceId::Paper(LayoutId(1)),
        ))
        .unwrap();
        b.insert_entity(entity_in_space(
            NOTES_MTEXT,
            "AcDbMText",
            text("alpha \\Pthree", 0.0),
            SpaceId::Paper(LayoutId(2)),
        ))
        .unwrap();
    })
}
/// A model-space TEXT that would be replaced, and a layout MTEXT whose `\S`
/// fraction must refuse the same needle — so a refusal is proven to write
/// nothing in the space that was planned first.
pub(crate) fn refusal_app() -> (Application, SessionState) {
    app_with(|b| {
        b.insert_layout(layout(LayoutId(1), "Details")).unwrap();
        b.insert_entity(entity(MODEL_TEXT, "AcDbText", text("1st model", 0.0)))
            .unwrap();
        b.insert_entity(entity_in_space(
            SHEET_FRACTION,
            "AcDbMText",
            text("x\\S1/2;y", 0.0),
            SpaceId::Paper(LayoutId(1)),
        ))
        .unwrap();
    })
}
pub(crate) fn cell(text: &str) -> TableCellGeometry {
    TableCellGeometry {
        text: text.to_string(),
        text_height: 2.5,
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
/// A 1×1 table whose cell stores `20%%d hot` (drawn `20° hot`).
pub(crate) fn table_app() -> (Application, SessionState) {
    app_with(|b| {
        let geometry = TableGeometry::new(TableParts {
            frame: TableFrame::default(),
            columns: vec![TableColumnGeometry {
                width: 6.0,
                name: "A".into(),
            }],
            rows: vec![TableRowGeometry {
                height: 3.0,
                cells: vec![cell("20%%d hot")],
            }],
            style_name: "Standard".into(),
            name: "Data".into(),
            description: String::new(),
        })
        .expect("valid table");
        b.insert_entity(entity(
            TABLE,
            "AcDbTable",
            SemanticGeometry::Table(Box::new(geometry)),
        ))
        .unwrap();
    })
}
pub(crate) fn stored_cell(app: &Application, id: EntityId, row: usize, column: usize) -> String {
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("entity exists")
        .geometry
    {
        SemanticGeometry::Table(table) => table
            .cell(row, column)
            .map(|cell| cell.text.clone())
            .expect("cell exists"),
        other => panic!("expected a table, got {other:?}"),
    }
}
/// Named block `Frame` with one TEXT member, inserted once in model space.
pub(crate) fn block_app() -> (Application, SessionState) {
    app_with(|b| {
        b.insert_block(BlockDefinition {
            id: BlockId(7),
            entities: vec![BLOCK_MEMBER],
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(BlockId(7), "Frame", point(0.0, 0.0))
            .unwrap();
        b.insert_entity(entity_in_space(
            BLOCK_MEMBER,
            "AcDbText",
            text("frame label", 0.0),
            SpaceId::Block(BlockId(7)),
        ))
        .unwrap();
        b.insert_entity(entity(
            BLOCK_INSERT,
            "AcDbInsert",
            SemanticGeometry::Insert {
                block: BlockId(7),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();
    })
}
/// A layout's text is found and replaced, the report names the layout, and model
/// space is untouched.
#[test]
pub(crate) fn find_finds_and_replaces_a_layout_text_and_names_the_layout() {
    let (mut app, mut session) = layout_app();
    let outcome = run(&mut app, &mut session, CommandId::FindReport, "Sheet", None).unwrap();
    let message = report_message(&outcome);
    assert!(message.contains("1 match(es)"), "{message}");
    assert!(
        message.contains("layout 'Details': 1 match(es)"),
        "{message}"
    );
    assert!(
        !message.contains("model space"),
        "the report must not claim a model-space hit: {message}"
    );

    let undo_before = undo_depth(&app);
    run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "Sheet",
        Some("Page"),
    )
    .unwrap();
    assert_eq!(stored(&app, DETAIL_TEXT), "Page title");
    assert_eq!(
        stored(&app, MODEL_TEXT),
        "Model text",
        "model space untouched"
    );
    assert_eq!(undo_depth(&app), undo_before + 1);

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(stored(&app, DETAIL_TEXT), "Sheet title");
}
