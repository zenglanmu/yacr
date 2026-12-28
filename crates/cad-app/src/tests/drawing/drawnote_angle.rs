//! `DRAWNOTE ... ANGLE <deg>`: the paper TEXT and its optional border rotate
//! together about the note origin; the leader line/arrowhead stay axis-aligned
//! on paper.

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
                justify: None,
                padding: None,
                border_shape: None,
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

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("an edge is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn rotate_about(px: f64, py: f64, ox: f64, oy: f64, angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    let dx = px - ox;
    let dy = py - oy;
    (ox + dx * cos - dy * sin, oy + dx * sin + dy * cos)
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
fn drawnote_border_rotates_with_the_text_when_the_text_is_rotated() {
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
    // 90° around (35, 200) maps (dx, dy) to (-dy, dx).
    let rotated_expected = [
        ((36.0, 199.0), (36.0, 225.5)),
        ((36.0, 225.5), (30.5, 225.5)),
        ((30.5, 225.5), (30.5, 199.0)),
        ((30.5, 199.0), (36.0, 199.0)),
    ];
    assert_eq!(text_rotation(plain_entities[0]), 0.0);
    assert_eq!(text_rotation(rotated_entities[0]), 90.0_f64.to_radians());
    for (((plain_entity, rotated_entity), (start, end)), (rotated_start, rotated_end)) in
        plain_entities[1..]
            .iter()
            .zip(&rotated_entities[1..])
            .zip(expected)
            .zip(rotated_expected)
    {
        assert_eq!(plain_entity.draw_order, 795);
        assert_eq!(rotated_entity.draw_order, 795);
        assert_eq!(plain_entity.layer, LayerId(0));
        assert_eq!(rotated_entity.layer, LayerId(0));
        assert_eq!(plain_entity.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(rotated_entity.space, SpaceId::Paper(LayoutId(1)));
        let (plain_start, plain_end) = line_points(plain_entity);
        assert!((plain_start.0 - start.0).abs() < 1e-9);
        assert!((plain_start.1 - start.1).abs() < 1e-9);
        assert!((plain_end.0 - end.0).abs() < 1e-9);
        assert!((plain_end.1 - end.1).abs() < 1e-9);
        let (got_start, got_end) = line_points(rotated_entity);
        assert!((got_start.0 - rotated_start.0).abs() < 1e-9);
        assert!((got_start.1 - rotated_start.1).abs() < 1e-9);
        assert!((got_end.0 - rotated_end.0).abs() < 1e-9);
        assert!((got_end.1 - rotated_end.1).abs() < 1e-9);
        assert_ne!(
            plain_entity.geometry, rotated_entity.geometry,
            "the border no longer stays axis-aligned when ANGLE is 90"
        );
    }
}

#[test]
fn border_rotates_with_angle_about_the_note_origin() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "BORDER TEXT";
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
        Some(45.0),
    )
    .expect("45 degree border note");
    assert_eq!(plain.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(rotated.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(plain.diagnostics[0].message, rotated.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let plain_entities = created_entities(&drawing, &plain);
    let rotated_entities = created_entities(&drawing, &rotated);
    assert_eq!(text_rotation(plain_entities[0]), 0.0);
    assert!((text_rotation(rotated_entities[0]) - 45.0_f64.to_radians()).abs() < 1e-12);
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
    let angle = 45.0_f64.to_radians();
    for ((plain_entity, rotated_entity), (start, end)) in plain_entities[1..]
        .iter()
        .zip(&rotated_entities[1..])
        .zip(expected)
    {
        assert_eq!(plain_entity.draw_order, 795);
        assert_eq!(rotated_entity.draw_order, 795);
        assert_eq!(rotated_entity.layer, LayerId(0));
        assert_eq!(rotated_entity.space, SpaceId::Paper(LayoutId(1)));
        let (plain_start, plain_end) = line_points(plain_entity);
        assert!((plain_start.0 - start.0).abs() < 1e-9);
        assert!((plain_start.1 - start.1).abs() < 1e-9);
        assert!((plain_end.0 - end.0).abs() < 1e-9);
        assert!((plain_end.1 - end.1).abs() < 1e-9);
        let expected_start = rotate_about(start.0, start.1, 35.0, 200.0, angle);
        let expected_end = rotate_about(end.0, end.1, 35.0, 200.0, angle);
        let (got_start, got_end) = line_points(rotated_entity);
        assert!((got_start.0 - expected_start.0).abs() < 1e-9);
        assert!((got_start.1 - expected_start.1).abs() < 1e-9);
        assert!((got_end.0 - expected_end.0).abs() < 1e-9);
        assert!((got_end.1 - expected_end.1).abs() < 1e-9);
        assert_ne!(plain_entity.geometry, rotated_entity.geometry);
    }
}

#[test]
fn angle_zero_border_keeps_the_axis_aligned_legacy_geometry() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "NOTE";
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
    let zero = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        true,
        None,
        Some(0.0),
    )
    .expect("zero angle border note");
    assert_eq!(plain.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(zero.objects.len(), 5, "TEXT + four border LINEs");
    assert_eq!(plain.diagnostics.len(), zero.diagnostics.len());
    assert_eq!(plain.diagnostics[0].code, zero.diagnostics[0].code);
    assert_eq!(plain.diagnostics[0].message, zero.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let plain_entities = created_entities(&drawing, &plain);
    let zero_entities = created_entities(&drawing, &zero);
    for (plain_entity, zero_entity) in plain_entities.iter().zip(&zero_entities) {
        assert_eq!(plain_entity.object.type_key, zero_entity.object.type_key);
        assert_eq!(plain_entity.layer, zero_entity.layer);
        assert_eq!(plain_entity.space, zero_entity.space);
        assert_eq!(plain_entity.draw_order, zero_entity.draw_order);
        assert_eq!(plain_entity.geometry, zero_entity.geometry);
    }
    assert_eq!(text_rotation(plain_entities[0]), 0.0);
    assert_eq!(text_rotation(zero_entities[0]), 0.0);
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
    for ((plain_entity, zero_entity), (start, end)) in plain_entities[1..]
        .iter()
        .zip(&zero_entities[1..])
        .zip(expected)
    {
        for entity in [plain_entity, zero_entity] {
            assert_eq!(entity.draw_order, 795);
            let (got_start, got_end) = line_points(entity);
            assert!((got_start.0 - start.0).abs() < 1e-9);
            assert!((got_start.1 - start.1).abs() < 1e-9);
            assert!((got_end.0 - end.0).abs() < 1e-9);
            assert!((got_end.1 - end.1).abs() < 1e-9);
        }
    }
}

#[test]
fn border_and_leader_rotate_only_the_border() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let plain = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        Some([80.0, 220.0]),
        true,
        None,
        None,
    )
    .expect("border leader note");
    let rotated = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        Some([80.0, 220.0]),
        true,
        None,
        Some(30.0),
    )
    .expect("rotated border leader note");
    assert_eq!(
        plain.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    assert_eq!(
        rotated.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    assert_eq!(plain.diagnostics[0].message, rotated.diagnostics[0].message);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let plain_entities = created_entities(&drawing, &plain);
    let rotated_entities = created_entities(&drawing, &rotated);
    let orders = |entities: &[&DbEntity]| -> Vec<i64> {
        entities.iter().map(|entity| entity.draw_order).collect()
    };
    assert_eq!(
        orders(&plain_entities),
        vec![800, 790, 791, 792, 795, 795, 795, 795]
    );
    assert_eq!(
        orders(&rotated_entities),
        vec![800, 790, 791, 792, 795, 795, 795, 795]
    );
    assert_eq!(text_rotation(plain_entities[0]), 0.0);
    assert_eq!(text_rotation(rotated_entities[0]), 30.0_f64.to_radians());
    for (plain_entity, rotated_entity) in plain_entities[1..4].iter().zip(&rotated_entities[1..4]) {
        assert_eq!(plain_entity.geometry, rotated_entity.geometry);
        assert_eq!(plain_entity.draw_order, rotated_entity.draw_order);
        assert_eq!(plain_entity.layer, rotated_entity.layer);
        assert_eq!(plain_entity.space, rotated_entity.space);
    }
    let (leader_start, leader_end) = line_points(rotated_entities[1]);
    assert!((leader_start.0 - 35.0).abs() < 1e-9);
    assert!((leader_start.1 - 200.0).abs() < 1e-9);
    assert!((leader_end.0 - 80.0).abs() < 1e-9);
    assert!((leader_end.1 - 220.0).abs() < 1e-9);
    let angle = 30.0_f64.to_radians();
    for (plain_entity, rotated_entity) in plain_entities[4..].iter().zip(&rotated_entities[4..]) {
        assert_eq!(rotated_entity.draw_order, 795);
        assert_eq!(rotated_entity.layer, LayerId(0));
        assert_eq!(rotated_entity.space, SpaceId::Paper(LayoutId(1)));
        let ((plain_start, plain_end), (got_start, got_end)) =
            (line_points(plain_entity), line_points(rotated_entity));
        let expected_start = rotate_about(plain_start.0, plain_start.1, 35.0, 200.0, angle);
        let expected_end = rotate_about(plain_end.0, plain_end.1, 35.0, 200.0, angle);
        assert!((got_start.0 - expected_start.0).abs() < 1e-9);
        assert!((got_start.1 - expected_start.1).abs() < 1e-9);
        assert!((got_end.0 - expected_end.0).abs() < 1e-9);
        assert!((got_end.1 - expected_end.1).abs() < 1e-9);
        assert_ne!(plain_entity.geometry, rotated_entity.geometry);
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

#[test]
fn height_and_angle_work_in_either_order() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let text = "SEE DETAIL";
    // The command lines `DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 SEE DETAIL` and
    // `DRAWNOTE 35 200 ANGLE 30 HEIGHT 5 SEE DETAIL` parse to the same
    // `DrawNoteInput` (pinned by the `cad-ui-core` note grammar tests), so the
    // host writes the same entities for either keyword order.
    let height_first = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        false,
        Some(5.0),
        Some(30.0),
    )
    .expect("height then angle");
    let first_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let angle_first = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        None,
        false,
        Some(5.0),
        Some(30.0),
    )
    .expect("angle then height");
    let second_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    assert_eq!(first_revision, Revision(before.0 + 1));
    assert_eq!(second_revision, Revision(before.0 + 2));
    assert_eq!(
        height_first.objects.len(),
        1,
        "a height+angle note is one TEXT"
    );
    assert_eq!(
        angle_first.objects.len(),
        1,
        "a height+angle note is one TEXT"
    );
    assert_eq!(
        height_first.diagnostics.len(),
        angle_first.diagnostics.len()
    );
    assert_eq!(
        height_first.diagnostics[0].code,
        angle_first.diagnostics[0].code
    );
    assert_eq!(height_first.diagnostics[0].code, "drawing.note_created");
    assert_eq!(
        height_first.diagnostics[0].message,
        angle_first.diagnostics[0].message
    );
    assert_eq!(
        height_first.diagnostics[0].message,
        "DRAWNOTE: wrote a 5 mm paper annotation at (35 , 200); background masks, \
         symbols and associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let first_entities = created_entities(&drawing, &height_first);
    let second_entities = created_entities(&drawing, &angle_first);
    assert_eq!(first_entities.len(), second_entities.len());
    for (first, second) in first_entities.iter().zip(&second_entities) {
        assert_eq!(first.object.type_key, second.object.type_key);
        assert_eq!(first.layer, second.layer);
        assert_eq!(first.space, second.space);
        assert_eq!(first.draw_order, second.draw_order);
        assert_eq!(first.geometry, second.geometry);
    }
    let SemanticGeometry::Text {
        text: stored,
        height,
        rotation,
        ..
    } = &first_entities[0].geometry
    else {
        panic!("a note is TEXT: {:?}", first_entities[0]);
    };
    assert_eq!(stored, text);
    assert!((height - 5.0).abs() < 1e-9);
    assert!((rotation - 30.0_f64.to_radians()).abs() < 1e-12);
    assert_eq!(text_rotation(second_entities[0]), *rotation);
    // BORDER + LEADER: eight objects in the same order for either keyword
    // order (TEXT, leader, two arrow legs, four border LINEs).
    let bordered_height_first = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        Some([80.0, 220.0]),
        true,
        Some(5.0),
        Some(30.0),
    )
    .expect("border leader height then angle");
    let bordered_angle_first = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        Some([80.0, 220.0]),
        true,
        Some(5.0),
        Some(30.0),
    )
    .expect("border leader angle then height");
    assert_eq!(
        bordered_height_first.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    assert_eq!(
        bordered_angle_first.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    assert_eq!(
        bordered_height_first.diagnostics[0].message,
        bordered_angle_first.diagnostics[0].message
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let first_bordered = created_entities(&drawing, &bordered_height_first);
    let second_bordered = created_entities(&drawing, &bordered_angle_first);
    for (first, second) in first_bordered.iter().zip(&second_bordered) {
        assert_eq!(first.object.type_key, second.object.type_key);
        assert_eq!(first.layer, second.layer);
        assert_eq!(first.space, second.space);
        assert_eq!(first.draw_order, second.draw_order);
        assert_eq!(first.geometry, second.geometry);
    }
    let orders: Vec<i64> = first_bordered
        .iter()
        .map(|entity| entity.draw_order)
        .collect();
    assert_eq!(orders, vec![800, 790, 791, 792, 795, 795, 795, 795]);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 4)
    );
    for _ in 0..4 {
        execute(&mut app, &mut session, CommandId::Undo);
    }
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        drawing.entities().count(),
        before_count,
        "undo removes both keyword-order writes"
    );
    for id in height_first
        .objects
        .iter()
        .chain(&angle_first.objects)
        .chain(&bordered_height_first.objects)
        .chain(&bordered_angle_first.objects)
    {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "undo removes note object {id:?}"
        );
    }
}

