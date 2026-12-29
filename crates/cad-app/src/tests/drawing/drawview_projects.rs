
#[test]
fn drawview_projects_an_xy_circle_to_a_line_in_every_side_elevation() {
    for (direction, layer, expected) in [
        ("FRONT", "VIEW_FRONT", ((5.0, 3.0), (15.0, 3.0))),
        ("RIGHT", "VIEW_RIGHT", ((15.0, 3.0), (25.0, 3.0))),
        ("LEFT", "VIEW_LEFT", ((-25.0, 3.0), (-15.0, 3.0))),
        ("BACK", "VIEW_BACK", ((-15.0, 3.0), (-5.0, 3.0))),
    ] {
        let circle = entity(
            1,
            "AcDbCircle",
            circle_geometry((10.0, 20.0, 3.0), (0.0, 0.0, 1.0), 5.0),
            1,
        );
        let (mut app, mut session) = sheet_app(vec![circle]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect("DRAWVIEW direction");

        let drawing = drawing(&app);
        let rows = layer_entities(drawing, layer);
        assert_eq!(rows.len(), 1, "{direction}: one projected LINE");
        assert_eq!(
            rows[0].object.type_key, "AcDbLine",
            "{direction}: class key"
        );
        assert_segment(&rows[0].geometry, expected, direction);

        let top = layer_entities(drawing, "VIEW_TOP");
        assert_eq!(top.len(), 1, "{direction}: top copy");
        assert_eq!(top[0].object.type_key, "AcDbCircle");
        match &top[0].geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                assert!(
                    close(center.x, 10.0)
                        && close(center.y, 20.0)
                        && close(center.z, 0.0)
                        && close(normal.x, 0.0)
                        && close(normal.y, 0.0)
                        && close(normal.z, 1.0)
                        && close(*radius, 5.0),
                    "{direction}: top circle {center:?} {normal:?} {radius}"
                );
            }
            other => panic!("{direction}: expected top Circle, got {other:?}"),
        }
        let layout = drawing.layouts().next().expect("sheet");
        assert_eq!(layout.viewports.len(), 2, "{direction}: top + side");
    }
}

#[test]
fn drawview_bottom_keeps_a_circle_and_mirrors_an_arc_on_the_paper_plane() {
    let circle_shape = circle_geometry((10.0, 20.0, 0.0), (0.0, 0.0, 1.0), 5.0);
    let arc_shape = arc_geometry(
        (0.0, 0.0, 0.0),
        (0.0, 0.0, 1.0),
        5.0,
        std::f64::consts::FRAC_PI_6,
        std::f64::consts::FRAC_PI_2,
    );
    let circle = entity(1, "AcDbCircle", circle_shape.clone(), 1);
    let arc = entity(2, "AcDbArc", arc_shape.clone(), 2);
    let (mut app, mut session) = sheet_app(vec![circle, arc]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("BOTTOM"),
    )
    .expect("DRAWVIEW BOTTOM");

    let drawing = drawing(&app);
    let top = layer_entities(drawing, "VIEW_TOP");
    assert_eq!(top.len(), 2);
    assert_eq!(top[0].geometry, circle_shape, "top circle is unchanged");
    assert_eq!(top[1].geometry, arc_shape, "top arc is unchanged");

    let bottom = layer_entities(drawing, "VIEW_BOTTOM");
    assert_eq!(bottom.len(), 2);
    assert_eq!(bottom[1].object.type_key, "AcDbArc");
    match &bottom[0].geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert!(
                close(center.x, 10.0) && close(center.y, -20.0) && close(center.z, 0.0),
                "bottom circle center {center:?}"
            );
            assert!(close(normal.z, 1.0) && close(*radius, 5.0));
        }
        other => panic!("expected bottom Circle, got {other:?}"),
    }
    match &bottom[1].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(
                close(center.x, 0.0) && close(center.y, 0.0) && close(center.z, 0.0),
                "bottom arc center {center:?}"
            );
            assert!(close(normal.z, 1.0) && close(*radius, 5.0));
            assert!(
                close(*start, -std::f64::consts::FRAC_PI_6),
                "mirrored start {start}"
            );
            assert!(
                close(*sweep, -std::f64::consts::FRAC_PI_2),
                "mirrored sweep {sweep}"
            );
        }
        other => panic!("expected bottom Arc, got {other:?}"),
    }
    assert_arc_matches_projection(&arc_shape, &bottom[1].geometry, "BOTTOM", "bottom arc");
    assert_circle_set_matches_projection(
        &circle_shape,
        &bottom[0].geometry,
        "BOTTOM",
        "bottom circle",
    );
}

