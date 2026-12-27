//! `SHEETFORMAT <A4|A3|A2|A1|A0>`: migrate the active drawing sheet's paper
//! format.
//!
//! The drawn frame is the format source of truth: the command recognises the
//! active sheet from the four border LINE rows `create_sheet` wrote, replaces
//! every template line (border, view-region frame and title block) with the
//! target format's template in the same `draw_order` bands, and moves the
//! anchored title-block TEXT rows to the target anchors while preserving their
//! text. Existing views and paper viewports keep their coordinates; only the
//! drawn template lines migrate.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::LayerAttributes;

type Seg = ((f64, f64), (f64, f64));

fn rectangle(id: u128) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    for (offset, start, end) in [
        (0u128, (0.0, 0.0), (100.0, 0.0)),
        (1, (100.0, 0.0), (100.0, 60.0)),
        (2, (100.0, 60.0), (0.0, 60.0)),
        (3, (0.0, 60.0), (0.0, 0.0)),
    ] {
        entities.push(ent(
            id + offset,
            SemanticGeometry::Line {
                start: p3(start.0, start.1, 0.0),
                end: p3(end.0, end.1, 0.0),
            },
            id as i64 + offset as i64,
        ));
    }
    entities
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

fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn make(app: &mut Application, session: &mut SessionState) -> CommandOutcome {
    execute(app, session, CommandId::MakeDrawing, CommandPayload::None).expect("MAKEDRAWING")
}

fn make_with_format(
    app: &mut Application,
    session: &mut SessionState,
    format: crate::SheetFormat,
) -> CommandOutcome {
    execute(
        app,
        session,
        CommandId::MakeDrawing,
        CommandPayload::SheetFormat(format),
    )
    .expect("MAKEDRAWING <format>")
}

fn sheetformat(
    app: &mut Application,
    session: &mut SessionState,
    format: crate::SheetFormat,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::SheetFormat,
        CommandPayload::SheetFormat(format),
    )
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn active_layout(session: &SessionState) -> LayoutId {
    match &session.active_space {
        SpaceId::Paper(layout) => *layout,
        other => panic!("expected an active paper sheet, got {other:?}"),
    }
}

fn lines_of(app: &Application, layout: LayoutId) -> Vec<(Seg, &DbEntity)> {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                Some((((start.x, start.y), (end.x, end.y)), entity))
            }
            _ => None,
        })
        .collect()
}

fn segments(app: &Application, layout: LayoutId) -> Vec<Seg> {
    lines_of(app, layout)
        .into_iter()
        .map(|(seg, _)| seg)
        .collect()
}

/// The A4 template (border, view frame, title block) written by MAKEDRAWING.
fn a4_template() -> Vec<Seg> {
    vec![
        ((10.0, 10.0), (287.0, 10.0)),
        ((287.0, 10.0), (287.0, 200.0)),
        ((287.0, 200.0), (10.0, 200.0)),
        ((10.0, 200.0), (10.0, 10.0)),
        ((30.0, 60.0), (277.0, 60.0)),
        ((277.0, 60.0), (277.0, 190.0)),
        ((277.0, 190.0), (30.0, 190.0)),
        ((30.0, 190.0), (30.0, 60.0)),
        ((167.0, 10.0), (287.0, 10.0)),
        ((287.0, 10.0), (287.0, 48.0)),
        ((287.0, 48.0), (167.0, 48.0)),
        ((167.0, 48.0), (167.0, 10.0)),
        ((167.0, 29.0), (287.0, 29.0)),
        ((230.0, 10.0), (230.0, 48.0)),
    ]
}

fn a4_border() -> Vec<Seg> {
    a4_template()[0..4].to_vec()
}

fn a4_title_block() -> Vec<Seg> {
    a4_template()[8..14].to_vec()
}

fn a4_view_frame() -> Vec<Seg> {
    a4_template()[4..8].to_vec()
}

fn a3_view_frame() -> Vec<Seg> {
    a3_template()[4..8].to_vec()
}

