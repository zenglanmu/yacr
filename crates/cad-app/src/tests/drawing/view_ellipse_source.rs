//! `DRAWVIEW` exact orthographic projection of model ELLIPSE geometry:
//! paper-parallel ellipses keep their shape, circular images become
//! CIRCLE/ARC, edge-on planes collapse to LINE segments spanning the projected
//! parameter range, and tilted planes project to exact ELLIPSE / elliptical
//! arcs. Point assertions compare each copied parameter point with the
//! authored view projection (`TOP`/`FRONT`/...).

use super::view_curves_helpers::*;
use super::*;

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
    let source = ellipse_geometry(
        (4.0, 5.0, 6.0),
        (0.0, s, s),
        (3.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    );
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
    assert_circle_set_matches_projection(
        &source,
        &top[0].geometry,
        "TOP",
        "tilted RIGHT top",
    );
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

#[test]
fn drawview_projects_partial_ellipse_arcs_with_the_same_mapping_as_arcs() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let ratio = 0.5 * s;
    let start = std::f64::consts::FRAC_PI_6;
    let sweep = std::f64::consts::FRAC_PI_2;
    let source = ellipse_geometry(
        (4.0, 5.0, 6.0),
        (0.0, s, s),
        (3.0, 0.0, 0.0),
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
        (4.0, 5.0),
        (3.0, 0.0),
        ratio,
        start,
        sweep,
        "tilted partial TOP",
    );
    assert_arc_matches_projection(&source, &top[0].geometry, "TOP", "tilted partial TOP");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &front[0].geometry,
        (4.0, 6.0),
        (3.0, 0.0),
        ratio,
        -start,
        -sweep,
        "tilted partial FRONT",
    );
    assert_arc_matches_projection(
        &source,
        &front[0].geometry,
        "FRONT",
        "tilted partial FRONT",
    );

    // BOTTOM mirrors a paper-plane partial ellipse: start -> -start, sweep -> -sweep.
    let flat = xy_ellipse((10.0, 20.0, 0.0), 8.0, 0.5, start, sweep);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", flat.clone(), 1)]);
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
        -start,
        -sweep,
        "flat partial BOTTOM",
    );
    assert_arc_matches_projection(&flat, &bottom[0].geometry, "BOTTOM", "flat partial BOTTOM");

    // FRONT (edge-on) spans the projected parameter range, including interior
    // extremes.
    for (start, sweep, lo, hi) in [
        (
            std::f64::consts::FRAC_PI_6,
            std::f64::consts::FRAC_PI_2,
            -4.0,
            4.0 * 3.0_f64.sqrt(),
        ),
        (
            std::f64::consts::FRAC_PI_4 * 3.0,
            std::f64::consts::FRAC_PI_2,
            -8.0,
            -4.0 * 2.0_f64.sqrt(),
        ),
    ] {
        let flat = xy_ellipse((10.0, 20.0, 0.0), 8.0, 0.5, start, sweep);
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", flat, 1)]);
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
        assert_eq!(front[0].object.type_key, "AcDbLine");
        assert_segment(
            &front[0].geometry,
            ((10.0 + lo, 0.0), (10.0 + hi, 0.0)),
            &format!("flat partial FRONT start {start} sweep {sweep}"),
        );
    }
}

