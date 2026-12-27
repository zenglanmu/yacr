//! `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: the optional static
//! paper leader (a LINE from the square frame edge to the target plus a
//! two-leg V arrowhead), written in the 821..=823 band.

use super::*;
use crate::tests::inquiry::app_from_builder;

const SYMBOL_ORDER: i64 = 810;
const LEADER_ORDER: i64 = 821;
const ARROW_ORDER: i64 = 822;

fn datum_app() -> (Application, SessionState) {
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

fn datum(
    app: &mut Application,
    session: &mut SessionState,
    letter: &str,
    x: f64,
    y: f64,
    leader: Option<[f64; 2]>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DatumFeature,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DatumFeature(crate::DatumFeatureInput {
                letter: letter.into(),
                x,
                y,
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
fn datum_without_leader_keeps_the_old_frame_letter_and_diagnostic() {
    let (mut app, mut session) = datum_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = datum(&mut app, &mut session, "A", 60.0, 200.0, None).expect("datum");
    assert_eq!(outcome.objects.len(), 5, "four frame lines and one letter");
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
    for row in &entities[..4] {
        assert_eq!(row.object.type_key, "AcDbLine");
    }
    assert_eq!(entities[4].object.type_key, "AcDbText");
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for row in &entities[..4] {
        let (start, end) = line_points(*row);
        xs.extend([start.0, end.0]);
        ys.extend([start.1, end.1]);
    }
    let min_x = xs.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_x = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let min_y = ys.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_y = ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    assert!((min_x - 57.0).abs() < 1e-9 && (max_x - 63.0).abs() < 1e-9);
    assert!((min_y - 197.0).abs() < 1e-9 && (max_y - 203.0).abs() < 1e-9);
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entities[4].geometry
    else {
        panic!("the fifth row is the datum letter");
    };
    assert_eq!(text, "A");
    assert!((position.x - 60.0).abs() < 1e-9 && (position.y - 200.0).abs() < 1e-9);
    assert!((height - 3.0).abs() < 1e-9);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.datumfeature_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DATUMFEATURE: wrote a 6 mm square frame for \"A\" at (60 , 200); associative datum \
         targets and a symbol library are NOT IMPLEMENTED"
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
fn datum_leader_adds_frame_edge_line_and_v_arrowhead_in_one_undo_step() {
    let (mut app, mut session) = datum_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = datum(
        &mut app,
        &mut session,
        "A",
        60.0,
        200.0,
        Some([100.0, 220.0]),
    )
    .expect("leader datum");
    assert_eq!(
        outcome.objects.len(),
        8,
        "four frame lines, letter, leader LINE and two arrow legs"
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
    for row in &entities[..4] {
        assert_eq!(row.object.type_key, "AcDbLine", "frame edge");
    }
    assert_eq!(entities[4].object.type_key, "AcDbText", "datum letter");
    assert_eq!(entities[5].object.type_key, "AcDbLine", "leader line");
    assert_eq!(entities[6].object.type_key, "AcDbLine", "first arrow leg");
    assert_eq!(entities[7].object.type_key, "AcDbLine", "second arrow leg");
    for row in &entities[..5] {
        assert_eq!(row.draw_order, SYMBOL_ORDER, "frame and letter band");
    }
    assert_eq!(entities[5].draw_order, LEADER_ORDER, "leader line band");
    assert_eq!(entities[6].draw_order, ARROW_ORDER, "first arrow leg");
    assert_eq!(entities[7].draw_order, ARROW_ORDER + 1, "second arrow leg");

    let center = (60.0_f64, 200.0_f64);
    let target = (100.0_f64, 220.0_f64);
    let distance = (target.0 - center.0).hypot(target.1 - center.1);
    let ux = (target.0 - center.0) / distance;
    let uy = (target.1 - center.1) / distance;
    // The 6 mm square frame has half-size 3, so the ray from its centre meets
    // the boundary at 3 / max(|ux|, |uy|): here the right edge x = 63.
    let reach = 3.0 / ux.abs().max(uy.abs());
    let rim = (center.0 + reach * ux, center.1 + reach * uy);
    assert!(close(rim, (63.0, 201.5)), "frame-edge start: {rim:?}");
    let (start, end) = line_points(entities[5]);
    assert!(
        close(start, rim),
        "the leader starts on the frame edge: {start:?}"
    );
    assert!(close(end, target), "the leader ends on the target: {end:?}");

    let arm = (rim.0 - target.0).hypot(rim.1 - target.1);
    let anchor = ((rim.0 - target.0) / arm, (rim.1 - target.1) / arm);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (row, sign) in [(entities[6], 1.0_f64), (entities[7], -1.0_f64)] {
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
    assert_eq!(outcome.diagnostics[0].code, "drawing.datumfeature_created");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("with a leader line and V arrow to (100 , 220)"),
        "{message}"
    );
    assert!(!message.contains("at (60 , 200); associative"), "{message}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a leader datum is still one transaction"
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
fn datum_leader_refuses_non_finite_coincident_or_frame_edge_targets_without_writing() {
    let (mut app, mut session) = datum_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (leader, detail) in [
        (Some([f64::NAN, 220.0]), "finite"),
        (Some([100.0, f64::INFINITY]), "finite"),
        (Some([f64::NEG_INFINITY, 220.0]), "finite"),
        (Some([60.0, 200.0]), "centre"),
        (Some([60.0 + 5e-10, 200.0]), "centre"),
        (Some([63.0, 200.0]), "edge"),
        (Some([60.0, 203.0]), "edge"),
        (Some([63.0, 203.0]), "edge"),
    ] {
        let error =
            datum(&mut app, &mut session, "A", 60.0, 200.0, leader).expect_err("refused leader");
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
fn datums_with_and_without_leaders_coexist_without_order_conflicts() {
    let (mut app, mut session) = datum_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = datum(&mut app, &mut session, "A", 35.0, 200.0, None).expect("plain datum");
    assert_eq!(plain.objects.len(), 5);
    let led = datum(
        &mut app,
        &mut session,
        "B",
        60.0,
        200.0,
        Some([90.0, 230.0]),
    )
    .expect("leader datum");
    assert_eq!(led.objects.len(), 8);
    let entities = symbol_band_entities(&app);
    assert_eq!(entities.len(), 13);
    let count = |order: i64| {
        entities
            .iter()
            .filter(|row| row.draw_order == order)
            .count()
    };
    assert_eq!(
        count(SYMBOL_ORDER),
        10,
        "two frames (8 lines) and two letters"
    );
    assert_eq!(count(LEADER_ORDER), 1, "one leader line");
    assert_eq!(count(ARROW_ORDER), 1, "one first arrow leg");
    assert_eq!(count(ARROW_ORDER + 1), 1, "one second arrow leg");
    execute(&mut app, &mut session, CommandId::Undo);
    let remaining = symbol_band_entities(&app);
    assert_eq!(remaining.len(), 5, "one undo removes only the leader datum");
    assert!(remaining.iter().all(|row| row.draw_order == SYMBOL_ORDER));
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(symbol_band_entities(&app).is_empty());
}
