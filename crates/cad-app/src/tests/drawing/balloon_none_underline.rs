//! `BALLOON ... SHAPE NONE|UNDERLINE`: the borderless centred item text, the
//! text with one horizontal underline, and the invisible text-box leader rim.
//! Both shapes share `half_w = max(1.0, digits·3.0·0.7/2 + 1.0)` and
//! `half_h = 3.0/2 + 1.0 = 2.5`.

use super::*;
use crate::tests::inquiry::app_from_builder;

const SYMBOL_ORDER: i64 = 810;
const LEADER_ORDER: i64 = 811;
const ARROW_ORDER: i64 = 812;

fn balloon_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

/// A paper sheet whose document deliberately has no layer 0.
fn sheet_without_layer_zero() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(1),
        name: "NOTES".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command");
}

fn run_shape(
    app: &mut Application,
    session: &mut SessionState,
    item: u32,
    x: f64,
    y: f64,
    leader: Option<[f64; 2]>,
    shape: crate::BalloonShape,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Balloon,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::Balloon(crate::BalloonInput {
                item,
                x,
                y,
                leader,
                shape,
                size: None,
            }),
        },
    )
}

fn created_entities(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    outcome
        .objects
        .iter()
        .map(|id| {
            drawing
                .entity(EntityId(id.0))
                .expect("created entity is present")
                .clone()
        })
        .collect()
}

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("an outline row is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn close(actual: (f64, f64), expected: (f64, f64)) -> bool {
    (actual.0 - expected.0).abs() < 1e-9 && (actual.1 - expected.1).abs() < 1e-9
}

fn symbol_band_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(LayoutId(1))
                && (SYMBOL_ORDER..=ARROW_ORDER + 1).contains(&entity.draw_order)
        })
        .count()
}

/// `half_w = max(1.0, digits·3.0·0.7/2 + 1.0)`, `half_h = 3.0/2 + 1.0`.
fn half_extents(item: u32) -> (f64, f64) {
    let digits = item.to_string().len() as f64;
    let half_w = (digits * 3.0 * 0.7 / 2.0 + 1.0).max(1.0);
    (half_w, 2.5)
}

fn assert_symbol_row(entity: &DbEntity) {
    assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.draw_order, SYMBOL_ORDER);
}

fn assert_centered_text(entity: &DbEntity, label: &str, at: (f64, f64)) {
    assert_eq!(entity.object.type_key, "AcDbText");
    assert_symbol_row(entity);
    let SemanticGeometry::Text {
        text,
        position,
        height,
        h_align,
        v_align,
        ..
    } = &entity.geometry
    else {
        panic!("expected the item TEXT: {entity:?}");
    };
    assert_eq!(text.as_str(), label);
    assert!(
        close((position.x, position.y), at),
        "the item text stays centered at {at:?}, got ({}, {})",
        position.x,
        position.y
    );
    assert!(
        (height - 3.0).abs() < 1e-9,
        "3 mm text height, got {height}"
    );
    assert_eq!(*h_align, cad_domain::TextAlignH::Center);
    assert_eq!(*v_align, cad_domain::TextAlignV::Middle);
}

#[test]
fn none_balloon_writes_only_the_centered_item_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run_shape(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        None,
        crate::BalloonShape::None,
    )
    .expect("none balloon");
    assert_eq!(
        outcome.objects.len(),
        1,
        "only the item text: no border and no leader"
    );
    let entities = created_entities(&app, &outcome);
    assert_centered_text(&entities[0], "7", (35.0, 200.0));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 3 mm paper none text at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert_eq!(symbol_band_count(&app), 0, "one undo removes the item text");
}

#[test]
fn none_leaders_start_on_the_text_box_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (half_w, half_h) = half_extents(7);
    assert!((half_w - 2.05).abs() < 1e-12);
    assert!((half_h - 2.5).abs() < 1e-12);
    let cases = [
        ([80.0, 200.0], (35.0 + half_w, 200.0)),
        ([35.0, 260.0], (35.0, 200.0 + half_h)),
        ([0.0, 200.0], (35.0 - half_w, 200.0)),
        ([35.0, 140.0], (35.0, 200.0 - half_h)),
        ([40.0, 205.0], (35.0 + half_w, 200.0 + half_w)),
        ([39.1, 205.0], (35.0 + half_w, 200.0 + half_h)),
        ([80.0, 220.0], (35.0 + half_w, 200.0 + half_w * 20.0 / 45.0)),
    ];
    for (target, rim) in cases {
        let outcome = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some(target),
            crate::BalloonShape::None,
        )
        .expect("leader none balloon");
        assert_eq!(
            outcome.objects.len(),
            4,
            "item text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        assert_centered_text(&entities[0], "7", (35.0, 200.0));
        assert_eq!(entities[1].draw_order, LEADER_ORDER);
        assert_eq!(entities[2].draw_order, ARROW_ORDER);
        assert_eq!(entities[3].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[1]);
        assert!(
            close(start, rim),
            "none leader starts on the text box rim: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains("mm paper none text")
                && message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn none_leader_message_is_exact_for_the_rightward_target() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = run_shape(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        Some([80.0, 200.0]),
        crate::BalloonShape::None,
    )
    .expect("leader none balloon");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 3 mm paper none text at (35 , 200) with a leader \
         line and V arrow to (80 , 200); associative BOM links and a symbol library \
         are NOT IMPLEMENTED"
    );
    execute(&mut app, &mut session, CommandId::Undo);
}

