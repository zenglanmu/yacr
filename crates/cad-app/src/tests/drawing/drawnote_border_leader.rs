
#[test]
fn drawnote_border_with_leader_keeps_text_leader_then_border_order() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let text = "SEE DETAIL";
    let outcome = note_with_border(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        Some([80.0, 220.0]),
    )
    .expect("border leader note");
    assert_eq!(
        outcome.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect();
    assert_eq!(entities[0].object.type_key, "AcDbText");
    assert_eq!(entities[0].draw_order, 800);
    assert_eq!(entities[1].draw_order, 790, "leader line band");
    assert_eq!(entities[2].draw_order, 791, "first arrow leg");
    assert_eq!(entities[3].draw_order, 792, "second arrow leg");
    let (start, end) = line_points(entities[1]);
    assert!(close(start, (35.0, 200.0)));
    assert!(close(end, (80.0, 220.0)));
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
    for (entity, (start, end)) in entities[4..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        let (got_start, got_end) = line_points(entity);
        assert!(
            close(got_start, start) && close(got_end, end),
            "border edge {start:?}->{end:?} got {got_start:?}->{got_end:?}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "undo removes {id:?}"
        );
    }
    execute(&mut app, &mut session, CommandId::Redo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_some(),
            "redo restores {id:?}"
        );
    }
}

#[test]
fn drawnote_border_refusals_write_nothing() {
    let (mut app, mut session) = note_app();
    let error = note_with_border(&mut app, &mut session, 35.0, 40.0, "NO SHEET", None)
        .expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for (x, y, text, leader, code) in [
        (35.0, 40.0, "   ", None, "drawing.note_empty"),
        (f64::NAN, 40.0, "NOTE", None, "drawing.note_position"),
        (
            40.0,
            40.0,
            "NOTE",
            Some([f64::NAN, 50.0]),
            "drawing.note_leader",
        ),
        (
            40.0,
            40.0,
            "NOTE",
            Some([40.0, 40.0]),
            "drawing.note_leader",
        ),
    ] {
        let error =
            note_with_border(&mut app, &mut session, x, y, text, leader).expect_err("refused");
        assert!(format!("{error}").contains(code), "{code}: {error}");
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "refused border notes change nothing"
    );
}

#[test]
fn drawnote_payload_mismatch_names_the_border_field() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::DrawNote,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("payload mismatch");
    let text = format!("{error}");
    assert!(text.contains("drawing.note_payload"), "{text}");
    assert!(
        text.contains(
            "DrawNote { x, y, leader, text, border, border_shape, height, angle, justify, padding }"
        ),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
}

fn note_with_height(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
    text: &str,
    leader: Option<[f64; 2]>,
    border: bool,
    height: f64,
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
                height: Some(height),
                angle: None,
                justify: None,
                padding: None,
                border_shape: None,
            }),
        },
    )
}

