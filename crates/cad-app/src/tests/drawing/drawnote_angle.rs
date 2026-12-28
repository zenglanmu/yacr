//! `DRAWNOTE ... ANGLE <deg>`: only the paper TEXT rotates; the border
//! rectangle and the leader line/arrowhead stay axis-aligned on paper.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn note_app() -> (Application, SessionState) {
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

fn note(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    leader: Option<[f64; 2]>,
    border: bool,
    height: Option<f64>,
    angle: Option<f64>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DrawNote,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawNote(crate::DrawNoteInput {
                x,
                y,
                leader,
                text: text.into(),
                border,
                height,
                angle,
            }),
        },
    )
}

fn created_entities<'a>(
    drawing: &'a cad_db::DrawingDatabase,
    outcome: &CommandOutcome,
) -> Vec<&'a DbEntity> {
    outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect()
}

fn text_rotation(entity: &DbEntity) -> f64 {
    let SemanticGeometry::Text { rotation, .. } = &entity.geometry else {
        panic!("a note is TEXT: {entity:?}");
    };
    *rotation
}

#[test]
fn drawnote_angle_rotates_only_the_text_and_keeps_the_defaults() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "NOTE",
        None,
        false,
        None,
        Some(30.0),
    )
    .expect("angle note");
    assert_eq!(outcome.objects.len(), 1, "a rotated note is one TEXT");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.note_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200); background masks, \
         symbols and associative attachment are NOT IMPLEMENTED",
        "an angle note keeps the diagnostic message verbatim"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbText");
    assert_eq!(entity.space, SpaceId::Paper(LayoutId(1)));
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.draw_order, 800);
    let SemanticGeometry::Text {
        text,
        position,
        height,
        rotation,
        ..
    } = &entity.geometry
    else {
        panic!("a note is TEXT: {entity:?}");
    };
    assert_eq!(text, "NOTE");
    assert!((position.x - 35.0).abs() < 1e-9);
    assert!((position.y - 200.0).abs() < 1e-9);
    assert!((position.z - 0.0).abs() < 1e-9);
    assert!((height - 3.5).abs() < 1e-9);
    assert!(
        (rotation - 30.0_f64.to_radians()).abs() < 1e-12,
        "rotation is stored in radians: {rotation}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1),
        "an angle note is one transaction"
    );
    execute(&mut app, &mut session, CommandId::Undo);
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .is_none());
}

#[test]
fn drawnote_without_angle_and_zero_angle_are_identical() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "NOTE",
        None,
        false,
        None,
        None,
    )
    .expect("default note");
    let zero = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "NOTE",
        None,
        false,
        None,
        Some(0.0),
    )
    .expect("zero angle note");
    assert_eq!(plain.objects.len(), 1);
    assert_eq!(zero.objects.len(), 1);
    assert_eq!(plain.diagnostics[0].message, zero.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let plain_entities = created_entities(&drawing, &plain);
    let zero_entities = created_entities(&drawing, &zero);
    assert_eq!(text_rotation(plain_entities[0]), 0.0);
    assert_eq!(text_rotation(zero_entities[0]), 0.0);
    assert_eq!(plain_entities[0].geometry, zero_entities[0].geometry);
    assert_eq!(plain_entities[0].draw_order, zero_entities[0].draw_order);
    assert_eq!(plain_entities[0].layer, zero_entities[0].layer);
    assert_eq!(plain_entities[0].space, zero_entities[0].space);
}

#[test]
fn drawnote_height_and_negative_angle_are_both_applied_to_the_text() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "ROTATED",
        None,
        false,
        Some(5.0),
        Some(-45.0),
    )
    .expect("height angle note");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 5 mm paper annotation at (35 , 200); background masks, \
         symbols and associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    assert_eq!(text_rotation(entities[0]), (-45.0_f64).to_radians());
    let SemanticGeometry::Text { height, text, .. } = &entities[0].geometry else {
        panic!("a note is TEXT: {:?}", entities[0]);
    };
    assert!((height - 5.0).abs() < 1e-9);
    assert_eq!(text, "ROTATED");
}

#[test]
fn drawnote_border_stays_axis_aligned_when_the_text_is_rotated() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let plain = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        true,
        None,
        None,
    )
    .expect("border note");
    let rotated = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        true,
        None,
        Some(90.0),
    )
    .expect("rotated border note");
    assert_eq!(plain.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(rotated.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(plain.diagnostics[0].message, rotated.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let plain_entities = created_entities(&drawing, &plain);
    let rotated_entities = created_entities(&drawing, &rotated);
    let width = text.chars().count() as f64 * 3.5 * 0.7;
    let left = 35.0 - 1.0;
    let bottom = 200.0 - 1.0;
    let right = 35.0 + width + 1.0;
    let top = 200.0 + 3.5 + 1.0;
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    assert_eq!(text_rotation(plain_entities[0]), 0.0);
    assert_eq!(text_rotation(rotated_entities[0]), 90.0_f64.to_radians());
    for ((plain_entity, rotated_entity), (start, end)) in plain_entities[1..]
        .iter()
        .zip(&rotated_entities[1..])
        .zip(expected)
    {
        assert_eq!(plain_entity.draw_order, 795);
        assert_eq!(rotated_entity.draw_order, 795);
        assert_eq!(plain_entity.geometry, rotated_entity.geometry);
        let SemanticGeometry::Line {
            start: got_start,
            end: got_end,
        } = &rotated_entity.geometry
        else {
            panic!("a border edge is a LINE: {rotated_entity:?}");
        };
        assert!((got_start.x - start.0).abs() < 1e-9);
        assert!((got_start.y - start.1).abs() < 1e-9);
        assert!((got_end.x - end.0).abs() < 1e-9);
        assert!((got_end.y - end.1).abs() < 1e-9);
    }
}

#[test]
fn drawnote_leader_and_arrowhead_stay_paper_aligned_when_the_text_is_rotated() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        Some([80.0, 220.0]),
        false,
        None,
        None,
    )
    .expect("leader note");
    let rotated = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        Some([80.0, 220.0]),
        false,
        None,
        Some(30.0),
    )
    .expect("rotated leader note");
    assert_eq!(plain.objects.len(), 4, "TEXT + leader + two arrow legs");
    assert_eq!(rotated.objects.len(), 4, "TEXT + leader + two arrow legs");
    assert_eq!(plain.diagnostics[0].message, rotated.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let plain_entities = created_entities(&drawing, &plain);
    let rotated_entities = created_entities(&drawing, &rotated);
    assert_eq!(text_rotation(plain_entities[0]), 0.0);
    assert_eq!(text_rotation(rotated_entities[0]), 30.0_f64.to_radians());
    for (plain_entity, rotated_entity) in plain_entities[1..].iter().zip(&rotated_entities[1..]) {
        assert_eq!(plain_entity.geometry, rotated_entity.geometry);
        assert_eq!(plain_entity.draw_order, rotated_entity.draw_order);
    }
    let orders: Vec<i64> = rotated_entities[1..]
        .iter()
        .map(|entity| entity.draw_order)
        .collect();
    assert_eq!(orders, vec![790, 791, 792]);
}

#[test]
fn drawnote_rejects_non_finite_angles_with_zero_writes() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    for angle in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "NOTE",
            None,
            true,
            None,
            Some(angle),
        )
        .expect_err("refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.note_angle"), "{angle}: {text}");
        assert!(
            text.contains("DRAWNOTE ANGLE must be a finite number of degrees"),
            "{angle}: {text}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "invalid angles change nothing"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        before_count
    );
}