#[test]
fn text_marker_allows_keyword_leading_notes() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    // The parsed command lines `DRAWNOTE 35 200 TEXT HEIGHT 5`,
    // `DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 TEXT ANGLE 2` and
    // `DRAWNOTE 35 200 TEXT TEXT foo` become these payloads (the session parser
    // is pinned by the cad-ui-core note grammar tests).
    let cases: [(&str, Option<f64>, Option<f64>, &str, f64, f64); 3] = [
        ("HEIGHT 5", None, None, "HEIGHT 5", 3.5, 0.0),
        ("ANGLE 2", Some(5.0), Some(30.0), "ANGLE 2", 5.0, 30.0),
        ("TEXT foo", None, None, "TEXT foo", 3.5, 0.0),
    ];
    for (text, height, angle, expected_text, expected_height, expected_deg) in cases {
        let outcome = note(
            &mut app,
            &mut session,
            35.0,
            200.0,
            text,
            None,
            false,
            height,
            angle,
        )
        .expect("literal text note");
        assert_eq!(outcome.objects.len(), 1, "{text}: one TEXT");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let entities = created_entities(&drawing, &outcome);
        let SemanticGeometry::Text {
            text: stored,
            height: stored_height,
            rotation,
            ..
        } = &entities[0].geometry
        else {
            panic!("a note is TEXT: {:?}", entities[0]);
        };
        assert_eq!(stored, expected_text, "{text}");
        assert!((stored_height - expected_height).abs() < 1e-9, "{text}");
        assert!(
            (rotation - expected_deg.to_radians()).abs() < 1e-12,
            "{text}"
        );
        assert_eq!(text_rotation(entities[0]), *rotation);
    }
    // BORDER + LEADER with a literal text keeps the eight-object order
    // (TEXT, leader, two arrow legs, four border LINEs).
    let bordered = note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "HEIGHT 5",
        Some([80.0, 220.0]),
        true,
        Some(5.0),
        Some(30.0),
    )
    .expect("border leader literal note");
    assert_eq!(bordered.objects.len(), 8);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &bordered);
    let orders: Vec<i64> = entities.iter().map(|entity| entity.draw_order).collect();
    assert_eq!(orders, vec![800, 790, 791, 792, 795, 795, 795, 795]);
    let SemanticGeometry::Text { text: stored, .. } = &entities[0].geometry else {
        panic!("a note is TEXT: {:?}", entities[0]);
    };
    assert_eq!(stored, "HEIGHT 5");
}
