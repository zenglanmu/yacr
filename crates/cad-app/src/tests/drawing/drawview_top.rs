
const TAU: f64 = std::f64::consts::TAU;

fn ellipse_geometry(
    center: (f64, f64, f64),
    normal: (f64, f64, f64),
    major_axis: (f64, f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    SemanticGeometry::Ellipse {
        center: point3(center.0, center.1, center.2),
        normal: point3(normal.0, normal.1, normal.2),
        major_axis: point3(major_axis.0, major_axis.1, major_axis.2),
        ratio,
        start,
        sweep,
    }
}

fn xy_ellipse(
    center: (f64, f64, f64),
    rx: f64,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    ellipse_geometry(center, (0.0, 0.0, 1.0), (rx, 0.0, 0.0), ratio, start, sweep)
}

/// The `(normal, major_axis)` pair of a tilted ellipse whose major axis is
/// `rx` long and whose TOP (XY) image is a circle of radius `minor`: the plane
/// is rotated about its minor axis (along +Y) by `acos(minor / rx)`, so the
/// projected major axis shrinks to the minor length.
fn circle_image_ellipse(rx: f64, minor: f64) -> ((f64, f64, f64), (f64, f64, f64)) {
    let (sin, cos) = (minor / rx).acos().sin_cos();
    let normal = (-sin, 0.0, cos);
    let major = (rx * cos, 0.0, rx * sin);
    (normal, major)
}

#[test]
fn drawview_top_keeps_an_xy_ellipse_exact_and_canonicalises_a_full_sweep() {
    let angle = std::f64::consts::FRAC_PI_6;
    let cases = [
        ((8.0, 0.0), 0.0, TAU),
        ((8.0 * angle.cos(), 8.0 * angle.sin()), 0.0, TAU),
        // A full clockwise sweep is still the whole ellipse: the copy is
        // canonical (start 0, sweep +2π).
        ((8.0, 0.0), 1.1, -TAU),
    ];
    for (major, start, sweep) in cases {
        let source = ellipse_geometry(
            (10.0, 20.0, 0.0),
            (0.0, 0.0, 1.0),
            (major.0, major.1, 0.0),
            0.5,
            start,
            sweep,
        );
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source.clone(), 1)]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview("FRONT"),
        )
        .expect("DRAWVIEW FRONT");
        let drawing_ref = drawing(&app);
        let top = layer_entities(drawing_ref, "VIEW_TOP");
        assert_eq!(top.len(), 1);
        assert_eq!(top[0].object.type_key, "AcDbEllipse");
        assert_ellipse(
            &top[0].geometry,
            (10.0, 20.0),
            major,
            0.5,
            0.0,
            TAU,
            &format!("top XY ellipse {major:?}"),
        );
        assert_circle_set_matches_projection(
            &source,
            &top[0].geometry,
            "TOP",
            &format!("top XY ellipse {major:?}"),
        );
        // FRONT (edge-on) keeps the X extent of the projected ellipse: both
        // semiaxis vectors contribute.
        let front = layer_entities(drawing_ref, "VIEW_FRONT");
        assert_eq!(front.len(), 1);
        assert_eq!(front[0].object.type_key, "AcDbLine");
        let half_x = major.0.hypot(major.1 * 0.5);
        assert_segment(
            &front[0].geometry,
            ((10.0 - half_x, 0.0), (10.0 + half_x, 0.0)),
            &format!("front XY ellipse {major:?}"),
        );
    }
}

#[test]
fn drawview_side_elevations_collapse_an_xy_ellipse_to_diameters() {
    let source = xy_ellipse((10.0, 20.0, 3.0), 8.0, 0.5, 0.0, TAU);
    for (direction, layer, expected) in [
        ("FRONT", "VIEW_FRONT", ((2.0, 3.0), (18.0, 3.0))),
        ("RIGHT", "VIEW_RIGHT", ((16.0, 3.0), (24.0, 3.0))),
        ("LEFT", "VIEW_LEFT", ((-24.0, 3.0), (-16.0, 3.0))),
        ("BACK", "VIEW_BACK", ((-18.0, 3.0), (-2.0, 3.0))),
    ] {
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source.clone(), 1)]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect("DRAWVIEW direction");
        let drawing_ref = drawing(&app);
        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(rows.len(), 1, "{direction}: one projected LINE");
        assert_eq!(
            rows[0].object.type_key, "AcDbLine",
            "{direction}: class key"
        );
        assert_segment(&rows[0].geometry, expected, direction);
        let top = layer_entities(drawing_ref, "VIEW_TOP");
        assert_eq!(top.len(), 1, "{direction}: top copy");
        assert_eq!(top[0].object.type_key, "AcDbEllipse");
        assert_ellipse(
            &top[0].geometry,
            (10.0, 20.0),
            (8.0, 0.0),
            0.5,
            0.0,
            TAU,
            direction,
        );
        assert_circle_set_matches_projection(&source, &top[0].geometry, "TOP", direction);
        let layout = drawing_ref.layouts().next().expect("sheet");
        assert_eq!(layout.viewports.len(), 2, "{direction}: top + side");
    }
}

