//! `SKETCHFILLET`/`SKETCHCHAMFER` on two model-space LINEs without a shared
//! endpoint: the corner comes from the intersection of the infinite lines,
//! each line is trimmed or extended to its tangent/cut point, crossings and
//! T-junctions are refused as `crossing`, and parallel distinct lines report
//! `parallel` (collinear overlapping lines still report `collinear`).

use super::draw2_batch::{ent, entity, p3, select, undo, undo_depth};
use super::sketch_chamfer::{assert_refused as assert_chamfer_refused, exec_sketch_chamfer};
use super::sketch_fillet::{
    arc_of, assert_line, assert_point, assert_refused, build_with_layers, exec_sketch_fillet,
    two_line_app,
};
use super::*;

#[test]
fn fillet_extends_a_line_to_a_corner_outside_the_segments() {
    let (mut app, mut session) = two_line_app(
        (p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), p3(0.0, 5.0, 0.0)),
        (5, 7),
    );
    let outcome = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(outcome.objects[0].0, 1);
    assert_eq!(outcome.objects[1].0, 2);
    assert_eq!(outcome.objects[2].0, 3);
    assert_eq!(undo_depth(&app), 1);

    assert_line(&app, 1, p3(2.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 2.0, 0.0), p3(0.0, 5.0, 0.0));
    let arc = entity(&app, 3);
    assert_eq!(arc.layer, LayerId(0));
    assert_eq!(arc.space, SpaceId::Model);
    assert_eq!(arc.draw_order, 8, "new max draw order + 1");
    assert_eq!(arc.object.type_key, "AcDbArc");
    let (center, normal, radius, start, sweep) = arc_of(&app, 3);
    assert_point(center, p3(2.0, 2.0, 0.0));
    assert_point(normal, p3(0.0, 0.0, 1.0));
    assert!((radius - 2.0).abs() < 1e-9);
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!(
        (sweep + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{sweep}"
    );

    undo(&mut app, &mut session);
    assert_eq!(undo_depth(&app), 0);
    assert_line(&app, 1, p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 0.0, 0.0), p3(0.0, 5.0, 0.0));
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(3))
            .is_none(),
        "one undo removes the arc"
    );
}

