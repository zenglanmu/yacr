
fn rectangle(id: u128, z: f64) -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, z);
    vec![
        ent(
            id,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(100.0, 0.0),
            },
            id as i64,
        ),
        ent(
            id + 1,
            SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(100.0, 60.0),
            },
            id as i64 + 1,
        ),
        ent(
            id + 2,
            SemanticGeometry::Line {
                start: p(100.0, 60.0),
                end: p(0.0, 60.0),
            },
            id as i64 + 2,
        ),
        ent(
            id + 3,
            SemanticGeometry::Line {
                start: p(0.0, 60.0),
                end: p(0.0, 0.0),
            },
            id as i64 + 3,
        ),
    ]
}

fn sheet_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn make(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("MAKEDRAWING")
}

#[test]
fn makedrawing_creates_one_sheet_title_block_and_projected_view_in_one_undo_step() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = make(&mut app, &mut session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;

    assert_eq!(drawing.revision(), Revision(before.0 + 1), "one revision");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1, "one undo step");
    assert_eq!(
        outcome.objects.len(),
        22,
        "8 frame + 6 title-block lines + 8 TEXT fields"
    );
    let layouts: Vec<_> = drawing.layouts().collect();
    assert_eq!(layouts.len(), 1);
    assert_eq!(layouts[0].name, "Sheet1");
    assert_eq!(layouts[0].viewports.len(), 1);
    assert_eq!(layouts[0].viewports[0].clip.len(), 4);
    assert!(layouts[0].viewports[0].model_to_paper.matrix[0][0] > 0.0);
    assert!(matches!(
        session.active_space,
        cad_domain::SpaceId::Paper(id) if id == layouts[0].id
    ));
    assert_eq!(
        drawing.entity_count(),
        before_entities + 22,
        "the title block is ordinary paper entities"
    );
    let paper = drawing
        .entities()
        .filter(|entity| matches!(entity.space, cad_domain::SpaceId::Paper(_)))
        .count();
    assert_eq!(paper, 22);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.sheet_created"));
    // The stored transform is paper→model: the clip centre maps to the model
    // bounds centre.
    let viewport = &layouts[0].viewports[0];
    let paper_center = p3((30.0 + 277.0) * 0.5, (60.0 + 190.0) * 0.5, 0.0);
    let center = viewport.model_to_paper.apply_point(paper_center);
    assert!((center.x - 50.0).abs() < 1e-6, "{center:?}");
    assert!((center.y - 30.0).abs() < 1e-6, "{center:?}");
}

#[test]
fn makedrawing_refuses_an_empty_model_before_writing() {
    let (mut app, mut session) = sheet_app(Vec::new());
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("an empty model is refused");
    assert!(
        format!("{error}").contains("drawing.empty_model"),
        "{error}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .is_none());
}

fn paper_texts(app: &Application) -> Vec<(Point3, String)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => Some((*position, text.clone())),
            _ => None,
        })
        .collect()
}

fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

#[test]
fn makedrawing_writes_eight_default_title_fields_at_their_anchors() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make(&mut app, &mut session);
    let layout = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let fields =
        crate::drawing_title_fields(&app.workspace.documents[&DocumentId(1)].drawing, layout);
    assert_eq!(fields.len(), 8);
    assert_eq!(fields[0].field, "title");
    assert_eq!(fields[0].value, "YACR DRAWING");
    assert_eq!(fields[1].field, "sheet");
    assert_eq!(fields[1].value, "SHEET 1/1");
    assert_eq!(fields[2].field, "scale");
    assert!(
        fields[2].value.starts_with("SCALE 1:"),
        "{}",
        fields[2].value
    );
    assert_eq!(fields[3].field, "project");
    assert_eq!(fields[3].value, "PROJECT");
    assert_eq!(fields[4].field, "author");
    assert_eq!(fields[4].value, "AUTHOR");
    assert_eq!(fields[5].field, "project_number");
    assert_eq!(fields[5].value, "PROJECT NO.");
    assert_eq!(fields[6].field, "client");
    assert_eq!(fields[6].value, "CLIENT");
    assert_eq!(fields[7].field, "issue_date");
    assert_eq!(fields[7].value, "ISSUE DATE");
}