#[test]
fn drawview_bottom_keeps_an_xy_ellipse_parallel() {
    let source = xy_ellipse((10.0, 20.0, 3.0), 8.0, 0.5, 0.0, TAU);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("BOTTOM"),
    )
    .expect("DRAWVIEW BOTTOM");
    let drawing_ref = drawing(&app);
    let bottom = layer_entities(drawing_ref, "VIEW_BOTTOM");
    assert_eq!(bottom.len(), 1);
    assert_eq!(bottom[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &bottom[0].geometry,
        (10.0, -20.0),
        (8.0, 0.0),
        0.5,
        0.0,
        TAU,
        "bottom XY ellipse",
    );
    assert_circle_set_matches_projection(
        &source,
        &bottom[0].geometry,
        "BOTTOM",
        "bottom XY ellipse",
    );
}

#[test]
fn drawview_projects_a_tilted_ellipse_plane_to_an_exact_ellipse_or_line() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let ratio = 0.5 * s;
    let source = ellipse_geometry((4.0, 5.0, 6.0), (0.0, s, s), (3.0, 0.0, 0.0), 0.5, 0.0, TAU);
    // TOP (identity) and FRONT (a mirror) keep the tilted plane as a tilted
    // ellipse: major X, minor shrunk to 3/(2√2).
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &top[0].geometry,
        (4.0, 5.0),
        (3.0, 0.0),
        ratio,
        0.0,
        TAU,
        "tilted TOP",
    );
    assert_circle_set_matches_projection(&source, &top[0].geometry, "TOP", "tilted TOP");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &front[0].geometry,
        (4.0, 6.0),
        (3.0, 0.0),
        ratio,
        0.0,
        TAU,
        "tilted FRONT",
    );
    assert_circle_set_matches_projection(&source, &front[0].geometry, "FRONT", "tilted FRONT");

    // RIGHT (a reflection in 3D) sees the same plane edge-on: a LINE along the
    // projected minor axis, spanning ±3/2.
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source.clone(), 1)]);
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
    assert_eq!(right.len(), 1);
    assert_eq!(right[0].object.type_key, "AcDbLine");
    assert_segment(
        &right[0].geometry,
        (
            (5.0 - 1.5 * s, 6.0 + 1.5 * s),
            (5.0 + 1.5 * s, 6.0 - 1.5 * s),
        ),
        "tilted RIGHT",
    );
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &top[0].geometry,
        (4.0, 5.0),
        (3.0, 0.0),
        ratio,
        0.0,
        TAU,
        "tilted RIGHT top",
    );
    assert_circle_set_matches_projection(&source, &top[0].geometry, "TOP", "tilted RIGHT top");
}

#[test]
fn drawview_projects_a_circular_ellipse_image_to_a_circle_or_arc() {
    // ratio 1 on the paper plane: a circle stored as an ELLIPSE.
    let round = xy_ellipse((10.0, 20.0, 0.0), 5.0, 1.0, 0.0, TAU);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", round.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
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
                "round ellipse top circle {center:?} {normal:?} {radius}"
            );
        }
        other => panic!("expected top Circle, got {other:?}"),
    }
    assert_circle_set_matches_projection(&round, &top[0].geometry, "TOP", "round ellipse top");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbLine");
    assert_segment(
        &front[0].geometry,
        ((5.0, 0.0), (15.0, 0.0)),
        "round ellipse front",
    );

    // A tilted ellipse plane whose TOP image is a circle: full -> CIRCLE,
    // partial -> ARC with the projected parameter range.
    let (normal, major) = circle_image_ellipse(8.0, 4.0);
    let full = ellipse_geometry((10.0, 20.0, 0.0), normal, major, 0.5, 0.0, TAU);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", full.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbCircle");
    match &top[0].geometry {
        SemanticGeometry::Circle { center, radius, .. } => {
            assert!(close(center.x, 10.0) && close(center.y, 20.0) && close(center.z, 0.0));
            assert!(close(*radius, 4.0), "circular image radius {radius}");
        }
        other => panic!("expected circular image CIRCLE, got {other:?}"),
    }
    assert_circle_set_matches_projection(&full, &top[0].geometry, "TOP", "circular image");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(
        front.len(),
        1,
        "the circular-image ellipse is edge-on in FRONT"
    );
    assert_eq!(front[0].object.type_key, "AcDbLine");
    assert_segment(
        &front[0].geometry,
        (
            (10.0 - 4.0, -4.0 * 3.0_f64.sqrt()),
            (10.0 + 4.0, 4.0 * 3.0_f64.sqrt()),
        ),
        "circular image edge-on FRONT",
    );

    let start = std::f64::consts::FRAC_PI_6;
    let sweep = std::f64::consts::FRAC_PI_2;
    let partial = ellipse_geometry((10.0, 20.0, 0.0), normal, major, 0.5, start, sweep);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", partial.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbArc");
    match &top[0].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start: arc_start,
            sweep: arc_sweep,
        } => {
            assert!(
                close(center.x, 10.0)
                    && close(center.y, 20.0)
                    && close(center.z, 0.0)
                    && close(normal.x, 0.0)
                    && close(normal.y, 0.0)
                    && close(normal.z, 1.0)
                    && close(*radius, 4.0)
                    && close(*arc_start, start)
                    && close(*arc_sweep, sweep),
                "circular image arc {center:?} {normal:?} {radius} {arc_start} {arc_sweep}"
            );
        }
        other => panic!("expected circular image ARC, got {other:?}"),
    }
    assert_arc_matches_projection(&partial, &top[0].geometry, "TOP", "circular image arc");
}
