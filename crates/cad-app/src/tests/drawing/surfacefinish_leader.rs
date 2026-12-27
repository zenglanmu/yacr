//! `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: the optional static
//! paper leader (a LINE from the underline tick's left anchor to the target
//! plus a two-leg V arrowhead), written in the 841..=843 band.

use super::*;
use crate::tests::inquiry::app_from_builder;

const SYMBOL_ORDER: i64 = 810;
const LEADER_ORDER: i64 = 841;
const ARROW_ORDER: i64 = 842;
/// The underline tick starts one `SURFACEFINISH_UNDERLINE_DROP` (1.2 mm) below
/// the text origin; that left end is the leader anchor.
const UNDERLINE_DROP: f64 = 1.2;

fn surfacefinish_app() -> (Application, SessionState) {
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

fn surfacefinish(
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
            id: CommandId::SurfaceFinish,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SurfaceFinish(crate::SurfaceFinishInput {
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
fn surfacefinish_without_leader_keeps_the_old_text_underline_and_diagnostic() {
    let (mut app, mut session) = surfacefinish_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        surfacefinish(&mut app, &mut session, 60.0, 200.0, "  Ra 3.2  ", None).expect("finish");
    assert_eq!(outcome.objects.len(), 2, "one text and one underline");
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
        panic!("the first row is the surface-finish text");
    };
    assert_eq!(text, "Ra 3.2", "the text tail is trimmed");
    assert!((position.x - 60.0).abs() < 1e-9 && (position.y - 200.0).abs() < 1e-9);
    assert!((height - 3.5).abs() < 1e-9, "3.5 mm paper text");
    assert_eq!(entities[1].object.type_key, "AcDbLine");
    let (start, end) = line_points(entities[1]);
    assert!(
        close(start, (60.0, 200.0 - UNDERLINE_DROP)),
        "underline starts at the left anchor: {start:?}"
    );
    assert!(
        close(end, (68.0, 200.0 - UNDERLINE_DROP)),
        "underline is 8 mm long: {end:?}"
    );
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.surfacefinish_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "SURFACEFINISH: wrote a 3.5 mm surface-finish text and its 8 mm underline at \
         (60 , 200); associative surfaces, symbol-library variants and compound frames \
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
fn surfacefinish_leader_adds_underline_anchor_line_and_v_arrowhead_in_one_undo_step() {
    let (mut app, mut session) = surfacefinish_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = surfacefinish(
        &mut app,
        &mut session,
        60.0,
        200.0,
        "Ra 3.2",
        Some([100.0, 220.0]),
    )
    .expect("leader surface-finish");
    assert_eq!(
        outcome.objects.len(),
        5,
        "text, underline, leader LINE and two arrow legs"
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
    assert_eq!(entities[0].object.type_key, "AcDbText", "surface text");
    assert_eq!(entities[1].object.type_key, "AcDbLine", "underline tick");
    assert_eq!(entities[2].object.type_key, "AcDbLine", "leader line");
    assert_eq!(entities[3].object.type_key, "AcDbLine", "first arrow leg");
    assert_eq!(entities[4].object.type_key, "AcDbLine", "second arrow leg");
    for row in &entities[..2] {
        assert_eq!(row.draw_order, SYMBOL_ORDER, "text and underline band");
    }
    assert_eq!(entities[2].draw_order, LEADER_ORDER, "leader line band");
    assert_eq!(entities[3].draw_order, ARROW_ORDER, "first arrow leg");
    assert_eq!(entities[4].draw_order, ARROW_ORDER + 1, "second arrow leg");

    let anchor = (60.0_f64, 200.0 - UNDERLINE_DROP);
    let target = (100.0_f64, 220.0_f64);
    let (start, end) = line_points(entities[2]);
    assert!(
        close(start, anchor),
        "the leader starts at the underline left anchor: {start:?}"
    );
    assert!(close(end, target), "the leader ends on the target: {end:?}");

    let arm = (anchor.0 - target.0).hypot(anchor.1 - target.1);
    let direction = ((anchor.0 - target.0) / arm, (anchor.1 - target.1) / arm);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (row, sign) in [(entities[3], 1.0_f64), (entities[4], -1.0_f64)] {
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
    assert_eq!(outcome.diagnostics[0].code, "drawing.surfacefinish_created");
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("with a leader line and V arrow to (100 , 220)"),
        "{message}"
    );
    assert!(!message.contains("at (60 , 200); associative"), "{message}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "a leader surface-finish is still one transaction"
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
fn surfacefinish_leader_anchor_is_the_underline_left_end_not_the_text_origin() {
    let (mut app, mut session) = surfacefinish_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = surfacefinish(
        &mut app,
        &mut session,
        60.0,
        200.0,
        "Ra 3.2",
        Some([60.0, 200.0]),
    )
    .expect("the text origin is 1.2 mm above the underline anchor");
    assert_eq!(outcome.objects.len(), 5);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let leader = entity(&drawing, &outcome.objects[2]);
    let (start, end) = line_points(leader);
    assert!(
        close(start, (60.0, 200.0 - UNDERLINE_DROP)),
        "the leader starts at the underline left anchor: {start:?}"
    );
    assert!(
        close(end, (60.0, 200.0)),
        "the leader ends at the target: {end:?}"
    );
    assert_eq!(leader.draw_order, LEADER_ORDER);
}

#[test]
fn surfacefinish_leader_refuses_non_finite_or_coincident_targets_without_writing() {
    let (mut app, mut session) = surfacefinish_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (leader, detail) in [
        (Some([f64::NAN, 220.0]), "finite"),
        (Some([100.0, f64::INFINITY]), "finite"),
        (Some([f64::NEG_INFINITY, 220.0]), "finite"),
        (
            Some([60.0, 200.0 - UNDERLINE_DROP]),
            "surface-finish anchor",
        ),
        (
            Some([60.0 + 5e-10, 200.0 - UNDERLINE_DROP]),
            "surface-finish anchor",
        ),
        (
            Some([60.0, 200.0 - UNDERLINE_DROP + 5e-10]),
            "surface-finish anchor",
        ),
    ] {
        let error = surfacefinish(&mut app, &mut session, 60.0, 200.0, "Ra 3.2", leader)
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
fn surfacefinishes_with_and_without_leaders_coexist_without_order_conflicts() {
    let (mut app, mut session) = surfacefinish_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain =
        surfacefinish(&mut app, &mut session, 35.0, 200.0, "Ra 3.2", None).expect("plain finish");
    assert_eq!(plain.objects.len(), 2);
    let led = surfacefinish(
        &mut app,
        &mut session,
        60.0,
        200.0,
        "Ra 3.2",
        Some([100.0, 220.0]),
    )
    .expect("leader finish");
    assert_eq!(led.objects.len(), 5);
    let entities = symbol_band_entities(&app);
    assert_eq!(entities.len(), 7);
    let count = |order: i64| {
        entities
            .iter()
            .filter(|row| row.draw_order == order)
            .count()
    };
    assert_eq!(count(SYMBOL_ORDER), 4, "two texts and two underlines");
    assert_eq!(count(LEADER_ORDER), 1, "one leader line");
    assert_eq!(count(ARROW_ORDER), 1, "one first arrow leg");
    assert_eq!(count(ARROW_ORDER + 1), 1, "one second arrow leg");
    execute(&mut app, &mut session, CommandId::Undo);
    let remaining = symbol_band_entities(&app);
    assert_eq!(
        remaining.len(),
        2,
        "one undo removes only the leader surface-finish"
    );
    assert!(remaining.iter().all(|row| row.draw_order == SYMBOL_ORDER));
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(symbol_band_entities(&app).is_empty());
}
