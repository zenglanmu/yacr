//! `BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH` and `HOLECALLOUT`:
//! paper-space drawing annotations.

use super::*;
use crate::tests::inquiry::app_from_builder;

const SYMBOL_ORDER: i64 = 810;

fn symbols_app() -> (Application, SessionState) {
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

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    let id = match &payload {
        CommandPayload::Balloon(_) => CommandId::Balloon,
        CommandPayload::DatumFeature(_) => CommandId::DatumFeature,
        CommandPayload::GeomTol(_) => CommandId::GeomTol,
        CommandPayload::SurfaceFinish(_) => CommandId::SurfaceFinish,
        CommandPayload::HoleCallout(_) => CommandId::HoleCallout,
        _ => panic!("not a symbol payload"),
    };
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn symbol_entities(app: &Application) -> Vec<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| {
            entity.draw_order == SYMBOL_ORDER && entity.space == SpaceId::Paper(LayoutId(1))
        })
        .cloned()
        .collect()
}

fn balloon(item: u32, x: f64, y: f64) -> CommandPayload {
    CommandPayload::Balloon(crate::BalloonInput {
        item,
        x,
        y,
        leader: None,
        shape: crate::BalloonShape::Circle,
        size: None,
    })
}

fn datum(letter: &str, x: f64, y: f64) -> CommandPayload {
    CommandPayload::DatumFeature(crate::DatumFeatureInput {
        letter: letter.into(),
        x,
        y,
        leader: None,
    })
}

fn geomtol(x: f64, y: f64, text: &str) -> CommandPayload {
    CommandPayload::GeomTol(crate::GeomTolInput {
        x,
        y,
        text: text.into(),
        leader: None,
    })
}

fn surface(x: f64, y: f64, text: &str) -> CommandPayload {
    CommandPayload::SurfaceFinish(crate::SurfaceFinishInput {
        x,
        y,
        text: text.into(),
        leader: None,
    })
}

fn hole(x: f64, y: f64, text: &str) -> CommandPayload {
    CommandPayload::HoleCallout(crate::HoleCalloutInput {
        x,
        y,
        text: text.into(),
        leader: None,
    })
}

#[test]
fn balloon_writes_one_circle_and_item_text_on_layer_zero() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    run(&mut app, &mut session, balloon(7, 35.0, 200.0)).expect("balloon");

    let entities = symbol_entities(&app);
    assert_eq!(entities.len(), 2, "one circle and one text");
    assert!(entities.iter().all(|entity| entity.layer == LayerId(0)));
    assert!(entities
        .iter()
        .all(|entity| entity.space == SpaceId::Paper(LayoutId(1))));
    let circle = entities
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. }))
        .expect("a circle");
    let SemanticGeometry::Circle {
        center,
        normal,
        radius,
    } = &circle.geometry
    else {
        unreachable!()
    };
    assert!((center.x - 35.0).abs() < 1e-9 && (center.y - 200.0).abs() < 1e-9);
    assert!((radius - 5.0).abs() < 1e-9);
    assert!((normal.z - 1.0).abs() < 1e-9);
    let text = entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } => Some((text, position)),
            _ => None,
        })
        .expect("the item text");
    assert_eq!(text.0, "7");
    assert!((text.1.x - 35.0).abs() < 1e-9 && (text.1.y - 200.0).abs() < 1e-9);

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(symbol_entities(&app).is_empty(), "undo removes the balloon");
}

#[test]
fn datumfeature_writes_a_square_frame_and_letter_on_layer_zero() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    run(&mut app, &mut session, datum("A", 60.0, 200.0)).expect("datum feature");

    let entities = symbol_entities(&app);
    assert_eq!(entities.len(), 5, "four frame lines and one letter");
    assert!(entities.iter().all(|entity| entity.layer == LayerId(0)));
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let mut letter = None;
    for entity in &entities {
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                xs.extend([start.x, end.x]);
                ys.extend([start.y, end.y]);
            }
            SemanticGeometry::Text { text, .. } => letter = Some(text.clone()),
            _ => panic!("a datum frame is lines and text"),
        }
    }
    let min_x = xs.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_x = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let min_y = ys.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_y = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    assert!((min_x - 57.0).abs() < 1e-9 && (max_x - 63.0).abs() < 1e-9);
    assert!((min_y - 197.0).abs() < 1e-9 && (max_y - 203.0).abs() < 1e-9);
    assert_eq!(letter.as_deref(), Some("A"));
}