#[test]
fn drawnote_height_scales_the_text_and_border_but_not_the_leader() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let text = "SEE DETAIL";
    let outcome = note_with_height(
        &mut app,
        &mut session,
        35.0,
        200.0,
        text,
        Some([80.0, 220.0]),
        true,
        5.0,
    )
    .expect("height note");
    assert_eq!(
        outcome.objects.len(),
        8,
        "TEXT + leader + two arrow legs + four border LINEs"
    );
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 5 mm paper annotation at (35 , 200) with a leader line and arrow to \
         (80 , 220) with a rectangular border (4 paper lines); background masks, symbols and \
         associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = outcome
        .objects
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
        .collect();
    assert_eq!(entities[0].object.type_key, "AcDbText");
    assert_eq!(entities[0].draw_order, 800);
    let SemanticGeometry::Text { height, .. } = &entities[0].geometry else {
        panic!("a note is TEXT");
    };
    assert!((height - 5.0).abs() < 1e-9);
    assert_eq!(entities[1].draw_order, 790, "leader line band");
    assert_eq!(entities[2].draw_order, 791, "first arrow leg");
    assert_eq!(entities[3].draw_order, 792, "second arrow leg");
    let (start, end) = line_points(entities[1]);
    assert!(close(start, (35.0, 200.0)));
    assert!(close(end, (80.0, 220.0)));
    let dx = 35.0_f64 - 80.0;
    let dy = 200.0 - 220.0;
    let distance = dx.hypot(dy);
    let (ux, uy) = (dx / distance, dy / distance);
    let (sin, cos) = (std::f64::consts::PI / 12.0).sin_cos();
    for (entity, sign) in [(entities[2], 1.0_f64), (entities[3], -1.0_f64)] {
        let (start, end) = line_points(entity);
        assert!(close(start, (80.0, 220.0)));
        let s = sign * sin;
        let expected = (
            80.0 + 3.0 * (ux * cos - uy * s),
            220.0 + 3.0 * (ux * s + uy * cos),
        );
        assert!(close(end, expected), "arrow legs keep the 3 mm length");
    }
    let width = text.chars().count() as f64 * 5.0 * 0.7;
    let left = 35.0 - 1.0;
    let bottom = 200.0 - 1.0;
    let right = 35.0 + width + 1.0;
    let top = 200.0 + 5.0 + 1.0;
    let expected = [
        ((left, bottom), (right, bottom)),
        ((right, bottom), (right, top)),
        ((right, top), (left, top)),
        ((left, top), (left, bottom)),
    ];
    for (entity, (start, end)) in entities[4..].iter().zip(expected) {
        assert_eq!(entity.draw_order, 795);
        let (got_start, got_end) = line_points(entity);
        assert!(
            close(got_start, start) && close(got_end, end),
            "border edge {start:?}->{end:?} got {got_start:?}->{got_end:?}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    for id in &outcome.objects {
        assert!(
            drawing.entity(EntityId(id.0)).is_none(),
            "undo removes {id:?}"
        );
    }
}

#[test]
fn drawnote_height_without_border_scales_only_the_text() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = note_with_height(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "NOTE",
        None,
        false,
        2.5,
    )
    .expect("height note");
    assert_eq!(outcome.objects.len(), 1, "a plain height note is one TEXT");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 2.5 mm paper annotation at (35 , 200); background masks, symbols and \
         associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entity = drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("created entity");
    let SemanticGeometry::Text { height, .. } = &entity.geometry else {
        panic!("a note is TEXT");
    };
    assert!((height - 2.5).abs() < 1e-9);
    assert_eq!(entity.draw_order, 800);
}

#[test]
fn drawnote_default_and_explicit_default_height_are_identical() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "NOTE";
    let default =
        note_with_border(&mut app, &mut session, 35.0, 200.0, text, None).expect("default height");
    let explicit = note_with_height(&mut app, &mut session, 35.0, 200.0, text, None, true, 3.5)
        .expect("explicit default height");
    assert_eq!(
        default.diagnostics[0].message,
        explicit.diagnostics[0].message
    );
    assert_eq!(default.objects.len(), explicit.objects.len());
    assert_eq!(
        default.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200) with a rectangular border \
         (4 paper lines); background masks, symbols and associative attachment are NOT IMPLEMENTED"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let outcomes = [&default, &explicit];
    let entities: Vec<Vec<&DbEntity>> = outcomes
        .iter()
        .map(|outcome| {
            outcome
                .objects
                .iter()
                .map(|id| drawing.entity(EntityId(id.0)).expect("created entity"))
                .collect()
        })
        .collect();
    for (left, right) in entities[0].iter().zip(&entities[1]) {
        assert_eq!(left.geometry, right.geometry);
        assert_eq!(left.draw_order, right.draw_order);
    }
}

#[test]
fn drawnote_refuses_invalid_heights_with_zero_writes_and_no_revision() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    for height in [
        0.0,
        -1.0,
        1000.1,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let error = note_with_height(
            &mut app,
            &mut session,
            35.0,
            200.0,
            "NOTE",
            None,
            true,
            height,
        )
        .expect_err("refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.note_height"), "{height}: {text}");
        assert!(
            text.contains("DRAWNOTE HEIGHT must be finite, greater than 0 and at most 1000"),
            "{height}: {text}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before,
        "invalid heights change nothing"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count(),
        before_count
    );
}
