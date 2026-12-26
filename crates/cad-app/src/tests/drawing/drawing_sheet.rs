//! `MAKEDRAWING`: one sheet with a title block and one projected model view.
//!
//! The view is a real paper viewport (the representation layer clips/projects
//! model geometry into it), the title block is ordinary paper-space LINE rows, and
//! the layout + rows + id counters commit as one revision and one undo step.

use super::*;
use crate::tests::inquiry::app_from_builder;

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
        17,
        "8 frame + 6 title-block lines + 3 TEXT fields"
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
        before_entities + 17,
        "the title block is ordinary paper entities"
    );
    let paper = drawing
        .entities()
        .filter(|entity| matches!(entity.space, cad_domain::SpaceId::Paper(_)))
        .count();
    assert_eq!(paper, 17);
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
fn makedrawing_writes_three_default_title_fields_at_their_anchors() {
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
    assert_eq!(fields.len(), 3);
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
    assert_eq!(paper_entities, 17, "8 frame + 6 title-block lines + 3 TEXT");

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
    assert_eq!(texts.len(), 3);
    assert_eq!(texts[0], (293.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (356.0, 33.0, "SHEET 1/1".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (293.0, 15.0));
    assert!(texts[2].2.starts_with("SCALE 1:"), "{}", texts[2].2);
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
    assert_eq!(texts.len(), 3);
    assert_eq!(texts[0], (1062.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (1125.0, 33.0, "SHEET 1/1".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (1062.0, 15.0));
}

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
    assert_eq!(texts[0], (170.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (233.0, 33.0, "SHEET 1/1".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (170.0, 15.0));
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