#[test]
fn geomtol_writes_a_sized_frame_and_spaced_text_in_one_step() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    run(&mut app, &mut session, geomtol(60.0, 200.0, "0.1 A")).expect("geomtol");

    let entities = symbol_entities(&app);
    assert_eq!(entities.len(), 5, "four frame lines and the text");
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut text = None;
    for entity in &entities {
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                min_x = min_x.min(start.x).min(end.x);
                max_x = max_x.max(start.x).max(end.x);
                min_y = min_y.min(start.y).min(end.y);
                max_y = max_y.max(start.y).max(end.y);
            }
            SemanticGeometry::Text { text: value, .. } => text = Some(value.clone()),
            _ => panic!("a feature-control frame is lines and text"),
        }
    }
    // Five characters × 2.4 mm = 12 mm wide, 5 mm tall, centred on (60, 200).
    assert!((min_x - 54.0).abs() < 1e-9 && (max_x - 66.0).abs() < 1e-9);
    assert!((min_y - 197.5).abs() < 1e-9 && (max_y - 202.5).abs() < 1e-9);
    assert_eq!(text.as_deref(), Some("0.1 A"));

    let before_undo = symbol_entities(&app).len();
    execute(&mut app, &mut session, CommandId::Undo);
    assert_eq!(before_undo, 5);
    assert!(
        symbol_entities(&app).is_empty(),
        "one undo clears the frame"
    );
}

#[test]
fn symbol_commands_refuse_bad_operands_with_stable_markers() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);

    for (payload, code) in [
        (balloon(0, 35.0, 200.0), "drawing.balloon_item"),
        (datum("a", 35.0, 200.0), "drawing.datum_letter"),
        (datum("ABC", 35.0, 200.0), "drawing.datum_letter"),
        (geomtol(35.0, 200.0, "   "), "drawing.geomtol_text"),
        (balloon(1, f64::NAN, 200.0), "drawing.symbol_position"),
        (datum("A", 35.0, f64::INFINITY), "drawing.symbol_position"),
        (geomtol(f64::NAN, 200.0, "0.1"), "drawing.symbol_position"),
    ] {
        let error = run(&mut app, &mut session, payload).expect_err("refused");
        assert!(format!("{error}").contains(code), "{error}");
    }
    assert!(
        symbol_entities(&app).is_empty(),
        "a refused symbol writes nothing"
    );
}

#[test]
fn symbol_commands_require_paper_space_and_layer_zero() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    session.active_space = SpaceId::Model;
    let error = run(&mut app, &mut session, balloon(1, 35.0, 200.0)).expect_err("model space");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");

    let (mut app, mut session) = sheet_without_layer_zero();
    let error = run(&mut app, &mut session, balloon(1, 35.0, 200.0)).expect_err("no layer 0");
    assert!(
        format!("{error}").contains("drawing.missing_layer"),
        "{error}"
    );
}

#[test]
fn surfacefinish_writes_a_text_and_underline_in_one_step() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    run(&mut app, &mut session, surface(60.0, 200.0, "  Ra 3.2  ")).expect("surface finish");

    let entities = symbol_entities(&app);
    assert_eq!(entities.len(), 2, "one text and one underline");
    assert!(entities.iter().all(|entity| entity.layer == LayerId(0)));
    assert!(entities
        .iter()
        .all(|entity| entity.space == SpaceId::Paper(LayoutId(1))));
    let text = entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => Some((text.clone(), *position, *height)),
            _ => None,
        })
        .expect("the surface-finish text");
    assert_eq!(text.0, "Ra 3.2", "the text tail is trimmed");
    assert!((text.1.x - 60.0).abs() < 1e-9 && (text.1.y - 200.0).abs() < 1e-9);
    assert!((text.2 - 3.5).abs() < 1e-9, "3.5 mm paper text");
    let underline = entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .expect("the underline");
    assert!((underline.0.x - 60.0).abs() < 1e-9 && (underline.0.y - 198.8).abs() < 1e-9);
    assert!((underline.1.x - 68.0).abs() < 1e-9 && (underline.1.y - 198.8).abs() < 1e-9);

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(
        symbol_entities(&app).is_empty(),
        "one undo clears the text and underline"
    );
}

