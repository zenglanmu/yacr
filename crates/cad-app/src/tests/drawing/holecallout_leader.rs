//! `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: the optional explicit
//! static paper leader (a LINE from the text origin to the target plus a
//! two-leg V arrowhead), written in the 851..=853 band; without a leader the
//! old fixed 12 x 8 mm tail and diagnostic stay verbatim.

use super::*;
use crate::tests::inquiry::app_from_builder;

const SYMBOL_ORDER: i64 = 810;
const LEADER_ORDER: i64 = 851;
const ARROW_ORDER: i64 = 852;

fn holecallout_app() -> (Application, SessionState) {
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

fn holecallout(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    leader: Option<[f64; 2]>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::HoleCallout,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::HoleCallout(crate::HoleCalloutInput {
                x,
                y,
                text: text.into(),
                leader,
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
fn holecallout_without_leader_keeps_the_old_text_leader_and_diagnostic() {
    let (mut app, mut session) = holecallout_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = holecallout(&mut app, &mut session, 40.0, 200.0, "2X 10 THRU", None)
        .expect("hole callout");
    assert_eq!(outcome.objects.len(), 2, "one text and one fixed leader");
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
    assert_eq!(entities[0].object.type_key, "AcDbText");
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entities[0].geometry
    else {
        panic!("the first row is the hole-callout text");
    };
    assert_eq!(text, "2X 10 THRU");
    assert!((position.x - 40.0).abs() < 1e-9 && (position.y - 200.0).abs() < 1e-9);
    assert!((height - 3.5).abs() < 1e-9, "3.5 mm paper text");
    assert_eq!(entities[1].object.type_key, "AcDbLine");
    let (start, end) = line_points(entities[1]);
    assert!(close(start, (40.0, 200.0)), "{start:?}");
    assert!(close(end, (52.0, 208.0)), "the old fixed 12 x 8 tail");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.holecallout_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "HOLECALLOUT: wrote a 3.5 mm hole-callout text and a 12 x 8 mm leader at \
         (40 , 200); arrowheads, associative hole links and symbol-library frames \
         are NOT IMPLEMENTED"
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
fn holecallout_leader_adds_an_explicit_line_and_v_arrowhead_in_one_undo_step() {
    let (mut app, mut session) = holecallout_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = holecallout(
        &mut app,
        &mut session,
        40.0,
        200.0,
        "2X 10 THRU",
        Some([100.0, 220.0]),
    )
    .expect("leader hole callout");
    assert_eq!(
        outcome.objects.len(),
        4,
        "text, explicit leader LINE and two arrow legs"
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
    assert_eq!(entities[0].object.type_key, "AcDbText", "hole-callout text");
    assert_eq!(entities[1].object.type_key, "AcDbLine", "leader line");
    assert_eq!(entities[2].object.type_key, "AcDbLine", "first arrow leg");
    assert_eq!(entities[3].object.type_key, "AcDbLine", "second arrow leg");
    assert_eq!(entities[0].draw_order, SYMBOL_ORDER, "text band");
    assert_eq!(entities[1].draw_order, LEADER_ORDER, "leader line band");
    assert_eq!(entities[2].draw_order, ARROW_ORDER, "first arrow leg");
    assert_eq!(entities[3].draw_order, ARROW_ORDER + 1, "second arrow leg");

    let origin = (40.0_f64, 200.0_f64);
    let target = (100.0_f64, 220.0_f64);
    let (start, end) = line_points(entities[1]);
    assert!(
        close(start, origin),
        "the explicit leader starts at the text origin: {start:?}"
    );
    assert!(close(end, target), "the leader ends on the target: {end:?}");

    let arm = (origin.0 - target.0).hypot(origin.1 - target.1);
    let direction = ((origin.0 - target.0) / arm, (origin.1 - target.1) / arm);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (row, sign) in [(entities[2], 1.0_f64), (entities[3], -1.0_f64)] {
        let (start, end) = line_points(row);
        assert!(close(start, target), "an arrow leg starts at the target");
        let s = sign * sin;
        let expected = (
            target.0 + 3.0 * (direction.0 * cos - direction.1 * s),
            target.1 + 3.0 * (direction.0 * s + direction.1 * cos),
        );
        assert!(
            close(end, expected),
            "arrow leg {sign} ends at {expected:?}, got {end:?}"
        );
    }

    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.holecallout_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "HOLECALLOUT: wrote a 3.5 mm hole-callout text and a leader line with V arrow \
         to (100 , 220) at (40 , 200); associative hole links and symbol-library \
         frames are NOT IMPLEMENTED"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a leader hole callout is still one transaction"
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
fn holecallout_leader_refuses_non_finite_or_coincident_targets_without_writing() {
    let (mut app, mut session) = holecallout_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    for (leader, detail) in [
        (
            Some([f64::NAN, 220.0]),
            "HOLECALLOUT leader coordinates must be finite",
        ),
        (
            Some([100.0, f64::INFINITY]),
            "HOLECALLOUT leader coordinates must be finite",
        ),
        (
            Some([f64::NEG_INFINITY, 220.0]),
            "HOLECALLOUT leader coordinates must be finite",
        ),
        (
            Some([40.0, 200.0]),
            "HOLECALLOUT leader target must differ from the hole-callout text origin",
        ),
        (
            Some([40.0 + 5e-10, 200.0]),
            "HOLECALLOUT leader target must differ from the hole-callout text origin",
        ),
        (
            Some([40.0, 200.0 + 5e-10]),
            "HOLECALLOUT leader target must differ from the hole-callout text origin",
        ),
    ] {
        let error = holecallout(&mut app, &mut session, 40.0, 200.0, "2X 10 THRU", leader)
            .expect_err("refused leader");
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
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        before_entities
    );
    assert!(symbol_band_entities(&app).is_empty());
}

#[test]
fn holecallouts_with_and_without_leaders_coexist_without_order_conflicts() {
    let (mut app, mut session) = holecallout_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = holecallout(&mut app, &mut session, 35.0, 200.0, "M6", None)
        .expect("plain hole callout");
    assert_eq!(plain.objects.len(), 2);
    let led = holecallout(
        &mut app,
        &mut session,
        60.0,
        200.0,
        "M8",
        Some([100.0, 220.0]),
    )
    .expect("leader hole callout");
    assert_eq!(led.objects.len(), 4);
    let entities = symbol_band_entities(&app);
    assert_eq!(entities.len(), 6);
    let count = |order: i64| {
        entities
            .iter()
            .filter(|row| row.draw_order == order)
            .count()
    };
    assert_eq!(count(SYMBOL_ORDER), 3, "two texts and one fixed leader");
    assert_eq!(count(LEADER_ORDER), 1, "one explicit leader line");
    assert_eq!(count(ARROW_ORDER), 1, "one first arrow leg");
    assert_eq!(count(ARROW_ORDER + 1), 1, "one second arrow leg");
    execute(&mut app, &mut session, CommandId::Undo);
    let remaining = symbol_band_entities(&app);
    assert_eq!(
        remaining.len(),
        2,
        "one undo removes only the leader hole callout"
    );
    assert!(remaining.iter().all(|row| row.draw_order == SYMBOL_ORDER));
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(symbol_band_entities(&app).is_empty());
}