#[test]
fn drawview_front_keeps_an_xz_circle_and_arc_circular() {
    let circle_shape = circle_geometry((2.0, 4.0, 6.0), (0.0, 1.0, 0.0), 5.0);
    let arc_shape = arc_geometry(
        (0.0, 0.0, 0.0),
        (0.0, 1.0, 0.0),
        2.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let circle = entity(1, "AcDbCircle", circle_shape.clone(), 1);
    let arc = entity(2, "AcDbArc", arc_shape.clone(), 2);
    let (mut app, mut session) = sheet_app(vec![circle, arc]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");

    let drawing = drawing(&app);
    let front = layer_entities(drawing, "VIEW_FRONT");
    assert_eq!(front.len(), 2);
    match &front[0].geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert!(
                close(center.x, 2.0)
                    && close(center.y, 6.0)
                    && close(center.z, 0.0)
                    && close(normal.z, 1.0)
                    && close(*radius, 5.0),
                "front XZ circle {center:?} {normal:?} {radius}"
            );
        }
        other => panic!("expected front Circle, got {other:?}"),
    }
    match &front[1].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(
                close(center.x, 0.0) && close(center.y, 0.0) && close(center.z, 0.0),
                "front arc center {center:?}"
            );
            assert!(close(normal.z, 1.0) && close(*radius, 2.0));
            assert!(
                close(*start, std::f64::consts::PI),
                "front arc start {start}"
            );
            assert!(
                close(*sweep, -std::f64::consts::FRAC_PI_2),
                "front arc sweep {sweep}"
            );
        }
        other => panic!("expected front Arc, got {other:?}"),
    }
    assert_arc_matches_projection(&arc_shape, &front[1].geometry, "FRONT", "front XZ arc");
    assert_circle_set_matches_projection(
        &circle_shape,
        &front[0].geometry,
        "FRONT",
        "front XZ circle",
    );

    // The top view of the same XZ geometry is edge-on: both become LINEs.
    let top = layer_entities(drawing, "VIEW_TOP");
    assert_eq!(top.len(), 2);
    assert_segment(&top[0].geometry, ((-3.0, 4.0), (7.0, 4.0)), "top circle");
    assert_segment(&top[1].geometry, ((-2.0, 0.0), (0.0, 0.0)), "top arc");
}

#[test]
fn drawview_right_keeps_a_yz_circle_and_arc_circular() {
    // RIGHT has determinant -1 in 3D, but its restriction to the YZ plane
    // (a circle with normal +X) is orientation preserving in the paper frame:
    // the copy stays a circle/arc with the source parameter unchanged.
    let circle_shape = circle_geometry((3.0, 4.0, 5.0), (1.0, 0.0, 0.0), 4.0);
    let arc_shape = arc_geometry(
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        2.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let circle = entity(1, "AcDbCircle", circle_shape.clone(), 1);
    let arc = entity(2, "AcDbArc", arc_shape.clone(), 2);
    let (mut app, mut session) = sheet_app(vec![circle, arc]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("RIGHT"),
    )
    .expect("DRAWVIEW RIGHT");

    let drawing_ref = drawing(&app);
    let right = layer_entities(drawing_ref, "VIEW_RIGHT");
    assert_eq!(right.len(), 2);
    match &right[0].geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert!(
                close(center.x, 4.0)
                    && close(center.y, 5.0)
                    && close(center.z, 0.0)
                    && close(normal.z, 1.0)
                    && close(*radius, 4.0),
                "right YZ circle {center:?} {normal:?} {radius}"
            );
        }
        other => panic!("expected right Circle, got {other:?}"),
    }
    match &right[1].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(
                close(center.x, 0.0) && close(center.y, 0.0) && close(center.z, 0.0),
                "right arc center {center:?}"
            );
            assert!(close(normal.z, 1.0) && close(*radius, 2.0));
            assert!(close(*start, 0.0), "right arc start {start}");
            assert!(
                close(*sweep, std::f64::consts::FRAC_PI_2),
                "right arc sweep {sweep}"
            );
        }
        other => panic!("expected right Arc, got {other:?}"),
    }
    assert_arc_matches_projection(&arc_shape, &right[1].geometry, "RIGHT", "right YZ arc");
    assert_circle_set_matches_projection(
        &circle_shape,
        &right[0].geometry,
        "RIGHT",
        "right YZ circle",
    );

    // The top view of the same YZ geometry is edge-on: the circle is a Y span
    // at x = 3 and the arc at the origin spans y = 0..2.
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 2);
    assert_segment(&top[0].geometry, ((3.0, 0.0), (3.0, 8.0)), "top YZ circle");
    assert_segment(&top[1].geometry, ((0.0, 0.0), (0.0, 2.0)), "top YZ arc");
}

