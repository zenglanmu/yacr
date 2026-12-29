
#[test]
fn front_rotate_90_rotates_line_circle_arc_and_ellipse_dimensions() {
    let tau = std::f64::consts::TAU;
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                radius: 10.0,
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Arc {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                radius: 5.0,
                start: 0.0,
                sweep: std::f64::consts::PI,
            },
            12,
        ),
        ent(
            13,
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                major_axis: p3(10.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: tau,
            },
            13,
        ),
    ];
    let (app, session, outcome) = run_front_items(Some(90.0), entities);
    let extra = Some((90.0, (0.0, 10.0)));
    assert_eq!(
        rotation_record(&app, &session, "VIEW_FRONT"),
        extra,
        "the mixed fixture rotates about its pre-rotation bounds centre"
    );
    assert_eq!(
        outcome.objects.len(),
        10,
        "line rows plus circle, arc and ellipse leader+text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec![
            "10.00".to_string(),
            "R5.00".to_string(),
            "Ø20.00".to_string(),
            "Ø20.00".to_string()
        ],
        "measurements stay true model values"
    );
    let front = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
        "FRONT",
        &front,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        extra,
    );
    assert_has_line(&written, (ax, ay), (bx, by), "rotated front X line");
    assert_has_text(&written, "10.00", (tx, ty), "rotated front X value");
    let (rim, anchor) = expected_diameter_leader("FRONT", &front, p3(0.0, 0.0, 10.0), 10.0, extra);
    assert_has_line(&written, rim, anchor, "rotated front circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "rotated front circle value");
    let (mid, arc_anchor) = expected_arc_leader(
        "FRONT",
        &front,
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        5.0,
        0.0,
        std::f64::consts::PI,
        extra,
    );
    assert_has_line(&written, mid, arc_anchor, "rotated front arc leader");
    assert_has_text(&written, "R5.00", arc_anchor, "rotated front arc value");
    let (major, ellipse_anchor) = expected_ellipse_leader(
        "FRONT",
        &front,
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        p3(10.0, 0.0, 0.0),
        extra,
    );
    assert_has_line(
        &written,
        major,
        ellipse_anchor,
        "rotated front ellipse leader",
    );
    assert_has_text(
        &written,
        "Ø20.00",
        ellipse_anchor,
        "rotated front ellipse value",
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 4 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn redrawing_a_view_without_rotation_clears_the_rotation_record() {
    for redraw in [None, Some(0.0)] {
        let (mut app, mut session) = app_with_model(line_fixture());
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        drawview_rotated(&mut app, &mut session, "FRONT", Some(90.0));
        assert_eq!(
            rotation_record(&app, &session, "VIEW_FRONT"),
            Some((90.0, (5.0, 0.0)))
        );
        execute(&mut app, &mut session, CommandId::Undo).expect("undo DRAWVIEW");
        // Pre-seed the future front layer key with a stale rotation so the
        // redraw's cleanup (not merely a fresh layer id) must remove it.
        let layout = active_layout(&session);
        let next_layer = {
            let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
            drawing.next_layer_id().0
        };
        let front_layer = LayerId(next_layer + 1);
        app.drawing_view_rotations
            .insert((DocumentId(1), layout, front_layer), (45.0, (1.0, 2.0)));
        drawview_rotated(&mut app, &mut session, "FRONT", redraw);
        assert!(
            !app.drawing_view_rotations
                .contains_key(&(DocumentId(1), layout, front_layer)),
            "redraw {redraw:?}: the stale layer record is removed"
        );
        assert_eq!(
            rotation_record(&app, &session, "VIEW_FRONT"),
            None,
            "redraw {redraw:?}: the redrawn view records no rotation"
        );
        let copy = view_copy(&app, "VIEW_FRONT");
        session.selection.replace([SelectionRef {
            document: DocumentId(1),
            entity: EntityId(copy),
            instance: InstancePath::default(),
            sub_element: None,
        }]);
        let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
            .expect("DRAWMODELITEMS after redraw");
        assert_eq!(outcome.objects.len(), 4);
        let written = written_entities(&app, &outcome);
        assert_eq!(written_texts(&written), vec!["10.00".to_string()]);
        let front = viewport_transform(&app, &session, 1);
        let ((ax, ay), (bx, by), (tx, ty)) =
            expected_dimension_line("FRONT", &front, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), None);
        assert_has_line(&written, (ax, ay), (bx, by), "redrawn front line");
        assert_has_text(&written, "10.00", (tx, ty), "redrawn front value");
    }
}

#[test]
fn unselected_first_view_fallback_ignores_the_front_rotation_record() {
    let (mut app, mut session) = app_with_model(line_fixture());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview_rotated(&mut app, &mut session, "FRONT", Some(90.0));
    assert_eq!(
        rotation_record(&app, &session, "VIEW_FRONT"),
        Some((90.0, (5.0, 0.0)))
    );
    session.selection.clear();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 4);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["10.00".to_string()]);
    let top = viewport_transform(&app, &session, 0);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line_from_points(&top, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_has_line(&written, (ax, ay), (bx, by), "fallback top line");
    assert_has_text(&written, "10.00", (tx, ty), "fallback top value");
}