/// The A3 template (border, view frame, title block) of `create_sheet`.
fn a3_template() -> Vec<Seg> {
    vec![
        ((10.0, 10.0), (410.0, 10.0)),
        ((410.0, 10.0), (410.0, 287.0)),
        ((410.0, 287.0), (10.0, 287.0)),
        ((10.0, 287.0), (10.0, 10.0)),
        ((30.0, 60.0), (400.0, 60.0)),
        ((400.0, 60.0), (400.0, 277.0)),
        ((400.0, 277.0), (30.0, 277.0)),
        ((30.0, 277.0), (30.0, 60.0)),
        ((290.0, 10.0), (410.0, 10.0)),
        ((410.0, 10.0), (410.0, 48.0)),
        ((410.0, 48.0), (290.0, 48.0)),
        ((290.0, 48.0), (290.0, 10.0)),
        ((290.0, 29.0), (410.0, 29.0)),
        ((353.0, 10.0), (353.0, 48.0)),
    ]
}

fn a3_border() -> Vec<Seg> {
    a3_template()[0..4].to_vec()
}

fn a3_title_block() -> Vec<Seg> {
    a3_template()[8..14].to_vec()
}

fn has_segment(app: &Application, layout: LayoutId, expected: Seg) -> bool {
    let eq = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() <= 1e-9 && (a.1 - b.1).abs() <= 1e-9;
    segments(app, layout).iter().any(|actual| {
        (eq(actual.0, expected.0) && eq(actual.1, expected.1))
            || (eq(actual.0, expected.1) && eq(actual.1, expected.0))
    })
}

fn all_present(app: &Application, layout: LayoutId, expected: &[Seg]) {
    for seg in expected {
        assert!(
            has_segment(app, layout, *seg),
            "missing template line {seg:?}"
        );
    }
}

fn none_present(app: &Application, layout: LayoutId, absent: &[Seg]) {
    for seg in absent {
        assert!(
            !has_segment(app, layout, *seg),
            "old template line still present {seg:?}"
        );
    }
}

fn line_entity_at(app: &Application, layout: LayoutId, expected: Seg) -> &DbEntity {
    let eq = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() <= 1e-9 && (a.1 - b.1).abs() <= 1e-9;
    lines_of(app, layout)
        .into_iter()
        .find(|(actual, _)| {
            (eq(actual.0, expected.0) && eq(actual.1, expected.1))
                || (eq(actual.0, expected.1) && eq(actual.1, expected.0))
        })
        .map(|(_, entity)| entity)
        .unwrap_or_else(|| panic!("no line at {expected:?}"))
}

fn seg_eq(actual: Seg, expected: Seg) -> bool {
    let eq = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() <= 1e-9 && (a.1 - b.1).abs() <= 1e-9;
    (eq(actual.0, expected.0) && eq(actual.1, expected.1))
        || (eq(actual.0, expected.1) && eq(actual.1, expected.0))
}

fn texts_of(app: &Application, layout: LayoutId) -> Vec<(f64, f64, String)> {
    drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((position.x, position.y, text.clone()))
            }
            _ => None,
        })
        .collect()
}

fn text_at(app: &Application, layout: LayoutId, x: f64, y: f64) -> Option<String> {
    texts_of(app, layout)
        .into_iter()
        .find(|(px, py, _)| (px - x).abs() <= 1e-9 && (py - y).abs() <= 1e-9)
        .map(|(_, _, text)| text)
}

fn set_title(app: &mut Application, session: &mut SessionState, value: &str) {
    execute(
        app,
        session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "title".into(),
            value: value.into(),
        }),
    )
    .expect("DRAWTITLE title");
}

fn set_scale(app: &mut Application, session: &mut SessionState, value: &str) {
    execute(
        app,
        session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "scale".into(),
            value: value.into(),
        }),
    )
    .expect("DRAWTITLE scale");
}

fn lock_layer_zero(app: &mut Application) {
    let document = app
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .expect("document");
    let drawing = Arc::make_mut(&mut document.drawing);
    drawing
        .set_layer_attributes(
            LayerId(0),
            LayerAttributes {
                locked: true,
                ..LayerAttributes::default()
            },
            TransactionId(901),
            "fixture lock",
        )
        .expect("lock layer 0");
}

