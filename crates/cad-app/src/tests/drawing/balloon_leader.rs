//! `BALLOON <item> <x> <y> [LEADER <tx> <ty>]`: the optional static paper
//! leader (a LINE from the circle rim to the target plus a two-leg V arrowhead).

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

fn balloon(
    app: &mut Application,
    session: &mut SessionState,
    item: u32,
    x: f64,
    y: f64,
    leader: Option<[f64; 2]>,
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
                shape: crate::BalloonShape::Circle,
                size: None,
            }),
        },
    )
}

fn symbol_band_entities(app: &Application) -> Vec<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(LayoutId(1))
                && (SYMBOL_ORDER..=ARROW_ORDER + 1).contains(&entity.draw_order)
        })
        .cloned()
        .collect()
}

fn entity<'a>(drawing: &'a cad_db::DrawingDatabase, id: &ObjectId) -> &'a DbEntity {
    drawing
        .entity(EntityId(id.0))
        .expect("created entity is present")
}

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("a leader row is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn close(pair: (f64, f64), expected: (f64, f64)) -> bool {
    (pair.0 - expected.0).abs() < 1e-9 && (pair.1 - expected.1).abs() < 1e-9
}

#[test]
fn balloon_without_leader_keeps_the_old_circle_text_and_diagnostic() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = balloon(&mut app, &mut session, 7, 35.0, 200.0, None).expect("balloon");
    assert_eq!(outcome.objects.len(), 2, "one circle and one text");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| entity(&drawing, id))
        .collect();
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
        panic!("the first row is the balloon circle");
    };
    assert!((center.x - 35.0).abs() < 1e-9 && (center.y - 200.0).abs() < 1e-9);
    assert!((radius - 5.0).abs() < 1e-9);
    assert!((normal.z - 1.0).abs() < 1e-9);
    assert_eq!(entities[1].object.type_key, "AcDbText");
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entities[1].geometry
    else {
        panic!("the second row is the item text");
    };
    assert_eq!(text, "7");
    assert!((position.x - 35.0).abs() < 1e-9 && (position.y - 200.0).abs() < 1e-9);
    assert!((height - 3.0).abs() < 1e-9);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 5 mm paper circle at (35 , 200); leaders, associative BOM \
         links and a symbol library are NOT IMPLEMENTED"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(drawing.entity(EntityId(id.0)).is_none());
    }
    assert!(symbol_band_entities(&app).is_empty());
}

#[test]
fn balloon_leader_adds_rim_line_and_v_arrowhead_in_one_undo_step() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = balloon(&mut app, &mut session, 7, 35.0, 200.0, Some([80.0, 220.0]))
        .expect("leader balloon");
    assert_eq!(
        outcome.objects.len(),
        5,
        "circle, item text, leader LINE and two arrow legs"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| entity(&drawing, id))
        .collect();
    for row in &entities {
        assert_eq!(row.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(row.layer, LayerId(0));
    }
    assert_eq!(entities[0].object.type_key, "AcDbCircle");
    assert_eq!(entities[1].object.type_key, "AcDbText");
    assert_eq!(entities[2].object.type_key, "AcDbLine");
    assert_eq!(entities[3].object.type_key, "AcDbLine");
    assert_eq!(entities[4].object.type_key, "AcDbLine");
    assert_eq!(entities[0].draw_order, SYMBOL_ORDER, "circle band");
    assert_eq!(entities[1].draw_order, SYMBOL_ORDER, "text band");
    assert_eq!(entities[2].draw_order, LEADER_ORDER, "leader line band");
    assert_eq!(entities[3].draw_order, ARROW_ORDER, "first arrow leg");
    assert_eq!(entities[4].draw_order, ARROW_ORDER + 1, "second arrow leg");

    let center = (35.0_f64, 200.0_f64);
    let target = (80.0_f64, 220.0_f64);
    let distance = (target.0 - center.0).hypot(target.1 - center.1);
    let rim = (
        center.0 + 5.0 * (target.0 - center.0) / distance,
        center.1 + 5.0 * (target.1 - center.1) / distance,
    );
    let (start, end) = line_points(entities[2]);
    assert!(close(start, rim), "the leader starts on the rim: {start:?}");
    assert!(close(end, target), "the leader ends on the target: {end:?}");

    let arm = (rim.0 - target.0).hypot(rim.1 - target.1);
    let anchor = ((rim.0 - target.0) / arm, (rim.1 - target.1) / arm);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (row, sign) in [(entities[3], 1.0_f64), (entities[4], -1.0_f64)] {
        let (start, end) = line_points(row);
        assert!(close(start, target), "an arrow leg starts at the target");
        let s = sign * sin;
        let expected = (
            target.0 + 3.0 * (anchor.0 * cos - anchor.1 * s),
            target.1 + 3.0 * (anchor.0 * s + anchor.1 * cos),
        );
        assert!(
            close(end, expected),
            "arrow leg {sign} ends at {expected:?}, got {end:?}"
        );
    }

    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("with a leader line and V arrow to (80 , 220)"),
        "{message}"
    );
    assert!(!message.contains("leaders, associative"), "{message}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a leader balloon is still one transaction"
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "one undo removes row {id:?}"
        );
    }
    assert!(symbol_band_entities(&app).is_empty());
}

#[test]
fn balloon_leader_refuses_non_finite_coincident_or_rim_targets_without_writing() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (leader, detail) in [
        (Some([f64::NAN, 220.0]), "finite"),
        (Some([80.0, f64::INFINITY]), "finite"),
        (Some([f64::NEG_INFINITY, 220.0]), "finite"),
        (Some([35.0, 200.0]), "centre"),
        (Some([35.0 + 5e-10, 200.0]), "centre"),
        (Some([40.0, 200.0]), "rim"),
    ] {
        let error =
            balloon(&mut app, &mut session, 7, 35.0, 200.0, leader).expect_err("refused leader");
        let text = format!("{error}");
        assert!(
            text.contains("drawing.symbol_position"),
            "{leader:?}: {text}"
        );
        assert!(text.contains(detail), "{leader:?}: {text}");
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "refused leaders change nothing"
    );
    assert!(symbol_band_entities(&app).is_empty());
}

#[test]
fn balloons_with_and_without_leaders_coexist_without_order_conflicts() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = balloon(&mut app, &mut session, 1, 35.0, 200.0, None).expect("plain balloon");
    assert_eq!(plain.objects.len(), 2);
    let led = balloon(&mut app, &mut session, 2, 60.0, 200.0, Some([90.0, 230.0]))
        .expect("leader balloon");
    assert_eq!(led.objects.len(), 5);
    let entities = symbol_band_entities(&app);
    assert_eq!(entities.len(), 7);
    let count = |order: i64| {
        entities
            .iter()
            .filter(|row| row.draw_order == order)
            .count()
    };
    assert_eq!(count(SYMBOL_ORDER), 4, "two circles and two item texts");
    assert_eq!(count(LEADER_ORDER), 1, "one leader line");
    assert_eq!(count(ARROW_ORDER), 1, "one first arrow leg");
    assert_eq!(count(ARROW_ORDER + 1), 1, "one second arrow leg");
    execute(&mut app, &mut session, CommandId::Undo);
    let remaining = symbol_band_entities(&app);
    assert_eq!(
        remaining.len(),
        2,
        "one undo removes only the leader balloon"
    );
    assert!(remaining.iter().all(|row| row.draw_order == SYMBOL_ORDER));
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(symbol_band_entities(&app).is_empty());
}
