//! `DRAWVIEW` exact `Body3d` curve sources: Circle/Arc conversion, placement
//! application and the reflected-placement normal flip.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;
use crate::app_drawing_view_body::body_source_edges;
use cad_domain::{BrepCurve, BrepPlacement, SemanticGeometry};

#[test]
fn drawview_projects_exact_body_circles_and_arcs_and_skips_unsupported_edges() {
    let circle_top = BrepCurve::Circle {
        center: point3(10.0, 20.0, 20.0),
        normal: point3(0.0, 0.0, 1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let circle_bottom = BrepCurve::Circle {
        center: point3(10.0, 20.0, 0.0),
        normal: point3(0.0, 0.0, -1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
    };
    let half_arc = BrepCurve::Arc {
        center: point3(40.0, 20.0, 0.0),
        normal: point3(0.0, 0.0, 1.0),
        u_dir: point3(1.0, 0.0, 0.0),
        radius: 5.0,
        start: point3(45.0, 20.0, 0.0),
        end: point3(35.0, 20.0, 0.0),
    };
    let unsupported = BrepCurve::Unsupported {
        type_key: "INTVCURVE".into(),
    };
    let entity = exact_body_entity(
        10,
        single_face_brep(vec![circle_top, circle_bottom, half_arc, unsupported], None),
    );

    let rows = body_source_edges(&entity, body_of(&entity));
    assert_eq!(
        rows.len(),
        3,
        "two circles and one arc; the unsupported edge is skipped"
    );
    assert_eq!(
        rows.iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        ["AcDbCircle", "AcDbCircle", "AcDbArc"]
    );
    match &rows[0].geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => assert!(
            close(center.x, 10.0)
                && close(center.y, 20.0)
                && close(center.z, 20.0)
                && close(normal.z, 1.0)
                && close(*radius, 5.0),
            "top circle {center:?} {normal:?} {radius}"
        ),
        other => panic!("expected top Circle, got {other:?}"),
    }
    match &rows[1].geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => assert!(
            close(center.x, 10.0)
                && close(center.y, 20.0)
                && close(center.z, 0.0)
                && close(normal.z, -1.0)
                && close(*radius, 5.0),
            "bottom circle {center:?} {normal:?} {radius}"
        ),
        other => panic!("expected bottom Circle, got {other:?}"),
    }
    match &rows[2].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(
                close(center.x, 40.0)
                    && close(center.y, 20.0)
                    && close(center.z, 0.0)
                    && close(normal.z, 1.0)
                    && close(*radius, 5.0),
                "arc {center:?} {normal:?} {radius}"
            );
            assert!(close(*start, 0.0), "arc start {start}");
            assert!(
                close(*sweep, std::f64::consts::PI),
                "upper half arc sweep {sweep}"
            );
        }
        other => panic!("expected Arc, got {other:?}"),
    }

    let (mut app, mut session) = sheet_app(vec![entity]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("an exact body with circles/arcs produces a view");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 3, "TOP: two circles and one arc");
    assert_eq!(
        top.iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        ["AcDbCircle", "AcDbCircle", "AcDbArc"]
    );
    for index in [0usize, 1usize] {
        match &top[index].geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => assert!(
                close(center.x, 10.0)
                    && close(center.y, 20.0)
                    && close(center.z, 0.0)
                    && close(normal.x, 0.0)
                    && close(normal.y, 0.0)
                    && close(normal.z, 1.0)
                    && close(*radius, 5.0),
                "TOP circles[0]/[1] coincide: {center:?} {normal:?} {radius}"
            ),
            other => panic!("expected top-projected Circle, got {other:?}"),
        }
    }
    match &top[2].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(
                close(center.x, 40.0)
                    && close(center.y, 20.0)
                    && close(center.z, 0.0)
                    && close(normal.z, 1.0)
                    && close(*radius, 5.0),
                "TOP arc {center:?} {normal:?} {radius}"
            );
            assert!(close(*start, 0.0), "TOP arc start {start}");
            assert!(close(*sweep, std::f64::consts::PI), "TOP arc sweep {sweep}");
        }
        other => panic!("expected top-projected Arc, got {other:?}"),
    }

    // Front: both circles are edge-on (diameter lines at z=20 and z=0) and the
    // XY half arc is edge-on (the x-span 35..45 at z=0).
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 3, "FRONT: three edge-on LINE copies");
    for row in &front {
        assert_eq!(row.object.type_key, "AcDbLine");
    }
    assert_segment(
        &front[0].geometry,
        ((5.0, 20.0), (15.0, 20.0)),
        "top circle edge-on",
    );
    assert_segment(
        &front[1].geometry,
        ((5.0, 0.0), (15.0, 0.0)),
        "bottom circle edge-on",
    );
    assert_segment(
        &front[2].geometry,
        ((35.0, 0.0), (45.0, 0.0)),
        "half arc edge-on",
    );
}