#[test]
fn sheetformat_a4_to_a3_relocates_border_title_block_and_texts() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    set_title(&mut app, &mut session, "My Part");
    set_scale(&mut app, &mut session, "SCALE 1:5");
    let viewport_clip: Vec<(f64, f64)> = drawing(&app).layout(layout).unwrap().viewports[0]
        .clip
        .iter()
        .map(|point| (point.x, point.y))
        .collect();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT");

    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    // 14 new template lines (4 border + 4 view frame + 6 title block) and 3
    // moved title texts.
    assert_eq!(outcome.objects.len(), 17);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A3")
            && diagnostic.message.contains("SHEETFORMAT")
    }));

    // The old A4 border, view-region frame and title block are gone; the new
    // A3 template is in.
    none_present(&app, layout, &a4_border());
    none_present(&app, layout, &a4_view_frame());
    none_present(&app, layout, &a4_title_block());
    all_present(&app, layout, &a3_border());
    all_present(&app, layout, &a3_view_frame());
    all_present(&app, layout, &a3_title_block());
    assert_eq!(
        segments(&app, layout).len(),
        14,
        "all 14 template lines are the target template"
    );

    // New lines are layer-0 paper LINE rows in the template draw_order bands.
    for (seg, order) in [
        (a3_border()[0], 0i64),
        (a3_border()[1], 1),
        (a3_border()[2], 2),
        (a3_border()[3], 3),
        (a3_view_frame()[0], 4),
        (a3_view_frame()[1], 5),
        (a3_view_frame()[2], 6),
        (a3_view_frame()[3], 7),
        (a3_title_block()[0], 8),
        (a3_title_block()[1], 9),
        (a3_title_block()[2], 10),
        (a3_title_block()[3], 11),
        (a3_title_block()[4], 12),
        (a3_title_block()[5], 13),
    ] {
        let entity = line_entity_at(&app, layout, seg);
        assert_eq!(entity.layer, LayerId(0), "{seg:?}");
        assert_eq!(entity.space, SpaceId::Paper(layout), "{seg:?}");
        assert_eq!(entity.object.type_key, "AcDbLine", "{seg:?}");
        assert_eq!(entity.draw_order, order, "{seg:?}");
    }

    // The viewport record keeps its coordinates: the view itself is not
    // rescaled or moved, only the drawn view-region frame migrates.
    let after_clip: Vec<(f64, f64)> = drawing(&app).layout(layout).unwrap().viewports[0]
        .clip
        .iter()
        .map(|point| (point.x, point.y))
        .collect();
    assert_eq!(after_clip, viewport_clip, "viewports are not rescaled");
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), layout),
        (420.0, 297.0),
        "the derived sheet size follows the new frame"
    );

    // The three title texts moved to the A3 anchors and kept their content.
    let texts = texts_of(&app, layout);
    assert_eq!(texts.len(), 3);
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("My Part"),
        "custom title preserved at the new Title anchor"
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 1/1"),
        "the maintained page number is preserved and moved"
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 15.0).as_deref(),
        Some("SCALE 1:5"),
        "a custom scale is preserved and moved"
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 233.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 170.0, 15.0), None);
}

#[test]
fn sheetformat_is_a_noop_when_the_sheet_is_already_the_target_format() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let outcome = sheetformat(&mut app, &mut session, crate::SheetFormat::A4).expect("no-op A4");

    assert!(outcome.changes.is_none(), "no revision is fabricated");
    assert!(outcome.objects.is_empty());
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo, "no undo record");
    assert_eq!(drawing(&app).entity_count(), before_entities);
    all_present(&app, layout, &a4_template());
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format_unchanged"
            && diagnostic.message.contains("SHEETFORMAT")
            && diagnostic.message.contains("already A4")
    }));
}

#[test]
fn sheetformat_refuses_a_payload_that_is_not_a_sheet_format_without_writing() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    for payload in [
        CommandPayload::None,
        CommandPayload::Points(vec![p3(0.0, 0.0, 0.0)]),
    ] {
        let error = execute(&mut app, &mut session, CommandId::SheetFormat, payload)
            .expect_err("wrong payload");
        let text = format!("{error}");
        assert!(text.contains("drawing.sheet_format_payload"), "{text}");
        assert!(
            text.contains("SHEETFORMAT takes a required sheet format A4, A3, A2, A1 or A0"),
            "{text}"
        );
        assert_eq!(revision(&app), before_revision, "no write on refusal");
        assert_eq!(undo_depth(&app), before_undo);
    }
    all_present(&app, layout, &a4_template());
}

