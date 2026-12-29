
#[test]
fn smart_dim_tilted_ellipse_refuses_out_of_view_centre_and_major_endpoints() {
    for (center, major) in [
        ((200.0, 200.0, 0.0), (10.0, 0.0, 0.0)),
        ((85.0, 50.0, 0.0), (30.0, 0.0, 0.0)),
        ((5.0, 50.0, 0.0), (30.0, 0.0, 0.0)),
    ] {
        let (mut app, mut session) = manual_view_app(vec![ellipse(
            20,
            p3(center.0, center.1, center.2),
            p3(0.0, 1.0, 1.0),
            p3(major.0, major.1, major.2),
            0.5,
            0.0,
            TAU,
        )]);
        select(&mut session, 20);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a tilted ellipse outside the view is refused");
        let text = format!("{error}");
        assert!(
            text.contains("drawsmartdim.outside_view"),
            "{center:?}: {text}"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity_count(),
            before_entities
        );
    }
}

#[test]
fn smart_dim_tilted_ellipse_keeps_the_old_unchecked_text_anchor_rule() {
    // The old single-ellipse rule bounds-checks only the centre and the two
    // projected major-axis endpoints; the 4 mm text anchor is not separately
    // viewport-checked. A tilted ellipse with the anchor past x = 100 keeps
    // that behaviour (centre 85, major endpoint 96.5, anchor 100.5).
    let center = p3(85.0, 50.0, 0.0);
    let normal = p3(0.0, 1.0, 1.0);
    let major = p3(11.5, 0.0, 0.0);
    let (mut app, mut session) =
        manual_view_app(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let (paper_major, anchor) = expected_tilted_leader(&viewport, center, normal, major, 0.5);
    assert!(
        anchor.0 > 100.0,
        "precondition: the text anchor is off-view"
    );
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("the old rule does not bounds-check the text anchor");
    check_dimension(&app, &outcome, paper_major, anchor, "Ø23.00");
}

#[test]
fn smart_dim_tilted_ellipse_refuses_degenerate_and_partial_ellipses_zero_writes() {
    for (major_axis, ratio, start, sweep) in [
        ((0.0, 0.0, 0.0), 0.5, 0.0, TAU),
        ((f64::NAN, 0.0, 0.0), 0.5, 0.0, TAU),
        ((f64::INFINITY, 0.0, 0.0), 0.5, 0.0, TAU),
        ((30.0, 0.0, 0.0), 0.0, 0.0, TAU),
        ((30.0, 0.0, 0.0), -0.5, 0.0, TAU),
        ((30.0, 0.0, 0.0), 1.5, 0.0, TAU),
        ((30.0, 0.0, 0.0), f64::NAN, 0.0, TAU),
        ((30.0, 0.0, 0.0), f64::INFINITY, 0.0, TAU),
        ((30.0, 0.0, 0.0), 0.5, f64::NAN, TAU),
        ((30.0, 0.0, 0.0), 0.5, 0.0, f64::INFINITY),
    ] {
        let (mut app, mut session) = manual_view_app(vec![ellipse(
            20,
            p3(60.0, 35.0, 0.0),
            p3(0.0, 1.0, 1.0),
            p3(major_axis.0, major_axis.1, major_axis.2),
            ratio,
            start,
            sweep,
        )]);
        select(&mut session, 20);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a degenerate tilted ellipse is refused");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "major {major_axis:?} ratio {ratio} start {start} sweep {sweep}: {error}"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity_count(),
            before_entities
        );
    }

    for sweep in [
        0.0,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    ] {
        let (mut app, mut session) = manual_view_app(vec![ellipse(
            20,
            p3(60.0, 35.0, 0.0),
            p3(0.0, 1.0, 1.0),
            p3(30.0, 0.0, 0.0),
            0.5,
            0.0,
            sweep,
        )]);
        select(&mut session, 20);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let before_entities = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count();
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a tilted elliptical arc is refused");
        let text = format!("{error}");
        assert!(
            text.contains("drawsmartdim.ellipse_partial"),
            "sweep {sweep}: {text}"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity_count(),
            before_entities
        );
    }
}

#[test]
fn smart_dim_model_ellipse_ignores_a_drawview_rotate_record_for_the_first_view() {
    let center = p3(60.0, 35.0, 0.0);
    let normal = p3(0.0, 1.0, 1.0);
    let major = p3(30.0, 0.0, 0.0);
    let (mut app, mut session) = app_with(vec![ellipse(20, center, normal, major, 0.5, 0.0, TAU)]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_with(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "ISO".into(),
            scale: 1.0,
            rotate: Some(30.0),
            hidden: false,
        }),
    )
    .expect("DRAWVIEW ISO ROTATE 30");
    let layout = active_layout(&session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let iso_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_ISO")
        .expect("VIEW_ISO layer")
        .id;
    let record = app
        .drawing_view_rotations
        .get(&(DocumentId(1), layout, iso_layer))
        .copied()
        .expect("the VIEW_ISO rotation record");
    assert_eq!(record.0, 30.0);

    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let (paper_major, anchor) = expected_tilted_leader(&viewport, center, normal, major, 0.5);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("model selection still uses the first (top) view");
    check_dimension(&app, &outcome, paper_major, anchor, "Ø60.00");

    // If the record had been applied to the model selection, the anchor would
    // have been spun 30 degrees about the record centre.
    let (degrees, (cx, cy)) = record;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = anchor.0 - cx;
    let dy = anchor.1 - cy;
    let rotated = (cx + cos * dx - sin * dy, cy + sin * dx + cos * dy);
    assert!(
        (rotated.0 - anchor.0).hypot(rotated.1 - anchor.1) > 1e-6,
        "precondition: the record would move this anchor"
    );
}