#[test]
fn drawview_applies_the_brep_placement_to_lines_circles_and_arcs() {
    // ACIS row-vector placement: world = 2·(p · M) + (10, 0, 0), where M is a
    // +90° turn about +Z (x' = -y, y' = x).
    let placement = BrepPlacement {
        matrix: [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
        translation: point3(10.0, 0.0, 0.0),
        scale: 2.0,
    };
    let entity = exact_body_entity(
        10,
        single_face_brep(
            vec![
                line_curve((0.0, 0.0, 0.0), (1.0, 0.0, 0.0)),
                BrepCurve::Circle {
                    center: point3(0.0, 0.0, 0.0),
                    normal: point3(0.0, 0.0, 1.0),
                    u_dir: point3(1.0, 0.0, 0.0),
                    radius: 1.0,
                },
                BrepCurve::Arc {
                    center: point3(0.0, 0.0, 0.0),
                    normal: point3(0.0, 0.0, 1.0),
                    u_dir: point3(1.0, 0.0, 0.0),
                    radius: 1.0,
                    start: point3(1.0, 0.0, 0.0),
                    end: point3(0.0, 1.0, 0.0),
                },
            ],
            Some(placement),
        ),
    );

    let rows = body_source_edges(&entity, body_of(&entity));
    assert_eq!(rows.len(), 3);
    match &rows[0].geometry {
        SemanticGeometry::Line { start, end } => assert!(
            close(start.x, 10.0)
                && close(start.y, 0.0)
                && close(start.z, 0.0)
                && close(end.x, 10.0)
                && close(end.y, 2.0)
                && close(end.z, 0.0),
            "placed line {start:?} -> {end:?}"
        ),
        other => panic!("expected placed Line, got {other:?}"),
    }
    match &rows[1].geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => assert!(
            close(center.x, 10.0)
                && close(center.y, 0.0)
                && close(center.z, 0.0)
                && close(normal.x, 0.0)
                && close(normal.y, 0.0)
                && close(normal.z, 1.0)
                && close(*radius, 2.0),
            "placed circle {center:?} {normal:?} {radius}"
        ),
        other => panic!("expected placed Circle, got {other:?}"),
    }
    match &rows[2].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(
                close(center.x, 10.0)
                    && close(center.y, 0.0)
                    && close(center.z, 0.0)
                    && close(normal.z, 1.0)
                    && close(*radius, 2.0),
                "placed arc {center:?} {normal:?} {radius}"
            );
            assert!(
                close(*start, std::f64::consts::FRAC_PI_2),
                "placed arc start {start}"
            );
            assert!(
                close(*sweep, std::f64::consts::FRAC_PI_2),
                "placed arc sweep {sweep}"
            );
            let start_point = curve_point(&rows[2].geometry, *start);
            let end_point = curve_point(&rows[2].geometry, *start + *sweep);
            assert!(
                close(start_point.x, 10.0)
                    && close(start_point.y, 2.0)
                    && close(end_point.x, 8.0)
                    && close(end_point.y, 0.0),
                "placed arc endpoints {start_point:?} -> {end_point:?}"
            );
        }
        other => panic!("expected placed Arc, got {other:?}"),
    }

    let (mut app, mut session) = sheet_app(vec![entity]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("a placed exact body produces a view");
    assert_eq!(outcome.objects.len(), 5, "3 top + 2 front copies");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 3);
    assert_eq!(
        top.iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        ["AcDbLine", "AcDbCircle", "AcDbArc"]
    );
    assert_segment(
        &top[0].geometry,
        ((10.0, 0.0), (10.0, 2.0)),
        "placed top line",
    );
    match &top[1].geometry {
        SemanticGeometry::Circle { center, radius, .. } => assert!(
            close(center.x, 10.0)
                && close(center.y, 0.0)
                && close(center.z, 0.0)
                && close(*radius, 2.0),
            "placed top circle {center:?} {radius}"
        ),
        other => panic!("expected placed top Circle, got {other:?}"),
    }
    match &top[2].geometry {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            assert!(
                close(center.x, 10.0)
                    && close(center.y, 0.0)
                    && close(center.z, 0.0)
                    && close(*radius, 2.0),
                "placed top arc {center:?} {radius}"
            );
            assert!(
                close(*start, std::f64::consts::FRAC_PI_2)
                    && close(*sweep, std::f64::consts::FRAC_PI_2),
                "placed top arc start/sweep {start}/{sweep}"
            );
        }
        other => panic!("expected placed top Arc, got {other:?}"),
    }

    // Front: the placed line runs along paper x = 10 at z = 0 → a point, so
    // it collapses and is skipped; the circle and arc become edge-on lines.
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 2, "the collapsed placed line is skipped");
    for row in &front {
        assert_eq!(row.object.type_key, "AcDbLine");
    }
    assert_segment(
        &front[0].geometry,
        ((8.0, 0.0), (12.0, 0.0)),
        "placed circle edge-on",
    );
    assert_segment(
        &front[1].geometry,
        ((8.0, 0.0), (10.0, 0.0)),
        "placed arc edge-on",
    );
}

