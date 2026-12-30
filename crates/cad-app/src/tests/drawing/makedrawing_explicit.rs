
#[test]
fn makedrawing_explicit_a4_matches_the_bare_default_entity_for_entity() {
    let (mut bare_app, mut bare_session) = sheet_app(rectangle(10, 0.0));
    make(&mut bare_app, &mut bare_session);
    let (mut explicit_app, mut explicit_session) = sheet_app(rectangle(10, 0.0));
    make_with_payload(
        &mut explicit_app,
        &mut explicit_session,
        CommandPayload::SheetFormat(crate::SheetFormat::A4),
    );
    assert_eq!(
        paper_line_segments(&bare_app),
        paper_line_segments(&explicit_app),
        "explicit A4 writes the same 8 frame + 6 title-block lines"
    );
    assert_eq!(
        paper_text_rows(&bare_app),
        paper_text_rows(&explicit_app),
        "explicit A4 writes the same title text rows"
    );
    let bare_layout = bare_app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet");
    let explicit_layout = explicit_app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet");
    assert_eq!(bare_layout.name, explicit_layout.name);
    assert_eq!(bare_layout.viewports.len(), explicit_layout.viewports.len());
    let bare_clip: Vec<_> = bare_layout.viewports[0]
        .clip
        .iter()
        .map(|point| (point.x, point.y))
        .collect();
    let explicit_clip: Vec<_> = explicit_layout.viewports[0]
        .clip
        .iter()
        .map(|point| (point.x, point.y))
        .collect();
    assert_eq!(bare_clip, explicit_clip);
    let texts = paper_text_rows(&bare_app);
    assert_eq!(texts.len(), 8);
    assert_eq!(texts[0], (170.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (233.0, 33.0, "SHEET 1/1".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (170.0, 15.0));
    assert_eq!(texts[3], (233.0, 15.0, "PROJECT".to_string()));
    assert_eq!(texts[4], (233.0, 24.0, "AUTHOR".to_string()));
    assert_eq!(texts[5], (170.0, 42.0, "PROJECT NO.".to_string()));
    assert_eq!(texts[6], (170.0, 24.0, "CLIENT".to_string()));
    assert_eq!(texts[7], (233.0, 42.0, "ISSUE DATE".to_string()));
}

#[test]
fn makedrawing_refuses_a_payload_other_than_none_or_sheet_format() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::MakeDrawing,
                CommandPayload::Points(vec![p3(0.0, 0.0, 0.0)]),
            ),
        )
        .expect_err("wrong payload");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_payload"), "{text}");
    assert!(
        text.contains("MAKEDRAWING takes an optional sheet format A4, A3, A2, A1 or A0"),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "no write on the payload refusal"
    );
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .is_none());

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::NewSheet,
                CommandPayload::Points(vec![p3(0.0, 0.0, 0.0)]),
            ),
        )
        .expect_err("wrong payload");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_payload"), "{text}");
    assert!(
        text.contains("NEWSHEET takes an optional sheet format A4, A3, A2, A1 or A0"),
        "{text}"
    );
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .is_none());
}

#[test]
fn drawtitle_rewrites_the_title_at_the_a3_frame_anchor() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make_with_payload(
        &mut app,
        &mut session,
        CommandPayload::SheetFormat(crate::SheetFormat::A3),
    );
    let layout = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    app.execute(
        &mut session,
        command(
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                field: "title".into(),
                value: "A3 TITLE".into(),
            }),
        ),
    )
    .expect("DRAWTITLE on A3");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let fields = crate::drawing_title_fields(drawing, layout);
    assert_eq!(fields[0].value, "A3 TITLE");
    assert_eq!(fields[1].value, "SHEET 1/1");
    let texts = paper_text_rows(&app);
    assert!(texts.iter().any(|(x, y, text)| {
        (x - 293.0).abs() < 1e-6 && (y - 33.0).abs() < 1e-6 && text == "A3 TITLE"
    }));
    assert!(
        !texts
            .iter()
            .any(|(x, y, _)| (x - 170.0).abs() < 1e-6 && (y - 33.0).abs() < 1e-6),
        "the old A4 title anchor is not used on an A3 sheet"
    );
}

#[test]
fn drawtitle_falls_back_to_a4_anchors_for_a_layout_without_a_frame() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Manual".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_entity(crate::drawing_title::paper_text(
        EntityId(5),
        LayoutId(1),
        p3(170.0, 33.0, 0.0),
        "OLD".into(),
        4.0,
        0,
    ))
    .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        crate::drawing_title::sheet_width(&drawing, LayoutId(1)),
        297.0,
        "no frame line falls back to the A4 width"
    );
    app.execute(
        &mut session,
        command(
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                field: "title".into(),
                value: "FALLBACK".into(),
            }),
        ),
    )
    .expect("DRAWTITLE fallback");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let entity = drawing.entity(EntityId(5)).expect("title row");
    let SemanticGeometry::Text { text, .. } = &entity.geometry else {
        panic!("the title row must stay a TEXT entity");
    };
    assert_eq!(text, "FALLBACK");
}
