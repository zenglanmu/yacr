
#[test]
fn drawnote_border_shapes_rotate_polygons_and_the_circle_about_the_origin() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let text = "SEE DETAIL";
    let frame = Frame::new(35.0, 200.0, text, 3.5, 1.0, TextAlignH::Left);
    let w = frame.width();
    let h = frame.height();
    let cx = frame.cx();
    let cy = frame.cy();
    let origin = (35.0, 200.0);
    let rotation = std::f64::consts::FRAC_PI_2;
    for (shape, vertices) in [
        (
            BorderShape::Triangle,
            vec![
                (frame.left, frame.bottom),
                (frame.right, frame.bottom),
                (cx, frame.top),
            ],
        ),
        (
            BorderShape::Diamond,
            vec![
                (cx, frame.top),
                (frame.right, cy),
                (cx, frame.bottom),
                (frame.left, cy),
            ],
        ),
        (
            BorderShape::Hexagon,
            vec![
                (frame.left + 0.25 * w, frame.bottom),
                (frame.left + 0.75 * w, frame.bottom),
                (frame.right, cy),
                (frame.left + 0.75 * w, frame.top),
                (frame.left + 0.25 * w, frame.top),
                (frame.left, cy),
            ],
        ),
        (
            BorderShape::Pentagon,
            vec![
                (cx, frame.top),
                (frame.right, frame.top - 0.25 * h),
                (frame.left + 0.8 * w, frame.bottom),
                (frame.left + 0.2 * w, frame.bottom),
                (frame.left, frame.top - 0.25 * h),
            ],
        ),
    ] {
        let ids = shape_note(
            &mut app,
            &mut session,
            shape,
            text,
            None,
            Some(90.0),
            None,
            None,
        );
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let entities: Vec<&DbEntity> = ids
            .iter()
            .map(|id| drawing.entity(EntityId(id.0)).expect("entity"))
            .collect();
        assert_closed_loop(&entities[1..], &vertices, origin, rotation);
    }
    // CIRCLE: the ellipse center and major axis rotate about `(x, y)`.
    let frame = Frame::new(35.0, 200.0, text, 3.5, 1.0, TextAlignH::Left);
    let ids = shape_note(
        &mut app,
        &mut session,
        BorderShape::Circle,
        text,
        None,
        Some(90.0),
        None,
        None,
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities: Vec<&DbEntity> = ids
        .iter()
        .map(|id| drawing.entity(EntityId(id.0)).expect("entity"))
        .collect();
    let SemanticGeometry::Ellipse {
        center,
        major_axis,
        ratio,
        ..
    } = &entities[1].geometry
    else {
        panic!("the circular border is one ELLIPSE");
    };
    let expected_center = rotate_about((frame.cx(), frame.cy()), origin, rotation);
    assert!(close((center.x, center.y), expected_center));
    let expected_axis = rotate_vector((frame.width() / 2.0, 0.0), rotation);
    assert!(close((major_axis.x, major_axis.y), expected_axis));
    assert!((ratio - frame.height() / frame.width()).abs() < 1e-12);
}

#[test]
fn drawnote_border_shapes_keep_the_leader_and_undo_in_one_step() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = border_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        true,
        Some(BorderShape::Hexagon),
        Some([80.0, 220.0]),
        None,
        None,
        None,
        None,
    )
    .expect("hexagon leader note");
    assert_eq!(
        outcome.objects.len(),
        10,
        "TEXT + 3 leader rows + 6 border lines"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let entities = created_entities(&drawing, &outcome);
    let orders: Vec<i64> = entities.iter().map(|entity| entity.draw_order).collect();
    assert_eq!(
        orders,
        vec![800, 790, 791, 792, 795, 795, 795, 795, 795, 795]
    );
    assert_eq!(entities[0].object.type_key, "AcDbText");
    let (start, end) = line_points(entities[1]);
    assert!(close(start, (35.0, 200.0)));
    assert!(close(end, (80.0, 220.0)));
    assert_eq!(entities[2].object.type_key, "AcDbLine");
    assert_eq!(entities[3].object.type_key, "AcDbLine");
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
fn drawnote_border_shape_has_no_effect_without_a_border() {
    let (mut app, mut session) = note_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = border_note(
        &mut app,
        &mut session,
        35.0,
        200.0,
        "SEE DETAIL",
        false,
        Some(BorderShape::Circle),
        None,
        None,
        None,
        None,
        None,
    )
    .expect("shape without border");
    assert_eq!(outcome.objects.len(), 1, "no border means only the TEXT");
    assert_eq!(
        outcome.diagnostics[0].message,
        "DRAWNOTE: wrote a 3.5 mm paper annotation at (35 , 200); background masks, symbols and \
         associative attachment are NOT IMPLEMENTED"
    );
}