#[test]
fn drawview_ellipse_copies_follow_source_order_keep_draw_order_and_class_keys() {
    let entities = vec![
        entity(
            1,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
            11,
        ),
        entity(
            2,
            "AcDbEllipse",
            xy_ellipse((20.0, 0.0, 0.0), 8.0, 0.5, 0.0, TAU),
            12,
        ),
        entity(
            3,
            "AcDbEllipse",
            xy_ellipse((50.0, 0.0, 0.0), 5.0, 1.0, 0.0, TAU),
            13,
        ),
        entity(
            4,
            "AcDbCircle",
            circle_geometry((70.0, 0.0, 0.0), (0.0, 0.0, 1.0), 2.0),
            14,
        ),
        entity(
            5,
            "AcDbArc",
            arc_geometry(
                (90.0, 0.0, 0.0),
                (0.0, 0.0, 1.0),
                2.0,
                0.0,
                std::f64::consts::FRAC_PI_2,
            ),
            15,
        ),
        entity(
            6,
            "AcDbPoint",
            SemanticGeometry::Point(point3(1.0, 2.0, 3.0)),
            16,
        ),
    ];
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    assert_eq!(outcome.objects.len(), 12, "6 top + 6 front copies");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 6);
    let top_kinds: Vec<&str> = top
        .iter()
        .map(|row| match &row.geometry {
            SemanticGeometry::Line { .. } => "line",
            SemanticGeometry::Ellipse { .. } => "ellipse",
            SemanticGeometry::Circle { .. } => "circle",
            SemanticGeometry::Arc { .. } => "arc",
            SemanticGeometry::Point(_) => "point",
            _ => "other",
        })
        .collect();
    assert_eq!(
        top_kinds,
        ["line", "ellipse", "circle", "circle", "arc", "point"]
    );
    assert_eq!(
        top.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13, 14, 15, 16]
    );
    assert_eq!(
        top.iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        [
            "AcDbLine",
            "AcDbEllipse",
            "AcDbCircle",
            "AcDbCircle",
            "AcDbArc",
            "AcDbPoint"
        ]
    );

    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 6);
    assert!(matches!(&front[0].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[1].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[2].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[3].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[4].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[5].geometry, SemanticGeometry::Point(_)));
    assert_eq!(
        front.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13, 14, 15, 16]
    );
    assert_eq!(
        front
            .iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        [
            "AcDbLine",
            "AcDbLine",
            "AcDbLine",
            "AcDbLine",
            "AcDbLine",
            "AcDbPoint"
        ],
        "projected ellipses/circles/arcs are classified as LINE copies"
    );
    assert_segment(&front[0].geometry, ((0.0, 0.0), (10.0, 0.0)), "front line");
    assert_segment(
        &front[1].geometry,
        ((12.0, 0.0), (28.0, 0.0)),
        "front ellipse",
    );
    assert_segment(
        &front[2].geometry,
        ((45.0, 0.0), (55.0, 0.0)),
        "front round ellipse",
    );
    assert_segment(
        &front[3].geometry,
        ((68.0, 0.0), (72.0, 0.0)),
        "front circle",
    );
    assert_segment(&front[4].geometry, ((90.0, 0.0), (92.0, 0.0)), "front arc");
    let SemanticGeometry::Point(pointed) = &front[5].geometry else {
        panic!("expected front POINT");
    };
    assert!(close(pointed.x, 1.0) && close(pointed.y, 3.0) && close(pointed.z, 0.0));
}

#[test]
fn drawview_accepts_an_ellipse_only_model_and_fits_both_projections() {
    let source = xy_ellipse((10.0, 20.0, 0.0), 8.0, 0.5, 0.0, TAU);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source, 1)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("an ellipse-only model produces a view (not drawing.view_empty)");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1, "top copy");
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1, "front copy");
    assert_eq!(front[0].object.type_key, "AcDbLine");
    assert_segment(
        &front[0].geometry,
        ((2.0, 0.0), (18.0, 0.0)),
        "ellipse-only front",
    );

    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + side viewports");
    // The top layer's ellipse bounds are (2,16)-(18,24); the front layer's
    // line bounds are (2,0)-(18,0).
    assert_view_centered(&layout.viewports[0], (10.0, 20.0), "ellipse-only top fit");
    assert_view_centered(&layout.viewports[1], (10.0, 0.0), "ellipse-only front fit");
}

#[test]
fn drawview_standard_projects_an_xy_ellipse_onto_three_layers() {
    let source = xy_ellipse((10.0, 20.0, 3.0), 8.0, 0.5, 0.0, TAU);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source, 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("STANDARD"),
    )
    .expect("DRAWVIEW STANDARD");
    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 3);

    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &top[0].geometry,
        (10.0, 20.0),
        (8.0, 0.0),
        0.5,
        0.0,
        TAU,
        "standard top ellipse",
    );
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbLine");
    assert_segment(
        &front[0].geometry,
        ((2.0, 3.0), (18.0, 3.0)),
        "standard front ellipse",
    );
    let right = layer_entities(drawing_ref, "VIEW_RIGHT");
    assert_eq!(right.len(), 1);
    assert_eq!(right[0].object.type_key, "AcDbLine");
    assert_segment(
        &right[0].geometry,
        ((16.0, 3.0), (24.0, 3.0)),
        "standard right ellipse",
    );
    assert_view_centered(&layout.viewports[0], (10.0, 20.0), "ellipse standard top fit");
    assert_view_centered(&layout.viewports[1], (10.0, 3.0), "ellipse standard front fit");
    assert_view_centered(&layout.viewports[2], (20.0, 3.0), "ellipse standard right fit");
}