#[test]
fn underline_balloon_writes_underline_line_then_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let (half_w, half_h) = half_extents(7);
    let outcome = run_shape(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        None,
        crate::BalloonShape::Underline,
    )
    .expect("underline balloon");
    assert_eq!(
        outcome.objects.len(),
        2,
        "underline LINE then the item text"
    );
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities[0].object.type_key, "AcDbLine");
    assert_symbol_row(&entities[0]);
    let (start, end) = line_points(&entities[0]);
    assert!(
        close(start, (35.0 - half_w, 200.0 - half_h)),
        "underline starts at the bottom-left text box corner, got {start:?}"
    );
    assert!(
        close(end, (35.0 + half_w, 200.0 - half_h)),
        "underline ends at the bottom-right text box corner, got {end:?}"
    );
    assert_centered_text(&entities[1], "7", (35.0, 200.0));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 3 mm paper underline text and its underline at \
         (35 , 200); leaders, associative BOM links and a symbol library are NOT \
         IMPLEMENTED"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert_eq!(
        symbol_band_count(&app),
        0,
        "one undo removes the underline and the item text"
    );
}

#[test]
fn underline_leaders_start_on_the_text_box_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (half_w, half_h) = half_extents(7);
    let cases = [
        ([80.0, 200.0], (35.0 + half_w, 200.0)),
        ([35.0, 260.0], (35.0, 200.0 + half_h)),
        ([40.0, 205.0], (35.0 + half_w, 200.0 + half_w)),
        ([39.1, 205.0], (35.0 + half_w, 200.0 + half_h)),
    ];
    for (target, rim) in cases {
        let outcome = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some(target),
            crate::BalloonShape::Underline,
        )
        .expect("leader underline balloon");
        assert_eq!(
            outcome.objects.len(),
            5,
            "underline LINE, item text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        assert_eq!(entities[0].object.type_key, "AcDbLine");
        assert_symbol_row(&entities[0]);
        assert_centered_text(&entities[1], "7", (35.0, 200.0));
        assert_eq!(entities[2].draw_order, LEADER_ORDER);
        assert_eq!(entities[3].draw_order, ARROW_ORDER);
        assert_eq!(entities[4].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[2]);
        assert!(
            close(start, rim),
            "underline leader starts on the text box rim: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains("mm paper underline text and its underline")
                && message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn underline_leader_message_is_exact_for_the_rightward_target() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = run_shape(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        Some([80.0, 200.0]),
        crate::BalloonShape::Underline,
    )
    .expect("leader underline balloon");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 3 mm paper underline text and its underline at \
         (35 , 200) with a leader line and V arrow to (80 , 200); associative BOM \
         links and a symbol library are NOT IMPLEMENTED"
    );
    execute(&mut app, &mut session, CommandId::Undo);
}