#[test]
fn holecallout_writes_a_text_and_leader_in_one_step() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    run(&mut app, &mut session, hole(40.0, 200.0, "2X 10 THRU")).expect("hole callout");

    let entities = symbol_entities(&app);
    assert_eq!(entities.len(), 2, "one text and one leader");
    assert!(entities.iter().all(|entity| entity.layer == LayerId(0)));
    assert!(entities
        .iter()
        .all(|entity| entity.space == SpaceId::Paper(LayoutId(1))));
    let text = entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => Some((text.clone(), *position, *height)),
            _ => None,
        })
        .expect("the hole-callout text");
    assert_eq!(text.0, "2X 10 THRU");
    assert!((text.1.x - 40.0).abs() < 1e-9 && (text.1.y - 200.0).abs() < 1e-9);
    assert!((text.2 - 3.5).abs() < 1e-9);
    let leader = entities
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .expect("the leader");
    assert!((leader.0.x - 40.0).abs() < 1e-9 && (leader.0.y - 200.0).abs() < 1e-9);
    assert!((leader.1.x - 52.0).abs() < 1e-9 && (leader.1.y - 208.0).abs() < 1e-9);

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(
        symbol_entities(&app).is_empty(),
        "one undo clears the text and leader"
    );
}

#[test]
fn surface_and_hole_callouts_refuse_bad_operands() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let oversized_surface = "x".repeat(65);
    let oversized_hole = "y".repeat(129);

    for (payload, code) in [
        (surface(35.0, 200.0, "   "), "drawing.surfacefinish_text"),
        (surface(35.0, 200.0, "A\nB"), "drawing.surfacefinish_text"),
        (
            surface(35.0, 200.0, &oversized_surface),
            "drawing.surfacefinish_text",
        ),
        (hole(35.0, 200.0, ""), "drawing.holecallout_text"),
        (hole(35.0, 200.0, "A\tB"), "drawing.holecallout_text"),
        (
            hole(35.0, 200.0, &oversized_hole),
            "drawing.holecallout_text",
        ),
        (
            surface(f64::NAN, 200.0, "Ra 3.2"),
            "drawing.symbol_position",
        ),
        (
            surface(35.0, f64::INFINITY, "Ra 3.2"),
            "drawing.symbol_position",
        ),
        (hole(f64::NAN, 200.0, "2X 10"), "drawing.symbol_position"),
        (
            hole(35.0, f64::INFINITY, "2X 10"),
            "drawing.symbol_position",
        ),
    ] {
        let error = run(&mut app, &mut session, payload).expect_err("refused");
        assert!(format!("{error}").contains(code), "{error}");
    }
    assert!(
        symbol_entities(&app).is_empty(),
        "a refused callout writes nothing"
    );
}

#[test]
fn surface_and_hole_callouts_require_paper_space_and_layer_zero() {
    let (mut app, mut session) = symbols_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    session.active_space = SpaceId::Model;
    for payload in [
        surface(35.0, 200.0, "Ra 3.2"),
        hole(35.0, 200.0, "2X 10 THRU"),
    ] {
        let error = run(&mut app, &mut session, payload).expect_err("model space");
        assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
    }

    let (mut app, mut session) = sheet_without_layer_zero();
    for payload in [
        surface(35.0, 200.0, "Ra 3.2"),
        hole(35.0, 200.0, "2X 10 THRU"),
    ] {
        let error = run(&mut app, &mut session, payload).expect_err("no layer 0");
        assert!(
            format!("{error}").contains("drawing.missing_layer"),
            "{error}"
        );
    }
}