#[test]
fn drawview_front_and_back_project_a_tilted_arc_to_exact_ellipse_arcs() {
    let s = 1.0 / 3.0_f64.sqrt();
    let tilted = arc_geometry(
        (0.0, 0.0, 0.0),
        (s, s, s),
        1.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let ratio = 1.0 / 3.0_f64.sqrt();
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;

    // FRONT is a reflection here (det < 0): start shifts by theta and the
    // sweep direction reverses while the endpoint/midpoint images match.
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbArc", tilted.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let drawing_ref = drawing(&app);
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &front[0].geometry,
        (0.0, 0.0),
        (-diagonal, diagonal),
        ratio,
        std::f64::consts::FRAC_PI_3,
        -std::f64::consts::FRAC_PI_2,
        "tilted arc FRONT",
    );
    assert_arc_matches_projection(&tilted, &front[0].geometry, "FRONT", "tilted arc FRONT");
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_ellipse(
        &top[0].geometry,
        (0.0, 0.0),
        (-diagonal, diagonal),
        ratio,
        0.0,
        std::f64::consts::FRAC_PI_2,
        "tilted arc TOP",
    );
    assert_arc_matches_projection(&tilted, &top[0].geometry, "TOP", "tilted arc TOP");

    // BACK is orientation preserving: start = start - theta, sweep unchanged.
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbArc", tilted.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("BACK"),
    )
    .expect("DRAWVIEW BACK");
    let drawing_ref = drawing(&app);
    let back = layer_entities(drawing_ref, "VIEW_BACK");
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &back[0].geometry,
        (0.0, 0.0),
        (diagonal, diagonal),
        ratio,
        -std::f64::consts::FRAC_PI_3,
        std::f64::consts::FRAC_PI_2,
        "tilted arc BACK",
    );
    assert_arc_matches_projection(&tilted, &back[0].geometry, "BACK", "tilted arc BACK");
}

#[test]
fn drawview_projects_a_tilted_circle_to_a_full_ellipse() {
    let s = 1.0 / 3.0_f64.sqrt();
    let tilted = circle_geometry((0.0, 0.0, 0.0), (s, s, s), 1.0);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbCircle", tilted.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let drawing_ref = drawing(&app);
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_ellipse(
        &front[0].geometry,
        (0.0, 0.0),
        (
            -std::f64::consts::FRAC_1_SQRT_2,
            std::f64::consts::FRAC_1_SQRT_2,
        ),
        1.0 / 3.0_f64.sqrt(),
        0.0,
        std::f64::consts::TAU,
        "tilted circle FRONT",
    );
    assert_circle_set_matches_projection(&tilted, &front[0].geometry, "FRONT", "tilted circle");
    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2);
}

#[test]
fn drawview_front_projects_arcs_to_segments_covering_their_extrema() {
    let cases = [
        (0.0, std::f64::consts::FRAC_PI_2, ((10.0, 0.0), (15.0, 0.0))),
        (0.0, std::f64::consts::PI, ((5.0, 0.0), (15.0, 0.0))),
        (
            std::f64::consts::FRAC_PI_2,
            -std::f64::consts::FRAC_PI_2,
            ((10.0, 0.0), (15.0, 0.0)),
        ),
        (
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
            ((5.0, 0.0), (10.0, 0.0)),
        ),
        (1.3, std::f64::consts::TAU, ((5.0, 0.0), (15.0, 0.0))),
        (0.0, std::f64::consts::TAU + 0.5, ((5.0, 0.0), (15.0, 0.0))),
    ];
    for (start, sweep, expected) in cases {
        let arc = arc_geometry((10.0, 20.0, 0.0), (0.0, 0.0, 1.0), 5.0, start, sweep);
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbArc", arc, 1)]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview("FRONT"),
        )
        .expect("DRAWVIEW FRONT");
        let drawing_ref = drawing(&app);
        let front = layer_entities(drawing_ref, "VIEW_FRONT");
        assert_eq!(front.len(), 1, "start {start} sweep {sweep}");
        assert_eq!(
            front[0].object.type_key, "AcDbLine",
            "start {start} sweep {sweep}: class key"
        );
        assert_segment(
            &front[0].geometry,
            expected,
            &format!("arc start {start} sweep {sweep}"),
        );
    }
}