#[test]
fn drawtitle_rewrites_one_field_and_undo_restores_it() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make(&mut app, &mut session);
    let layout = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::DrawTitle,
                CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                    field: "title".into(),
                    value: "ACCEPTANCE PART".into(),
                }),
            ),
        )
        .expect("DRAWTITLE");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    let fields =
        crate::drawing_title_fields(&app.workspace.documents[&DocumentId(1)].drawing, layout);
    assert_eq!(fields[0].value, "ACCEPTANCE PART");
    assert!(paper_texts(&app)
        .iter()
        .any(|(_, text)| text == "ACCEPTANCE PART"));

    // The same write is a no-op the second time.
    let path = app.workspace.documents[&DocumentId(1)].drawing.clone();
    app.execute(
        &mut session,
        command(
            CommandId::DrawTitle,
            CommandPayload::DrawingTitle(crate::DrawingTitleInput {
                field: "title".into(),
                value: "ACCEPTANCE PART".into(),
            }),
        ),
    )
    .expect("unchanged title");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "an unchanged title does not bump the revision"
    );
    let _ = path;
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let fields =
        crate::drawing_title_fields(&app.workspace.documents[&DocumentId(1)].drawing, layout);
    assert_eq!(fields[0].value, "YACR DRAWING", "undo restored the text");
}

#[test]
fn drawdim_measures_the_model_distance_between_two_paper_points() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::DrawDim,
                CommandPayload::Points(vec![p3(70.0, 90.0, 0.0), p3(220.0, 90.0, 0.0)]),
            ),
        )
        .expect("DRAWDIM");
    assert_eq!(outcome.objects.len(), 4, "line, two ticks, value text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    let texts = paper_texts(&app);
    let value = texts
        .iter()
        .map(|(_, text)| text)
        .find(|text| text.parse::<f64>().is_ok())
        .expect("a numeric dimension value");
    let shown: f64 = value.parse().expect("number");
    let layout = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet");
    let model_per_paper = layout.viewports[0].model_to_paper.matrix[0][0];
    let expected = 150.0 * model_per_paper;
    assert!((shown - expected).abs() < 0.01, "{shown} vs {expected}");

    let outside = app
        .execute(
            &mut session,
            command(
                CommandId::DrawDim,
                CommandPayload::Points(vec![p3(0.0, 0.0, 0.0), p3(10.0, 10.0, 0.0)]),
            ),
        )
        .expect_err("points outside the view are refused");
    assert!(
        format!("{outside}").contains("drawdim.outside_view"),
        "{outside}"
    );
}

fn make_with_payload(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CommandOutcome {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
    .expect("MAKEDRAWING")
}

fn paper_line_segments(app: &Application) -> Vec<((f64, f64), (f64, f64))> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end }
                if matches!(entity.space, cad_domain::SpaceId::Paper(_)) =>
            {
                Some(((start.x, start.y), (end.x, end.y)))
            }
            _ => None,
        })
        .collect()
}