#[test]
fn multi_digit_items_size_the_text_box_by_decimal_digits() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for (item, half_w) in [(7u32, 2.05), (42, 3.1), (123, 4.15), (1000, 5.2)] {
        let (expected_w, half_h) = half_extents(item);
        assert!((expected_w - half_w).abs() < 1e-12, "item {item}");
        let outcome = run_shape(
            &mut app,
            &mut session,
            item,
            35.0,
            200.0,
            Some([80.0, 200.0]),
            crate::BalloonShape::None,
        )
        .expect("leader none balloon");
        assert_eq!(outcome.objects.len(), 4, "item {item}");
        let entities = created_entities(&app, &outcome);
        assert_centered_text(&entities[0], &item.to_string(), (35.0, 200.0));
        let (start, end) = line_points(&entities[1]);
        assert!(
            close(start, (35.0 + half_w, 200.0)),
            "item {item} leader starts at the right text box edge, got {start:?}"
        );
        assert!(close(end, (80.0, 200.0)));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("wrote item {item} as a 3 mm paper none text")),
            "{message}"
        );
        assert!(
            message.contains("with a leader line and V arrow to (80 , 200)"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);

        let outcome = run_shape(
            &mut app,
            &mut session,
            item,
            35.0,
            200.0,
            None,
            crate::BalloonShape::Underline,
        )
        .expect("underline balloon");
        assert_eq!(outcome.objects.len(), 2, "item {item}");
        let entities = created_entities(&app, &outcome);
        let (start, end) = line_points(&entities[0]);
        assert!(
            close(start, (35.0 - half_w, 200.0 - half_h)),
            "item {item} underline starts at ({}, {}), got {start:?}",
            35.0 - half_w,
            200.0 - half_h
        );
        assert!(
            close(end, (35.0 + half_w, 200.0 - half_h)),
            "item {item} underline ends at ({}, {}), got {end:?}",
            35.0 + half_w,
            200.0 - half_h
        );
        assert_centered_text(&entities[1], &item.to_string(), (35.0, 200.0));
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn none_and_underline_tokens_round_trip_and_default_stays_circle() {
    assert_eq!(
        crate::BalloonShape::from_token("NONE"),
        Some(crate::BalloonShape::None)
    );
    assert_eq!(
        crate::BalloonShape::from_token("none"),
        Some(crate::BalloonShape::None)
    );
    assert_eq!(
        crate::BalloonShape::from_token("NoNe"),
        Some(crate::BalloonShape::None)
    );
    assert_eq!(crate::BalloonShape::None.as_token(), "none");
    assert_eq!(crate::BalloonShape::from_token("NONES"), None);
    assert_eq!(crate::BalloonShape::from_token("NONE_"), None);
    assert_eq!(crate::BalloonShape::from_token("NO_NE"), None);
    assert_eq!(
        crate::BalloonShape::from_token("UNDERLINE"),
        Some(crate::BalloonShape::Underline)
    );
    assert_eq!(
        crate::BalloonShape::from_token("underline"),
        Some(crate::BalloonShape::Underline)
    );
    assert_eq!(
        crate::BalloonShape::from_token("UnDeRlInE"),
        Some(crate::BalloonShape::Underline)
    );
    assert_eq!(crate::BalloonShape::Underline.as_token(), "underline");
    assert_eq!(crate::BalloonShape::from_token("UNDERLINES"), None);
    assert_eq!(crate::BalloonShape::from_token("UNDERLINED"), None);
    assert_eq!(crate::BalloonShape::from_token("UNDER_LINE"), None);
    assert_eq!(crate::BalloonShape::default(), crate::BalloonShape::Circle);
}

#[test]
fn none_and_underline_leaders_on_the_centre_or_rim_are_refused_without_writing() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let (half_w, half_h) = half_extents(7);
    let cases = [
        ([35.0, 200.0], "centre"),
        ([35.0 + half_w, 200.0], "rim"),
        ([35.0 - half_w, 200.0], "rim"),
        ([35.0, 200.0 + half_h], "rim"),
        ([35.0, 200.0 - half_h], "rim"),
        ([35.0 + half_w, 200.0 + half_h], "rim"),
    ];
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        for (target, detail) in cases {
            let error = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
                .expect_err("refused leader");
            let text = format!("{error}");
            assert!(text.contains("drawing.symbol_position"), "{text}");
            assert!(text.contains(detail), "{shape:?} {target:?}: {text}");
        }
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn none_and_underline_keep_the_sheet_item_and_layer_gates() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        for (item, x, y, code) in [
            (0, 35.0, 200.0, "drawing.balloon_item"),
            (7, f64::NAN, 200.0, "drawing.symbol_position"),
            (7, 35.0, f64::INFINITY, "drawing.symbol_position"),
        ] {
            let error = run_shape(&mut app, &mut session, item, x, y, None, shape)
                .expect_err("refused operand");
            assert!(format!("{error}").contains(code), "{shape:?} {error}");
        }
        let error = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some([f64::NAN, 220.0]),
            shape,
        )
        .expect_err("refused leader");
        assert!(format!("{error}").contains("drawing.symbol_position"));
        session.active_space = SpaceId::Model;
        let error = run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape)
            .expect_err("model space");
        assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
        session.active_space = SpaceId::Paper(LayoutId(1));
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);

    let (mut app, mut session) = sheet_without_layer_zero();
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        let error =
            run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape).expect_err("no layer 0");
        assert!(
            format!("{error}").contains("drawing.missing_layer"),
            "{error}"
        );
    }
}
