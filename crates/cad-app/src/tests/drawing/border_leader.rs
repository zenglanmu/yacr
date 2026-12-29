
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
