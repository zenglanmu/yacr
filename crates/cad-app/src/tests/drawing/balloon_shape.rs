//! `BALLOON ... SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX`:
//! the static paper outlines and the exact outline/leader-rim intersection.
//! The default circle stays covered by `balloon_leader` and `symbols`.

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

fn assert_outline(
    app: &mut Application,
    session: &mut SessionState,
    shape: crate::BalloonShape,
    vertices: &[(f64, f64)],
    message: &str,
) {
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run_shape(app, session, 7, 35.0, 200.0, None, shape).expect("polygon balloon");
    assert_eq!(
        outcome.objects.len(),
        vertices.len() + 1,
        "the outline lines plus one item text"
    );
    let entities = created_entities(app, &outcome);
    for row in &entities {
        assert_eq!(row.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(row.layer, LayerId(0));
        assert_eq!(row.draw_order, SYMBOL_ORDER);
    }
    for (index, row) in entities[..vertices.len()].iter().enumerate() {
        assert_eq!(row.object.type_key, "AcDbLine");
        let (start, end) = line_points(row);
        assert!(
            close(start, vertices[index]),
            "edge {index} starts at {:?}, got {start:?}",
            vertices[index]
        );
        assert!(
            close(end, vertices[(index + 1) % vertices.len()]),
            "edge {index} closes to the next vertex"
        );
    }
    let text = &entities[vertices.len()];
    assert_eq!(text.object.type_key, "AcDbText");
    let (label, position, height) = text_row(text);
    assert_eq!(label, "7");
    assert!(
        close(position, (35.0, 200.0)),
        "the item text stays centered"
    );
    assert!((height - 3.0).abs() < 1e-9);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
    assert_eq!(outcome.diagnostics[0].message, message);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(app, session, CommandId::Undo);
    assert_eq!(symbol_band_count(app), 0, "one undo removes the outline");
}

#[test]
fn square_balloon_writes_four_closed_edges_and_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let half = 5.0 / 2.0_f64.sqrt();
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::Square,
        &[
            (35.0 - half, 200.0 - half),
            (35.0 + half, 200.0 - half),
            (35.0 + half, 200.0 + half),
            (35.0 - half, 200.0 + half),
        ],
        "BALLOON: wrote item 7 as a 5 mm paper square outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn triangle_balloon_writes_an_apex_up_outline() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let dx = 2.5 * 3.0_f64.sqrt();
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::Triangle,
        &[(35.0, 205.0), (35.0 - dx, 197.5), (35.0 + dx, 197.5)],
        "BALLOON: wrote item 7 as a 5 mm paper triangle outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn hexagon_balloon_writes_a_flat_topped_six_edge_outline() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let dy = 2.5 * 3.0_f64.sqrt();
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::Hexagon,
        &[
            (40.0, 200.0),
            (37.5, 200.0 + dy),
            (32.5, 200.0 + dy),
            (30.0, 200.0),
            (32.5, 200.0 - dy),
            (37.5, 200.0 - dy),
        ],
        "BALLOON: wrote item 7 as a 5 mm paper hexagon outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn diamond_balloon_writes_a_four_edge_outline_with_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::Diamond,
        &[(40.0, 200.0), (35.0, 205.0), (30.0, 200.0), (35.0, 195.0)],
        "BALLOON: wrote item 7 as a 5 mm paper diamond outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn flag_balloon_writes_a_five_edge_swallowtail_outline_with_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::Flag,
        &[
            (30.0, 195.0),
            (40.0, 195.0),
            (37.75, 200.0),
            (40.0, 205.0),
            (30.0, 205.0),
        ],
        "BALLOON: wrote item 7 as a 5 mm paper flag outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn pentagon_balloon_writes_five_closed_edges_and_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let radius = 5.0_f64;
    let vertex = |degrees: f64| {
        let angle = degrees.to_radians();
        (35.0 + radius * angle.cos(), 200.0 + radius * angle.sin())
    };
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::Pentagon,
        &[
            vertex(90.0),
            vertex(162.0),
            vertex(234.0),
            vertex(306.0),
            vertex(18.0),
        ],
        "BALLOON: wrote item 7 as a 5 mm paper pentagon outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn flag_triangle_balloon_writes_three_closed_edges_and_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::FlagTriangle,
        &[(30.0, 195.0), (40.0, 200.0), (30.0, 205.0)],
        "BALLOON: wrote item 7 as a 5 mm paper flag_triangle outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn box_balloon_writes_four_rectangle_edges_and_centered_text() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    assert_outline(
        &mut app,
        &mut session,
        crate::BalloonShape::Box,
        &[(30.0, 197.5), (40.0, 197.5), (40.0, 202.5), (30.0, 202.5)],
        "BALLOON: wrote item 7 as a 5 mm paper box outline at (35 , 200); leaders, \
         associative BOM links and a symbol library are NOT IMPLEMENTED",
    );
}