#[test]
fn body_source_edges_negates_the_arc_normal_under_a_reflected_placement() {
    // x → -x reflection: the quarter arc +x → +y about +z maps to the quarter
    // arc (-1,0,0) → (0,1,0) traversed the other way, so the world normal must
    // flip to -z for the domain's positive (counter-clockwise) sweep to trace
    // the same point set.
    let placement = BrepPlacement {
        matrix: [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: point3(0.0, 0.0, 0.0),
        scale: 1.0,
    };
    let entity = exact_body_entity(
        10,
        single_face_brep(
            vec![BrepCurve::Arc {
                center: point3(0.0, 0.0, 0.0),
                normal: point3(0.0, 0.0, 1.0),
                u_dir: point3(1.0, 0.0, 0.0),
                radius: 1.0,
                start: point3(1.0, 0.0, 0.0),
                end: point3(0.0, 1.0, 0.0),
            }],
            Some(placement),
        ),
    );
    let rows = body_source_edges(&entity, body_of(&entity));
    assert_eq!(rows.len(), 1);
    let SemanticGeometry::Arc {
        center,
        normal,
        radius,
        start,
        sweep,
    } = &rows[0].geometry
    else {
        panic!("expected Arc, got {:?}", rows[0].geometry);
    };
    assert!(
        close(center.x, 0.0) && close(center.y, 0.0) && close(center.z, 0.0) && close(*radius, 1.0),
        "reflected arc {center:?} {radius}"
    );
    assert!(
        close(normal.x, 0.0) && close(normal.y, 0.0) && close(normal.z, -1.0),
        "reflected arc normal must flip to -Z: {normal:?}"
    );
    assert!(close(*start, 0.0), "reflected arc start {start}");
    assert!(
        close(*sweep, std::f64::consts::FRAC_PI_2),
        "reflected arc sweep {sweep}"
    );
    let start_point = curve_point(&rows[0].geometry, *start);
    let end_point = curve_point(&rows[0].geometry, *start + *sweep);
    assert!(
        close(start_point.x, -1.0)
            && close(start_point.y, 0.0)
            && close(end_point.x, 0.0)
            && close(end_point.y, 1.0),
        "reflected arc endpoints {start_point:?} -> {end_point:?}"
    );
}