#[test]
fn sheetformat_refuses_a_sheet_without_a_standard_border_line() {
    // Title-block and view-region template lines only: none of the twenty
    // standard border segments is drawn, so no format is recognised and the
    // command refuses before writing.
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
    for (index, (a, c)) in [
        // A4 view-region frame bottom and title-block outer bottom lines.
        ((30.0, 60.0), (277.0, 60.0)),
        ((167.0, 10.0), (287.0, 10.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let id = EntityId(index as u128 + 1);
        b.insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Paper(LayoutId(1)),
            geometry: SemanticGeometry::Line {
                start: p3(a.0, a.1, 0.0),
                end: p3(c.0, c.1, 0.0),
            },
            draw_order: index as i64,
        })
        .unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        None,
        "non-border template lines do not identify a format"
    );

    let error =
        sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect_err("no standard frame");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_frame_missing"), "{text}");
    assert!(text.contains("no standard frame"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(segments(&app, LayoutId(1)).len(), 2, "nothing was written");
}

#[test]
fn sheetformat_requires_an_active_paper_sheet() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    session.active_space = SpaceId::Model;
    let error =
        sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect_err("no active sheet");
    let text = format!("{error}");
    assert!(text.contains("drawing.no_sheet"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
}

#[test]
fn sheetformat_refuses_a_locked_layer_zero_without_writing() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    lock_layer_zero(&mut app);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let error =
        sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect_err("locked layer 0");
    let text = format!("{error}");
    assert!(text.contains("layer.locked"), "{text}");
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    all_present(&app, layout, &a4_template());
    none_present(&app, layout, &a3_border());
}

#[test]
fn sheetformat_undo_restores_the_a4_frame_lines_and_anchor_positions() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    set_title(&mut app, &mut session, "My Part");
    let before_revision = revision(&app);
    sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT A3");
    assert!(has_segment(&app, layout, a3_border()[0]));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");

    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 2),
        "SHEETFORMAT and its undo each advance the revision"
    );
    all_present(&app, layout, &a4_border());
    all_present(&app, layout, &a4_view_frame());
    all_present(&app, layout, &a4_title_block());
    assert_eq!(segments(&app, layout).len(), 14);
    none_present(&app, layout, &a3_border());
    none_present(&app, layout, &a3_view_frame());
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("My Part")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), layout),
        (297.0, 210.0)
    );
}

#[test]
fn drawtitle_after_sheetformat_uses_the_new_format_anchors() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT A3");
    set_title(&mut app, &mut session, "My Part");
    execute(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "sheet".into(),
            value: "SHEET 2/2".into(),
        }),
    )
    .expect("DRAWTITLE sheet");
    set_scale(&mut app, &mut session, "SCALE 1:5");

    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields.len(),
        3,
        "all three fields are found at the A3 anchors"
    );
    assert_eq!(fields[0].value, "My Part");
    assert_eq!(fields[1].value, "SHEET 2/2");
    assert_eq!(fields[2].value, "SCALE 1:5");
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("My Part")
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 2/2")
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 15.0).as_deref(),
        Some("SCALE 1:5")
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
}

#[test]
fn sheetformat_a3_to_a4_is_the_reverse_migration() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, crate::SheetFormat::A3);
    let layout = active_layout(&session);
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), layout),
        (420.0, 297.0)
    );
    set_title(&mut app, &mut session, "REVERSE");

    sheetformat(&mut app, &mut session, crate::SheetFormat::A4).expect("SHEETFORMAT A4");

    none_present(&app, layout, &a3_border());
    none_present(&app, layout, &a3_view_frame());
    none_present(&app, layout, &a3_title_block());
    all_present(&app, layout, &a4_border());
    all_present(&app, layout, &a4_view_frame());
    all_present(&app, layout, &a4_title_block());
    assert_eq!(
        segments(&app, layout).len(),
        14,
        "all 14 template lines are the A4 template"
    );
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), layout),
        (297.0, 210.0)
    );
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("REVERSE")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
}

