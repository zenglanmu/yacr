//! `BALLOON ... SHAPE SQUARE_CIRCLE_INSPECTION`: the axis-aligned square
//! outline (same half-extent `R/√2` as `Square`) plus its inscribed circle of
//! radius `R/√2`, the centred item `TEXT`, the inscribed-circle leader rim
//! and the `SQUARE_CIRCLE_INSPECTION` token.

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

fn circle_row(entity: &DbEntity) -> ((f64, f64), f64) {
    let SemanticGeometry::Circle { center, radius, .. } = &entity.geometry else {
        panic!("expected the inscribed circle: {entity:?}");
    };
    ((center.x, center.y), *radius)
}

fn text_row(entity: &DbEntity) -> (&str, (f64, f64), f64) {
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entity.geometry
    else {
        panic!("expected the item TEXT: {entity:?}");
    };
    (text.as_str(), (position.x, position.y), *height)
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

#[test]
fn square_circle_inspection_balloon_writes_square_circle_and_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let half = 5.0 / 2.0_f64.sqrt();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run_shape(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        None,
        crate::BalloonShape::SquareCircleInspection,
    )
    .expect("square circle inspection balloon");
    assert_eq!(
        outcome.objects.len(),
        6,
        "four outline lines, one inscribed circle and one item text"
    );
    let entities = created_entities(&app, &outcome);
    for row in &entities {
        assert_eq!(row.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(row.layer, LayerId(0));
        assert_eq!(row.draw_order, SYMBOL_ORDER);
    }
    let outline = [
        ((35.0 - half, 200.0 - half), (35.0 + half, 200.0 - half)),
        ((35.0 + half, 200.0 - half), (35.0 + half, 200.0 + half)),
        ((35.0 + half, 200.0 + half), (35.0 - half, 200.0 + half)),
        ((35.0 - half, 200.0 + half), (35.0 - half, 200.0 - half)),
    ];
    for (index, (start, end)) in outline.into_iter().enumerate() {
        assert_eq!(entities[index].object.type_key, "AcDbLine");
        let (actual_start, actual_end) = line_points(&entities[index]);
        assert!(
            close(actual_start, start),
            "edge {index} starts at {start:?}, got {actual_start:?}"
        );
        assert!(
            close(actual_end, end),
            "edge {index} ends at {end:?}, got {actual_end:?}"
        );
    }
    assert_eq!(entities[4].object.type_key, "AcDbCircle");
    let (center, radius) = circle_row(&entities[4]);
    assert!(
        close(center, (35.0, 200.0)),
        "the inscribed circle is centred on the balloon"
    );
    assert!(
        (radius - half).abs() < 1e-9,
        "the inscribed circle radius is R/√2 = {half}, got {radius}"
    );
    assert_eq!(entities[5].object.type_key, "AcDbText");
    let (label, position, height) = text_row(&entities[5]);
    assert_eq!(label, "7");
    assert!(
        close(position, (35.0, 200.0)),
        "the item text stays centered"
    );
    assert!((height - 3.0).abs() < 1e-9);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 5 mm paper square_circle_inspection outline at (35 , 200); \
         leaders, associative BOM links and a symbol library are NOT IMPLEMENTED"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert_eq!(symbol_band_count(&app), 0, "one undo removes the outline");
}

#[test]
fn square_circle_inspection_leaders_start_on_the_inscribed_circle_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let half = 5.0 / 2.0_f64.sqrt();
    let skew = 45.0_f64.hypot(20.0);
    let cases = [
        ([80.0, 200.0], (35.0 + half, 200.0)),
        ([35.0, 260.0], (35.0, 200.0 + half)),
        ([0.0, 200.0], (35.0 - half, 200.0)),
        ([35.0, 140.0], (35.0, 200.0 - half)),
        (
            [65.0, 230.0],
            (35.0 + half / 2.0_f64.sqrt(), 200.0 + half / 2.0_f64.sqrt()),
        ),
        (
            [80.0, 220.0],
            (
                35.0 + half * 45.0 / skew,
                200.0 + half * 20.0 / skew,
            ),
        ),
    ];
    for (target, rim) in cases {
        let outcome = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some(target),
            crate::BalloonShape::SquareCircleInspection,
        )
        .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            9,
            "four outline rows, circle, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "square circle inspection leader starts on the inscribed circle rim: \
             expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        assert_eq!(
            outcome.diagnostics[0].message,
            format!(
                "BALLOON: wrote item 7 as a 5 mm paper square_circle_inspection outline at \
                 (35 , 200) with a leader line and V arrow to ({} , {}); associative BOM \
                 links and a symbol library are NOT IMPLEMENTED",
                target[0], target[1]
            )
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn square_circle_inspection_token_round_trips_and_rejects_unknown_words() {
    assert_eq!(
        crate::BalloonShape::from_token("SQUARE_CIRCLE_INSPECTION"),
        Some(crate::BalloonShape::SquareCircleInspection)
    );
    assert_eq!(
        crate::BalloonShape::from_token("square_circle_inspection"),
        Some(crate::BalloonShape::SquareCircleInspection)
    );
    assert_eq!(
        crate::BalloonShape::from_token("SqUaRe_CiRcLe_InSpEcTiOn"),
        Some(crate::BalloonShape::SquareCircleInspection)
    );
    assert_eq!(
        crate::BalloonShape::SquareCircleInspection.as_token(),
        "square_circle_inspection"
    );
    assert_eq!(
        crate::BalloonShape::from_token("SQUARE_CIRCLE_INSPECTIONS"),
        None
    );
    assert_eq!(
        crate::BalloonShape::from_token("SQUARECIRCLEINSPECTION"),
        None
    );
    assert_eq!(
        crate::BalloonShape::from_token("SQUARE_CIRCLE_INSPECT"),
        None
    );
    assert_eq!(crate::BalloonShape::default(), crate::BalloonShape::Circle);
}

#[test]
fn square_circle_inspection_leaders_on_the_centre_or_rim_are_refused_without_writing() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let half = 5.0 / 2.0_f64.sqrt();
    let diagonal = half / 2.0_f64.sqrt();
    for (target, detail) in [
        ([35.0, 200.0], "centre"),
        ([35.0 + half, 200.0], "rim"),
        ([35.0, 200.0 + half], "rim"),
        ([35.0 - half, 200.0], "rim"),
        ([35.0, 200.0 - half], "rim"),
        ([35.0 + diagonal, 200.0 + diagonal], "rim"),
    ] {
        let error = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some(target),
            crate::BalloonShape::SquareCircleInspection,
        )
        .expect_err("refused leader");
        let text = format!("{error}");
        assert!(text.contains("drawing.symbol_position"), "{text}");
        assert!(text.contains(detail), "{target:?}: {text}");
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);
}
