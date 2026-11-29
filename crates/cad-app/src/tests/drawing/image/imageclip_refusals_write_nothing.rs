#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn imageclip_refusals_write_nothing() {
    let (mut app, mut session) = image_app(AppMode::Work);
    let first = attach_default(&mut app, &mut session, "a.png", [10.0, 10.0], 1.0);
    let second = attach_default(&mut app, &mut session, "b.png", [10.0, 10.0], 1.0);
    let before = revision(&app);
    let depth = undo_depth(&app);

    // No selection.
    session.selection.clear();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 5.0, 5.0])),
    )
    .expect_err("no selection is refused");
    assert!(
        matches!(&error, CadError::InvalidInput(message)
            if message.starts_with("imageclip.no_selection")),
        "{error:?}"
    );

    // Two selected images.
    session
        .selection
        .replace([ref_of(first.0), ref_of(second.0)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 5.0, 5.0])),
    )
    .expect_err("two selected images are refused");
    assert!(
        matches!(&error, CadError::InvalidInput(message)
            if message.starts_with("imageclip.multiple")),
        "{error:?}"
    );

    assert_eq!(revision(&app), before, "no selection/multiple writes");
    assert_eq!(undo_depth(&app), depth, "no undo step is recorded");

    // One selected non-image: insert a LINE through the real create funnel and
    // select it.
    let line = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 0.0)]),
    )
    .unwrap();
    let line_id = EntityId(line.objects[0].0);
    session.selection.replace([ref_of(line_id.0)]);
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 5.0, 5.0])),
    )
    .expect_err("a non-image is refused");
    assert!(
        matches!(&error, CadError::InvalidInput(message)
            if message.starts_with("imageclip.not_image")),
        "{error:?}"
    );

    // Inverted / degenerate rectangles on a valid selected image.
    session.selection.replace([ref_of(first.0)]);
    for rect in [
        [10.0, 0.0, 0.0, 10.0],
        [5.0, 0.0, 5.0, 10.0],
        [0.0, 5.0, 10.0, 5.0],
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::ImageClip),
            clip_payload(Some(rect)),
        )
        .expect_err("an invalid rectangle is refused");
        assert!(
            matches!(&error, CadError::InvalidInput(message)
                if message.starts_with("imageclip.invalid_rect")),
            "{error:?}"
        );
    }

    assert_eq!(revision(&app), before, "no refusal writes");
    assert_eq!(undo_depth(&app), depth, "no undo step is recorded");
}
#[test]
pub(crate) fn image_report_lists_model_and_paper_images_and_writes_nothing() {
    // One model-space image through the real command, one paper-space image in
    // the fixture, so both spaces are covered.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(90),
            type_key: "AcDbRasterImage".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(90),
        layer: LayerId(0),
        space: SpaceId::Paper(LayoutId(1)),
        geometry: SemanticGeometry::Image {
            origin: p3(0.0, 0.0, 0.0),
            u: p3(1.0, 0.0, 0.0),
            v: p3(0.0, 1.0, 0.0),
            pixels: [100.0, 50.0],
            file: Some("sheet.png".into()),
            clip: None,
            visible: false,
            adjust: ImageAdjust::default(),
        },
        draw_order: 0,
    })
    .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([78u8; 32]),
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
    session.active_layer = LayerId(0);
    let id = attach_default(&mut app, &mut session, "model.png", [640.0, 480.0], 0.5);
    session.selection.replace([ref_of(id.0)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ImageClip),
        clip_payload(Some([0.0, 0.0, 320.0, 240.0])),
    )
    .unwrap();

    // The report is Viewer-legal: switch mode and prove nothing moves.
    session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Image),
        CommandPayload::None,
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);

    let entries: Vec<&Diagnostic> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "image.entry")
        .collect();
    assert_eq!(entries.len(), 2, "one entry per stored image");
    let model_entry = entries
        .iter()
        .find(|entry| entry.message.contains("model.png"))
        .expect("the model-space image is listed");
    assert!(
        model_entry.message.contains("Model"),
        "{}",
        model_entry.message
    );
    assert!(
        model_entry.message.contains("pixels 640 x 480"),
        "{}",
        model_entry.message
    );
    assert!(
        model_entry.message.contains("visible true"),
        "{}",
        model_entry.message
    );
    assert!(
        model_entry.message.contains("2-vertex rectangle (inside)"),
        "{}",
        model_entry.message
    );
    let paper_entry = entries
        .iter()
        .find(|entry| entry.message.contains("sheet.png"))
        .expect("the paper-space image is listed");
    assert!(
        paper_entry.message.contains("Paper(1)"),
        "{}",
        paper_entry.message
    );
    assert!(
        paper_entry.message.contains("visible false"),
        "{}",
        paper_entry.message
    );
    assert!(
        paper_entry.message.contains("clip none"),
        "{}",
        paper_entry.message
    );
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "image.report")
        .expect("image.report");
    assert!(
        summary.message.contains("2 raster image(s)"),
        "{}",
        summary.message
    );

    // `-IMAGE` is the same report with the dash codes.
    let dash = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DashImage),
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        dash.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "-image.entry")
            .count(),
        2
    );
    assert!(dash
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "-image.report"));
}
#[test]
pub(crate) fn image_report_counts_images_inside_block_definitions() {
    // One image inside a block definition: the summary must add up
    // (model 0 + paper 0 + block 1 == 1), never silently skip Block.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(91),
            type_key: "AcDbRasterImage".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(91),
        layer: LayerId(0),
        space: SpaceId::Block(BlockId(4)),
        geometry: SemanticGeometry::Image {
            origin: p3(0.0, 0.0, 0.0),
            u: p3(1.0, 0.0, 0.0),
            v: p3(0.0, 1.0, 0.0),
            pixels: [8.0, 8.0],
            file: Some("block.png".into()),
            clip: None,
            visible: true,
            adjust: ImageAdjust::default(),
        },
        draw_order: 0,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(4),
        entities: vec![EntityId(91)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(4), "STAMP", p3(0.0, 0.0, 0.0))
        .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([79u8; 32]),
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
    let mut session = SessionState::new(DocumentId(1), AppMode::Viewer);
    session.active_layer = LayerId(0);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Image),
        CommandPayload::None,
    )
    .unwrap();
    let entry = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "image.entry")
        .expect("the block image is listed");
    assert!(entry.message.contains("Block(4)"), "{}", entry.message);
    let summary = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "image.report")
        .expect("image.report");
    assert!(
        summary
            .message
            .contains("1 raster image(s) reported (model 0, paper 0, block 1)"),
        "{}",
        summary.message
    );
}
#[test]
pub(crate) fn empty_image_report_is_a_successful_image_none() {
    let (mut app, mut session) = image_app(AppMode::Viewer);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::Image),
        CommandPayload::None,
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "image.none");
}