#[test]
fn box_leaders_start_on_the_rectangle_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let cases = [
        ([80.0, 200.0], (40.0, 200.0)),
        ([35.0, 260.0], (35.0, 202.5)),
        ([0.0, 200.0], (30.0, 200.0)),
        ([35.0, 140.0], (35.0, 197.5)),
        ([80.0, 220.0], (40.0, 200.0 + 20.0 / 9.0)),
        ([80.0, 180.0], (40.0, 200.0 - 20.0 / 9.0)),
    ];
    for (target, rim) in cases {
        let outcome = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some(target),
            crate::BalloonShape::Box,
        )
        .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            8,
            "four outline rows, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "box leader starts on the rectangle: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains("mm paper box outline")
                && message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn circular_split_line_balloon_writes_circle_line_and_centered_text() {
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
        crate::BalloonShape::CircularSplitLine,
    )
    .expect("circular split line balloon");
    assert_eq!(
        outcome.objects.len(),
        3,
        "the circle, its diameter line and one item text"
    );
    let entities = created_entities(&app, &outcome);
    for row in &entities {
        assert_eq!(row.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(row.layer, LayerId(0));
        assert_eq!(row.draw_order, SYMBOL_ORDER);
    }
    assert_eq!(entities[0].object.type_key, "AcDbCircle");
    let SemanticGeometry::Circle {
        center,
        normal,
        radius,
    } = &entities[0].geometry
    else {
        panic!("the outline row is a CIRCLE: {:?}", entities[0]);
    };
    assert!(close((center.x, center.y), (35.0, 200.0)));
    assert!(center.z.abs() < 1e-9);
    assert!(close((normal.x, normal.y), (0.0, 0.0)));
    assert!((normal.z - 1.0).abs() < 1e-9);
    assert!((radius - 5.0).abs() < 1e-9);
    assert_eq!(entities[1].object.type_key, "AcDbLine");
    let (start, end) = line_points(&entities[1]);
    assert!(close(start, (30.0, 200.0)), "{start:?}");
    assert!(close(end, (40.0, 200.0)), "{end:?}");
    assert_eq!(entities[2].object.type_key, "AcDbText");
    let (label, position, height) = text_row(&entities[2]);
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
        "BALLOON: wrote item 7 as a 5 mm paper circular_split_line outline at (35 , 200); \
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
fn polygon_leaders_start_at_the_exact_outline_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let half = 5.0 / 2.0_f64.sqrt();
    let cases = [
        (
            crate::BalloonShape::Square,
            [80.0, 220.0],
            (35.0 + half, 200.0 + half * 20.0 / 45.0),
            8,
        ),
        (
            crate::BalloonShape::Square,
            [65.0, 230.0],
            (35.0 + half, 200.0 + half),
            8,
        ),
        (
            crate::BalloonShape::Triangle,
            [35.0, 260.0],
            (35.0, 205.0),
            7,
        ),
        (
            crate::BalloonShape::Triangle,
            [80.0, 200.0],
            (35.0 + 5.0 / 3.0_f64.sqrt(), 200.0),
            7,
        ),
        (
            crate::BalloonShape::Hexagon,
            [35.0, 260.0],
            (35.0, 200.0 + 2.5 * 3.0_f64.sqrt()),
            10,
        ),
        (
            crate::BalloonShape::Hexagon,
            [80.0, 200.0],
            (40.0, 200.0),
            10,
        ),
        (
            crate::BalloonShape::Pentagon,
            [35.0, 260.0],
            (35.0, 205.0),
            9,
        ),
        (
            crate::BalloonShape::Pentagon,
            [
                35.0 + 10.0 * 162.0_f64.to_radians().cos(),
                200.0 + 10.0 * 162.0_f64.to_radians().sin(),
            ],
            (
                35.0 + 5.0 * 162.0_f64.to_radians().cos(),
                200.0 + 5.0 * 162.0_f64.to_radians().sin(),
            ),
            9,
        ),
        (
            crate::BalloonShape::Pentagon,
            [80.0, 200.0],
            (
                35.0 + 5.0 * (std::f64::consts::PI / 5.0).cos()
                    / (std::f64::consts::PI / 10.0).cos(),
                200.0,
            ),
            9,
        ),
    ];
    for (shape, target, rim, expected_rows) in cases {
        let outcome = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            expected_rows,
            "{shape:?}: outline rows, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "{shape:?} leader starts on the outline: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("mm paper {} outline", shape.as_token())),
            "{message}"
        );
        assert!(
            message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn diamond_and_flag_leaders_start_at_the_exact_outline_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let cases = [
        (
            crate::BalloonShape::Diamond,
            [80.0, 200.0],
            (40.0, 200.0),
            8,
        ),
        (
            crate::BalloonShape::Diamond,
            [35.0, 260.0],
            (35.0, 205.0),
            8,
        ),
        (
            crate::BalloonShape::Diamond,
            [80.0, 220.0],
            (35.0 + 45.0 / 13.0, 200.0 + 20.0 / 13.0),
            8,
        ),
        (crate::BalloonShape::Flag, [80.0, 200.0], (37.75, 200.0), 9),
        (crate::BalloonShape::Flag, [35.0, 260.0], (35.0, 205.0), 9),
        (crate::BalloonShape::Flag, [0.0, 200.0], (30.0, 200.0), 9),
        (crate::BalloonShape::Flag, [35.0, 140.0], (35.0, 195.0), 9),
        (
            crate::BalloonShape::Flag,
            [75.0, 220.0],
            (35.0 + 110.0 / 31.0, 200.0 + 55.0 / 31.0),
            9,
        ),
        (crate::BalloonShape::Flag, [55.0, 240.0], (37.5, 205.0), 9),
    ];
    for (shape, target, rim, expected_rows) in cases {
        let outcome = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            expected_rows,
            "{shape:?}: outline rows, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "{shape:?} leader starts on the outline: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("mm paper {} outline", shape.as_token())),
            "{message}"
        );
        assert!(
            message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn flag_triangle_leaders_start_at_the_exact_outline_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let cases = [
        (
            crate::BalloonShape::FlagTriangle,
            [80.0, 200.0],
            (40.0, 200.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [0.0, 200.0],
            (30.0, 200.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [35.0, 260.0],
            (35.0, 202.5),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [35.0, 140.0],
            (35.0, 197.5),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [75.0, 220.0],
            (37.5, 201.25),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [55.0, 220.0],
            (35.0 + 5.0 / 3.0, 200.0 + 5.0 / 3.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [55.0, 240.0],
            (36.0, 202.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [75.0, 180.0],
            (37.5, 198.75),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [15.0, 180.0],
            (30.0, 195.0),
            7,
        ),
    ];
    for (shape, target, rim, expected_rows) in cases {
        let outcome = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            expected_rows,
            "{shape:?}: three outline rows, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "{shape:?} leader starts on the outline: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("mm paper {} outline", shape.as_token())),
            "{message}"
        );
        assert!(
            message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn circular_split_line_leaders_start_on_the_circle_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let cases = [
        ([80.0, 200.0], "(80 , 200)"),
        ([35.0, 260.0], "(35 , 260)"),
        ([80.0, 220.0], "(80 , 220)"),
        ([0.0, 200.0], "(0 , 200)"),
    ];
    for (target, target_text) in cases {
        let outcome = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some(target),
            crate::BalloonShape::CircularSplitLine,
        )
        .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            6,
            "circle, diameter, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        assert_eq!(entities[0].object.type_key, "AcDbCircle");
        assert_eq!(entities[1].object.type_key, "AcDbLine");
        assert_eq!(entities[2].object.type_key, "AcDbText");
        assert_eq!(entities[3].draw_order, LEADER_ORDER);
        assert_eq!(entities[4].draw_order, ARROW_ORDER);
        assert_eq!(entities[5].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[3]);
        let distance = (target[0] - 35.0).hypot(target[1] - 200.0);
        let rim = (
            35.0 + 5.0 * (target[0] - 35.0) / distance,
            200.0 + 5.0 * (target[1] - 200.0) / distance,
        );
        assert!(
            close(start, rim),
            "leader starts on the circle rim: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        assert_eq!(
            outcome.diagnostics[0].message,
            format!(
                "BALLOON: wrote item 7 as a 5 mm paper circular_split_line outline at \
                 (35 , 200) with a leader line and V arrow to {target_text}; associative \
                 BOM links and a symbol library are NOT IMPLEMENTED"
            )
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let half = 5.0 / 2.0_f64.sqrt();
    for (shape, target, detail) in [
        (crate::BalloonShape::Square, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Triangle, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Hexagon, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Diamond, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Flag, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Pentagon, [35.0, 200.0], "centre"),
        (crate::BalloonShape::FlagTriangle, [35.0, 200.0], "centre"),
        (
            crate::BalloonShape::CircularSplitLine,
            [35.0, 200.0],
            "centre",
        ),
        (crate::BalloonShape::Box, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Square, [35.0 + half, 200.0], "rim"),
        (crate::BalloonShape::Triangle, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Hexagon, [40.0, 200.0], "rim"),
        (crate::BalloonShape::Diamond, [40.0, 200.0], "rim"),
        (crate::BalloonShape::Diamond, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Flag, [30.0, 200.0], "rim"),
        (crate::BalloonShape::Flag, [37.75, 200.0], "rim"),
        (crate::BalloonShape::Flag, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Pentagon, [35.0, 205.0], "rim"),
        (crate::BalloonShape::FlagTriangle, [40.0, 200.0], "rim"),
        (crate::BalloonShape::FlagTriangle, [30.0, 200.0], "rim"),
        (crate::BalloonShape::FlagTriangle, [35.0, 202.5], "rim"),
        (crate::BalloonShape::CircularSplitLine, [40.0, 200.0], "rim"),
        (crate::BalloonShape::CircularSplitLine, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Box, [40.0, 200.0], "rim"),
        (crate::BalloonShape::Box, [35.0, 202.5], "rim"),
        (crate::BalloonShape::Box, [30.0, 197.5], "rim"),
    ] {
        let error = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect_err("refused leader");
        let text = format!("{error}");
        assert!(text.contains("drawing.symbol_position"), "{text}");
        assert!(text.contains(detail), "{shape:?} {target:?}: {text}");
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn polygon_balloons_keep_the_existing_sheet_item_and_layer_gates() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let shape = crate::BalloonShape::Hexagon;
    for (item, x, y, code) in [
        (0, 35.0, 200.0, "drawing.balloon_item"),
        (7, f64::NAN, 200.0, "drawing.symbol_position"),
        (7, 35.0, f64::INFINITY, "drawing.symbol_position"),
    ] {
        let error = run_shape(&mut app, &mut session, item, x, y, None, shape)
            .expect_err("refused operand");
        assert!(format!("{error}").contains(code), "{error}");
    }
    session.active_space = SpaceId::Model;
    let error =
        run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape).expect_err("model space");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
    session.active_space = SpaceId::Paper(LayoutId(1));
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);

    let (mut app, mut session) = sheet_without_layer_zero();
    let error =
        run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape).expect_err("no layer 0");
    assert!(
        format!("{error}").contains("drawing.missing_layer"),
        "{error}"
    );
}

#[test]
fn circle_shape_keeps_the_default_circle_geometry_and_message() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = run_shape(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        Some([80.0, 220.0]),
        crate::BalloonShape::Circle,
    )
    .expect("circle balloon");
    assert_eq!(outcome.objects.len(), 5);
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities[0].object.type_key, "AcDbCircle");
    assert_eq!(entities[1].object.type_key, "AcDbText");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 5 mm paper circle at (35 , 200) with a leader line \
         and V arrow to (80 , 220); associative BOM links and a symbol library are NOT \
         IMPLEMENTED"
    );
    assert_eq!(
        crate::BalloonShape::from_token("square"),
        Some(crate::BalloonShape::Square)
    );
    assert_eq!(
        crate::BalloonShape::from_token("HEXAGON"),
        Some(crate::BalloonShape::Hexagon)
    );
    assert_eq!(
        crate::BalloonShape::from_token("pentagon"),
        Some(crate::BalloonShape::Pentagon)
    );
    assert_eq!(
        crate::BalloonShape::from_token("PENTAGON"),
        Some(crate::BalloonShape::Pentagon)
    );
    assert_eq!(crate::BalloonShape::default(), crate::BalloonShape::Circle);
    assert_eq!(crate::BalloonShape::Triangle.as_token(), "triangle");
    assert_eq!(
        crate::BalloonShape::from_token("diamond"),
        Some(crate::BalloonShape::Diamond)
    );
    assert_eq!(
        crate::BalloonShape::from_token("FLAG"),
        Some(crate::BalloonShape::Flag)
    );
    assert_eq!(crate::BalloonShape::Diamond.as_token(), "diamond");
    assert_eq!(crate::BalloonShape::Flag.as_token(), "flag");
    assert_eq!(crate::BalloonShape::Pentagon.as_token(), "pentagon");
    assert_eq!(
        crate::BalloonShape::from_token("FLAG_TRIANGLE"),
        Some(crate::BalloonShape::FlagTriangle)
    );
    assert_eq!(
        crate::BalloonShape::from_token("flag_triangle"),
        Some(crate::BalloonShape::FlagTriangle)
    );
    assert_eq!(
        crate::BalloonShape::FlagTriangle.as_token(),
        "flag_triangle"
    );
    assert_eq!(
        crate::BalloonShape::from_token("CIRCULAR_SPLIT_LINE"),
        Some(crate::BalloonShape::CircularSplitLine)
    );
    assert_eq!(
        crate::BalloonShape::from_token("circular_split_line"),
        Some(crate::BalloonShape::CircularSplitLine)
    );
    assert_eq!(
        crate::BalloonShape::from_token("CiRcUlAr_SpLiT_LiNe"),
        Some(crate::BalloonShape::CircularSplitLine)
    );
    assert_eq!(
        crate::BalloonShape::CircularSplitLine.as_token(),
        "circular_split_line"
    );
    assert_eq!(
        crate::BalloonShape::from_token("BOX"),
        Some(crate::BalloonShape::Box)
    );
    assert_eq!(
        crate::BalloonShape::from_token("box"),
        Some(crate::BalloonShape::Box)
    );
    assert_eq!(
        crate::BalloonShape::from_token("BoX"),
        Some(crate::BalloonShape::Box)
    );
    assert_eq!(crate::BalloonShape::Box.as_token(), "box");
    assert_eq!(crate::BalloonShape::from_token("BOXS"), None);
    assert_eq!(crate::BalloonShape::from_token("BOXES"), None);
}
