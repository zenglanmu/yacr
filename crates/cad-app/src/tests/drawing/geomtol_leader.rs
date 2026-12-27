//! `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: the optional static paper
//! leader (a LINE from the feature-control frame edge to the target plus a
//! two-leg V arrowhead), written in the 831..=833 band.

use super::*;
use crate::tests::inquiry::app_from_builder;

const SYMBOL_ORDER: i64 = 810;
const LEADER_ORDER: i64 = 831;
const ARROW_ORDER: i64 = 832;

fn geomtol_app() -> (Application, SessionState) {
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

fn geomtol(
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
            id: CommandId::GeomTol,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::GeomTol(crate::GeomTolInput {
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

/// The frame half-extents for text `0.1 A`: 5 chars * 2.4 = 12 mm wide
/// (half_w = 6) and 5 mm tall (half_h = 2.5).
const HALF_W: f64 = 6.0;
const HALF_H: f64 = 2.5;

fn expected_rim(center: (f64, f64), target: (f64, f64)) -> (f64, f64) {
    let distance = (target.0 - center.0).hypot(target.1 - center.1);
    let ux = (target.0 - center.0) / distance;
    let uy = (target.1 - center.1) / distance;
    let reach_x = if ux == 0.0 {
        f64::INFINITY
    } else {
        HALF_W / ux.abs()
    };
    let reach_y = if uy == 0.0 {
        f64::INFINITY
    } else {
        HALF_H / uy.abs()
    };
    let reach = reach_x.min(reach_y);
    (center.0 + reach * ux, center.1 + reach * uy)
}

#[test]
fn geomtol_without_leader_keeps_the_old_frame_text_and_diagnostic() {
    let (mut app, mut session) = geomtol_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = geomtol(&mut app, &mut session, 60.0, 200.0, "0.1 A", None).expect("geomtol");
    assert_eq!(outcome.objects.len(), 5, "four frame lines and one text");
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
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for row in &entities[..4] {
        let (start, end) = line_points(row);
        min_x = min_x.min(start.0).min(end.0);
        max_x = max_x.max(start.0).max(end.0);
        min_y = min_y.min(start.1).min(end.1);
        max_y = max_y.max(start.1).max(end.1);
    }
    assert!((min_x - 54.0).abs() < 1e-9 && (max_x - 66.0).abs() < 1e-9);
    assert!((min_y - 197.5).abs() < 1e-9 && (max_y - 202.5).abs() < 1e-9);
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entities[4].geometry
    else {
        panic!("the fifth row is the frame text");
    };
    assert_eq!(text, "0.1 A");
    assert!((position.x - 60.0).abs() < 1e-9 && (position.y - 200.0).abs() < 1e-9);
    assert!((height - 3.0).abs() < 1e-9);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.geomtol_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "GEOMTOL: wrote a 12 x 5 mm feature-control frame at (60 , 200); datum \
         references, compound frames and a symbol library are NOT IMPLEMENTED"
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
fn geomtol_leader_adds_frame_edge_line_and_v_arrowhead_in_one_undo_step() {
    let (mut app, mut session) = geomtol_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = geomtol(
        &mut app,
        &mut session,
        60.0,
        200.0,
        "0.1 A",
        Some([100.0, 220.0]),
    )
    .expect("leader geomtol");
    assert_eq!(
        outcome.objects.len(),
        8,
        "four frame lines, text, leader LINE and two arrow legs"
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
    assert_eq!(entities[4].object.type_key, "AcDbText", "frame text");
    assert_eq!(entities[5].object.type_key, "AcDbLine", "leader line");
    assert_eq!(entities[6].object.type_key, "AcDbLine", "first arrow leg");
    assert_eq!(entities[7].object.type_key, "AcDbLine", "second arrow leg");
    for row in &entities[..5] {
        assert_eq!(row.draw_order, SYMBOL_ORDER, "frame and text band");
    }
    assert_eq!(entities[5].draw_order, LEADER_ORDER, "leader line band");
    assert_eq!(entities[6].draw_order, ARROW_ORDER, "first arrow leg");
    assert_eq!(entities[7].draw_order, ARROW_ORDER + 1, "second arrow leg");

    let center = (60.0_f64, 200.0_f64);
    let target = (100.0_f64, 220.0_f64);
    // The 12 x 5 mm frame has half-extents 6 x 2.5; the ray meets the top edge
    // first, at (65, 202.5).
    let rim = expected_rim(center, target);
    assert!(close(rim, (65.0, 202.5)), "frame-edge start: {rim:?}");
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
    assert_eq!(outcome.diagnostics[0].code, "drawing.geomtol_created");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("with a leader line and V arrow to (100 , 220)"),
        "{message}"
    );
    assert!(!message.contains("at (60 , 200); datum"), "{message}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a leader geomtol is still one transaction"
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
fn geomtol_leader_accepts_an_interior_target_and_starts_from_the_far_edge() {
    let (mut app, mut session) = geomtol_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = geomtol(
        &mut app,
        &mut session,
        60.0,
        200.0,
        "0.1 A",
        Some([62.0, 201.0]),
    )
    .expect("interior target");
    assert_eq!(outcome.objects.len(), 8);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let leader = entity(&drawing, &outcome.objects[5]);
    let (start, end) = line_points(leader);
    let rim = expected_rim((60.0, 200.0), (62.0, 201.0));
    assert!(close(rim, (65.0, 202.5)), "far frame edge: {rim:?}");
    assert!(
        close(start, rim),
        "leader starts on the far edge: {start:?}"
    );
    assert!(close(end, (62.0, 201.0)), "leader ends inside: {end:?}");
    assert_eq!(leader.draw_order, LEADER_ORDER);
}

#[test]
fn geomtol_leader_refuses_non_finite_coincident_or_frame_edge_targets_without_writing() {
    let (mut app, mut session) = geomtol_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (leader, detail) in [
        (Some([f64::NAN, 220.0]), "finite"),
        (Some([100.0, f64::INFINITY]), "finite"),
        (Some([f64::NEG_INFINITY, 220.0]), "finite"),
        (Some([60.0, 200.0]), "centre"),
        (Some([60.0 + 5e-10, 200.0]), "centre"),
        (Some([66.0, 200.0]), "edge"),
        (Some([60.0, 202.5]), "edge"),
        (Some([66.0, 202.5]), "edge"),
    ] {
        let error = geomtol(&mut app, &mut session, 60.0, 200.0, "0.1 A", leader)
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
    assert!(symbol_band_entities(&app).is_empty());
}

#[test]
fn geomtols_with_and_without_leaders_coexist_without_order_conflicts() {
    let (mut app, mut session) = geomtol_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = geomtol(&mut app, &mut session, 35.0, 200.0, "0.1 A", None).expect("plain geomtol");
    assert_eq!(plain.objects.len(), 5);
    let led = geomtol(
        &mut app,
        &mut session,
        60.0,
        200.0,
        "0.1 A",
        Some([100.0, 220.0]),
    )
    .expect("leader geomtol");
    assert_eq!(led.objects.len(), 8);
    let entities = symbol_band_entities(&app);
    assert_eq!(entities.len(), 13);
    let count = |order: i64| {
        entities
            .iter()
            .filter(|row| row.draw_order == order)
            .count()
    };
    assert_eq!(count(SYMBOL_ORDER), 10, "two frames and two texts");
    assert_eq!(count(LEADER_ORDER), 1, "one leader line");
    assert_eq!(count(ARROW_ORDER), 1, "one first arrow leg");
    assert_eq!(count(ARROW_ORDER + 1), 1, "one second arrow leg");
    execute(&mut app, &mut session, CommandId::Undo);
    let remaining = symbol_band_entities(&app);
    assert_eq!(
        remaining.len(),
        5,
        "one undo removes only the leader geomtol"
    );
    assert!(remaining.iter().all(|row| row.draw_order == SYMBOL_ORDER));
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(symbol_band_entities(&app).is_empty());
}