#[test]
fn sheetformat_changes_only_the_active_sheet_of_a_multi_sheet_drawing() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    execute(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    let second = active_layout(&session);
    let layouts: Vec<LayoutId> = drawing(&app).layouts().map(|layout| layout.id).collect();
    assert_eq!(layouts.len(), 2);
    let first = layouts[0];
    assert_ne!(first, second);

    sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        active_layout(&session),
        second,
        "the active sheet stays active"
    );
    all_present(&app, second, &a3_border());
    all_present(&app, second, &a3_view_frame());
    all_present(&app, second, &a3_title_block());
    none_present(&app, second, &a4_border());
    none_present(&app, second, &a4_view_frame());
    all_present(&app, first, &a4_border());
    all_present(&app, first, &a4_view_frame());
    all_present(&app, first, &a4_title_block());
    none_present(&app, first, &a3_border());
    none_present(&app, first, &a3_view_frame());
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), second),
        (420.0, 297.0)
    );
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), first),
        (297.0, 210.0)
    );
    assert_eq!(
        text_at(&app, first, 170.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(
        text_at(&app, second, 293.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(
        text_at(&app, second, 356.0, 33.0).as_deref(),
        Some("SHEET 2/2")
    );
}

#[test]
fn sheetformat_skips_a_title_text_the_user_moved_off_its_anchor() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    // Move the Title row away from its A4 anchor, as a user drag would.
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        let drawing = Arc::make_mut(&mut document.drawing);
        let title_id = drawing
            .entities()
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::Text { position, .. }
                    if (position.x - 170.0).abs() <= 1e-9 && (position.y - 33.0).abs() <= 1e-9 =>
                {
                    Some(entity.id)
                }
                _ => None,
            })
            .expect("A4 title row");
        let mut moved = drawing.entity(title_id).expect("title entity").clone();
        if let SemanticGeometry::Text { position, .. } = &mut moved.geometry {
            *position = p3(20.0, 20.0, 0.0);
        }
        let mut staged = drawing
            .begin_drawing_transaction("fixture move", TransactionId(902))
            .expect("fixture transaction");
        staged.update_entity(moved).expect("fixture update");
        staged.commit().expect("fixture commit");
    }

    let outcome = sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT");
    assert_eq!(
        outcome.objects.len(),
        16,
        "14 new lines plus the two title texts still at their anchors"
    );
    assert_eq!(
        text_at(&app, layout, 20.0, 20.0).as_deref(),
        Some("YACR DRAWING"),
        "the user-moved title row is left alone"
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 293.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
}

#[test]
fn sheetformat_skips_a_missing_old_view_frame_line_and_writes_the_target_frame() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    // Remove one A4 view-region frame line, as a user edit would. The old frame
    // is then incomplete for migration matching, but the border is still whole
    // so format detection succeeds.
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        let drawing = Arc::make_mut(&mut document.drawing);
        let missing = a4_view_frame()[0];
        let line_id = drawing
            .entities()
            .find_map(|entity| {
                if entity.space != SpaceId::Paper(layout) {
                    return None;
                }
                match &entity.geometry {
                    SemanticGeometry::Line { start, end } => {
                        seg_eq(((start.x, start.y), (end.x, end.y)), missing).then_some(entity.id)
                    }
                    _ => None,
                }
            })
            .expect("A4 view frame line");
        let mut staged = drawing
            .begin_drawing_transaction("fixture remove", TransactionId(903))
            .expect("fixture transaction");
        staged.delete_entity(line_id).expect("fixture delete");
        staged.commit().expect("fixture commit");
    }
    assert!(
        !has_segment(&app, layout, a4_view_frame()[0]),
        "the old view frame line is gone before SHEETFORMAT"
    );

    let outcome = sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT");

    assert_eq!(
        outcome.objects.len(),
        17,
        "the target always writes 14 lines plus the three moved title texts"
    );
    none_present(&app, layout, &a4_view_frame());
    all_present(&app, layout, &a3_view_frame());
    all_present(&app, layout, &a3_border());
    all_present(&app, layout, &a3_title_block());
    assert_eq!(
        segments(&app, layout).len(),
        14,
        "a missing old line is skipped and the target still writes 14 lines"
    );
    for (seg, order) in a3_view_frame().into_iter().zip(4i64..8) {
        let entity = line_entity_at(&app, layout, seg);
        assert_eq!(entity.layer, LayerId(0), "{seg:?}");
        assert_eq!(entity.space, SpaceId::Paper(layout), "{seg:?}");
        assert_eq!(entity.draw_order, order, "{seg:?}");
    }
}