#[test]
fn fillet_extends_both_lines_when_the_intersection_is_outside_both_segments() {
    let (mut app, mut session) = two_line_app(
        (p3(5.0, 0.0, 0.0), p3(9.0, 0.0, 0.0)),
        (p3(0.0, 3.0, 0.0), p3(0.0, 7.0, 0.0)),
        (0, 1),
    );
    let outcome = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    assert_eq!(outcome.objects[2].0, 3);
    assert_line(&app, 1, p3(2.0, 0.0, 0.0), p3(9.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 2.0, 0.0), p3(0.0, 7.0, 0.0));
    let (center, _normal, radius, start, sweep) = arc_of(&app, 3);
    assert_point(center, p3(2.0, 2.0, 0.0));
    assert!((radius - 2.0).abs() < 1e-9);
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!(
        (sweep + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{sweep}"
    );
}

#[test]
fn fillet_replaces_the_stored_end_when_it_is_the_near_endpoint() {
    let (mut app, mut session) = two_line_app(
        (p3(10.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), p3(0.0, 5.0, 0.0)),
        (0, 1),
    );
    exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    assert_line(&app, 1, p3(10.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 2.0, 0.0), p3(0.0, 5.0, 0.0));
    let (center, _normal, _radius, start, sweep) = arc_of(&app, 3);
    assert_point(center, p3(2.0, 2.0, 0.0));
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!(
        (sweep + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{sweep}"
    );
}

#[test]
fn fillet_allows_a_tangent_point_past_the_near_endpoint_but_refuses_past_the_far_endpoint() {
    let first = (p3(1.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    let second = (p3(0.0, 0.0, 0.0), p3(0.0, 5.0, 0.0));
    let (mut app, mut session) = two_line_app(first, second, (0, 1));
    exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    assert_line(&app, 1, p3(2.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 2.0, 0.0), p3(0.0, 5.0, 0.0));
    let (center, _normal, _radius, _start, _sweep) = arc_of(&app, 3);
    assert_point(center, p3(2.0, 2.0, 0.0));

    // The near endpoint of line 1 is only 1 from P, but the bound is the far
    // endpoint (10). r = 5 already equals the shorter far arm of line 2.
    for radius in [5.0, 11.0] {
        let (mut app, mut session) = two_line_app(first, second, (0, 1));
        assert_refused(&mut app, &mut session, radius, "sketchfillet.too_large");
    }
}

#[test]
fn fillet_handles_a_thirty_degree_extension_corner() {
    let theta = std::f64::consts::FRAC_PI_6;
    let b = p3(10.0 * theta.cos(), 10.0 * theta.sin(), 0.0);
    let (mut app, mut session) = two_line_app(
        (p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), b),
        (0, 1),
    );
    let outcome = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    let arc_id = outcome.objects[2].0;
    let t = 2.0 / (theta * 0.5).tan();
    assert_line(&app, 1, p3(t, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(t * theta.cos(), t * theta.sin(), 0.0), b);
    let (center, _normal, radius, start, sweep) = arc_of(&app, arc_id);
    assert_point(center, p3(t, 2.0, 0.0));
    assert!((radius - 2.0).abs() < 1e-9);
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!(
        (sweep + 5.0 * std::f64::consts::PI / 6.0).abs() < 1e-9,
        "{sweep}"
    );
}

#[test]
fn fillet_handles_a_one_hundred_twenty_degree_extension_corner() {
    let theta = 2.0 * std::f64::consts::PI / 3.0;
    let b = p3(10.0 * theta.cos(), 10.0 * theta.sin(), 0.0);
    let (mut app, mut session) = two_line_app(
        (p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), b),
        (0, 1),
    );
    let outcome = exec_sketch_fillet(&mut app, &mut session, 2.0).unwrap();
    let arc_id = outcome.objects[2].0;
    let t = 2.0 / (theta * 0.5).tan();
    assert_line(&app, 1, p3(t, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(t * theta.cos(), t * theta.sin(), 0.0), b);
    let (center, _normal, radius, start, sweep) = arc_of(&app, arc_id);
    assert_point(center, p3(t, 2.0, 0.0));
    assert!((radius - 2.0).abs() < 1e-9);
    assert!(
        (start + std::f64::consts::FRAC_PI_2).abs() < 1e-9,
        "{start}"
    );
    assert!(
        (sweep + std::f64::consts::PI / 3.0).abs() < 1e-9,
        "{sweep}"
    );
}

#[test]
fn fillet_refuses_crossing_lines_and_t_junctions() {
    let cases = [
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(5.0, -5.0, 0.0), p3(5.0, 5.0, 0.0)),
        ),
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(5.0, 0.0, 0.0), p3(5.0, 5.0, 0.0)),
        ),
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(5.0, 5.0, 0.0), p3(5.0, 9.0, 0.0)),
        ),
    ];
    for (first, second) in cases {
        let (mut app, mut session) = two_line_app(first, second, (0, 1));
        assert_refused(&mut app, &mut session, 2.0, "sketchfillet.crossing");
    }
}

#[test]
fn fillet_refuses_parallel_and_collinear_lines_without_a_shared_endpoint() {
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 5.0, 0.0), p3(10.0, 5.0, 0.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.parallel");

    let collinear = [
        (
            (p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
            (p3(8.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        ),
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(2.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
        ),
    ];
    for (first, second) in collinear {
        let (mut app, mut session) = two_line_app(first, second, (0, 1));
        assert_refused(&mut app, &mut session, 2.0, "sketchfillet.collinear");
    }
}

#[test]
fn chamfer_extends_lines_with_the_two_distances() {
    let (mut app, mut session) = two_line_app(
        (p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), p3(0.0, 5.0, 0.0)),
        (5, 7),
    );
    let outcome = exec_sketch_chamfer(&mut app, &mut session, 1.0, 2.0).unwrap();
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(outcome.objects[0].0, 1);
    assert_eq!(outcome.objects[1].0, 2);
    assert_eq!(outcome.objects[2].0, 3);
    assert_eq!(outcome.diagnostics[0].code, "sketchchamfer.applied");
    assert_eq!(undo_depth(&app), 1);

    assert_line(&app, 1, p3(1.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 2.0, 0.0), p3(0.0, 5.0, 0.0));
    let chamfer = entity(&app, 3);
    assert_eq!(chamfer.layer, LayerId(0));
    assert_eq!(chamfer.space, SpaceId::Model);
    assert_eq!(chamfer.draw_order, 8, "new max draw order + 1");
    assert_eq!(chamfer.object.type_key, "AcDbLine");
    assert_line(&app, 3, p3(1.0, 0.0, 0.0), p3(0.0, 2.0, 0.0));

    undo(&mut app, &mut session);
    assert_eq!(undo_depth(&app), 0);
    assert_line(&app, 1, p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 0.0, 0.0), p3(0.0, 5.0, 0.0));
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(3))
            .is_none(),
        "one undo removes the chamfer line"
    );
}