fn paper_text_rows(app: &Application) -> Vec<(f64, f64, String)> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. }
                if matches!(entity.space, cad_domain::SpaceId::Paper(_)) =>
            {
                Some((position.x, position.y, text.clone()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn sheet_format_sizes_tokens_and_parse_cover_a4_through_a0() {
    use crate::SheetFormat;
    for (token, width, height) in [
        ("A4", 297.0, 210.0),
        ("A3", 420.0, 297.0),
        ("A2", 594.0, 420.0),
        ("A1", 841.0, 594.0),
        ("A0", 1189.0, 841.0),
    ] {
        let format = SheetFormat::parse(token).expect("format token");
        assert_eq!(format.token(), token);
        assert_eq!(format.width(), width, "{token}");
        assert_eq!(format.height(), height, "{token}");
        assert_eq!(
            SheetFormat::parse(&token.to_ascii_lowercase()),
            Some(format),
            "{token} is case-insensitive"
        );
        assert_eq!(SheetFormat::parse(&format!(" {token} ")), Some(format));
    }
    for refused in ["", "A", "A5", "A4 X", "4", "A03"] {
        assert_eq!(SheetFormat::parse(refused), None, "{refused:?}");
    }
}

#[test]
fn makedrawing_a3_draws_its_frame_title_block_and_anchors() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make_with_payload(
        &mut app,
        &mut session,
        CommandPayload::SheetFormat(crate::SheetFormat::A3),
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.name, "Sheet1");
    assert_eq!(layout.viewports.len(), 1);
    let clip = &layout.viewports[0].clip;
    assert_eq!(clip.len(), 4);
    // The view region grows with the sheet: A3 is (30,60)-(400,277).
    assert_eq!((clip[0].x, clip[0].y), (30.0, 60.0));
    assert_eq!((clip[1].x, clip[1].y), (400.0, 60.0));
    assert_eq!((clip[2].x, clip[2].y), (400.0, 277.0));
    assert_eq!((clip[3].x, clip[3].y), (30.0, 277.0));
    let paper_center = p3((30.0 + 400.0) * 0.5, (60.0 + 277.0) * 0.5, 0.0);
    let center = layout.viewports[0].model_to_paper.apply_point(paper_center);
    assert!((center.x - 50.0).abs() < 1e-6, "{center:?}");
    assert!((center.y - 30.0).abs() < 1e-6, "{center:?}");

    let paper_entities = drawing
        .entities()
        .filter(|entity| entity.space == cad_domain::SpaceId::Paper(layout.id))
        .count();
    assert_eq!(paper_entities, 22, "8 frame + 6 title-block lines + 8 TEXT");

    let lines = paper_line_segments(&app);
    // A3 is 420 x 297: the outer border is 10..410 by 10..287. The view frame
    // covers that larger sheet's region (30,60)-(400,277).
    for (a, b) in [
        ((10.0, 10.0), (410.0, 10.0)),
        ((410.0, 10.0), (410.0, 287.0)),
        ((410.0, 287.0), (10.0, 287.0)),
        ((10.0, 287.0), (10.0, 10.0)),
        ((30.0, 60.0), (400.0, 60.0)),
        ((400.0, 60.0), (400.0, 277.0)),
        ((400.0, 277.0), (30.0, 277.0)),
        ((30.0, 277.0), (30.0, 60.0)),
        // Title block: left = 420 - 130 = 290, right = 410; divider x = 290 + 63 = 353.
        ((290.0, 10.0), (410.0, 10.0)),
        ((410.0, 10.0), (410.0, 48.0)),
        ((410.0, 48.0), (290.0, 48.0)),
        ((290.0, 48.0), (290.0, 10.0)),
        ((290.0, 29.0), (410.0, 29.0)),
        ((353.0, 10.0), (353.0, 48.0)),
    ] {
        assert!(lines.contains(&(a, b)), "missing line {a:?}->{b:?}");
    }
    let texts = paper_text_rows(&app);
    assert_eq!(texts.len(), 8);
    assert_eq!(texts[0], (293.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (356.0, 33.0, "SHEET 1/1".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (293.0, 15.0));
    assert!(texts[2].2.starts_with("SCALE 1:"), "{}", texts[2].2);
    assert_eq!(texts[3], (356.0, 15.0, "PROJECT".to_string()));
    assert_eq!(texts[4], (356.0, 24.0, "AUTHOR".to_string()));
    assert_eq!(texts[5], (293.0, 42.0, "PROJECT NO.".to_string()));
    assert_eq!(texts[6], (293.0, 24.0, "CLIENT".to_string()));
    assert_eq!(texts[7], (356.0, 42.0, "ISSUE DATE".to_string()));
}

#[test]
fn makedrawing_a0_draws_the_largest_frame_and_title_block() {
    let (mut app, mut session) = sheet_app(rectangle(10, 0.0));
    make_with_payload(
        &mut app,
        &mut session,
        CommandPayload::SheetFormat(crate::SheetFormat::A0),
    );
    let lines = paper_line_segments(&app);
    for (a, b) in [
        ((10.0, 10.0), (1179.0, 10.0)),
        ((1179.0, 10.0), (1179.0, 831.0)),
        ((1179.0, 831.0), (10.0, 831.0)),
        ((10.0, 831.0), (10.0, 10.0)),
        // Title block: left = 1189 - 130 = 1059, right = 1179; divider x = 1122.
        ((1059.0, 10.0), (1179.0, 10.0)),
        ((1179.0, 10.0), (1179.0, 48.0)),
        ((1179.0, 48.0), (1059.0, 48.0)),
        ((1059.0, 48.0), (1059.0, 10.0)),
        ((1059.0, 29.0), (1179.0, 29.0)),
        ((1122.0, 10.0), (1122.0, 48.0)),
    ] {
        assert!(lines.contains(&(a, b)), "missing line {a:?}->{b:?}");
    }
    let texts = paper_text_rows(&app);
    assert_eq!(texts.len(), 8);
    assert_eq!(texts[0], (1062.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (1125.0, 33.0, "SHEET 1/1".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (1062.0, 15.0));
    assert_eq!(texts[3], (1125.0, 15.0, "PROJECT".to_string()));
    assert_eq!(texts[4], (1125.0, 24.0, "AUTHOR".to_string()));
    assert_eq!(texts[5], (1062.0, 42.0, "PROJECT NO.".to_string()));
    assert_eq!(texts[6], (1062.0, 24.0, "CLIENT".to_string()));
    assert_eq!(texts[7], (1125.0, 42.0, "ISSUE DATE".to_string()));
}