#[test]
fn chamfer_handles_a_thirty_degree_extension_corner() {
    let theta = std::f64::consts::FRAC_PI_6;
    let b = p3(10.0 * theta.cos(), 10.0 * theta.sin(), 0.0);
    let (mut app, mut session) = two_line_app(
        (p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 0.0), b),
        (0, 1),
    );
    exec_sketch_chamfer(&mut app, &mut session, 1.0, 2.0).unwrap();
    assert_line(&app, 1, p3(1.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    let c2 = p3(2.0 * theta.cos(), 2.0 * theta.sin(), 0.0);
    assert_line(&app, 2, c2, b);
    assert_line(&app, 3, p3(1.0, 0.0, 0.0), c2);
}

#[test]
fn chamfer_refuses_crossing_lines_and_t_junctions() {
    let cases = [
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(5.0, -5.0, 0.0), p3(5.0, 5.0, 0.0)),
        ),
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(5.0, 0.0, 0.0), p3(5.0, 5.0, 0.0)),
        ),
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(5.0, 5.0, 0.0), p3(5.0, 9.0, 0.0)),
        ),
    ];
    for (first, second) in cases {
        let (mut app, mut session) = two_line_app(first, second, (0, 1));
        assert_chamfer_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.crossing");
    }
}

#[test]
fn chamfer_refuses_parallel_and_collinear_lines_without_a_shared_endpoint() {
    let (mut app, mut session) = two_line_app(
        (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 5.0, 0.0), p3(10.0, 5.0, 0.0)),
        (0, 1),
    );
    assert_chamfer_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.parallel");

    let collinear = [
        (
            (p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
            (p3(8.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        ),
        (
            (p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
            (p3(2.0, 0.0, 0.0), p3(5.0, 0.0, 0.0)),
        ),
    ];
    for (first, second) in collinear {
        let (mut app, mut session) = two_line_app(first, second, (0, 1));
        assert_chamfer_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.collinear");
    }
}

#[test]
fn chamfer_checks_too_large_against_the_far_endpoint() {
    let first = (p3(1.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    let second = (p3(0.0, 0.0, 0.0), p3(0.0, 5.0, 0.0));
    let (mut app, mut session) = two_line_app(first, second, (0, 1));
    exec_sketch_chamfer(&mut app, &mut session, 2.0, 2.0).unwrap();
    assert_line(&app, 1, p3(2.0, 0.0, 0.0), p3(10.0, 0.0, 0.0));
    assert_line(&app, 2, p3(0.0, 2.0, 0.0), p3(0.0, 5.0, 0.0));
    assert_line(&app, 3, p3(2.0, 0.0, 0.0), p3(0.0, 2.0, 0.0));

    // d1 = 2 passes the near endpoint (distance 1) but stays before the far
    // endpoint (distance 10). The far endpoints bound both lines.
    for (d1, d2) in [(10.0, 2.0), (2.0, 5.0), (11.0, 2.0), (2.0, 6.0)] {
        let (mut app, mut session) = two_line_app(first, second, (0, 1));
        assert_chamfer_refused(&mut app, &mut session, d1, d2, "sketchchamfer.too_large");
    }
}

#[test]
fn extension_pairs_keep_the_plane_and_layer_refusals() {
    let (mut app, mut session) = two_line_app(
        (p3(5.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)),
        (p3(0.0, 0.0, 1.0), p3(0.0, 5.0, 1.0)),
        (0, 1),
    );
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.plane");
    assert_chamfer_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.plane");

    let mut second = ent(
        2,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(0.0, 5.0, 0.0),
        },
        1,
    );
    second.layer = LayerId(1);
    let (mut app, mut session) = build_with_layers(vec![
        ent(
            1,
            SemanticGeometry::Line {
                start: p3(5.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
            },
            0,
        ),
        second,
    ]);
    select(&mut session, &[1, 2]);
    assert_refused(&mut app, &mut session, 2.0, "sketchfillet.layer");
    assert_chamfer_refused(&mut app, &mut session, 2.0, 2.0, "sketchchamfer.layer");
}
