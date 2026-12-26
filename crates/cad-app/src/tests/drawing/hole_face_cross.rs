//! `HOLE FACE` exact cross-ring intersection contracts (`face_intersect`).
//!
//! `an inner loop crosses the outer loop` and `inner loops overlap` now test
//! every pair of `Line`/`Circle`/`Arc` edges analytically on the true curves,
//! with a fallback to the sampled polygon `rings_intersect` only when a loop
//! has an edge without an exact 2D line/circle/arc description. The outer/inner
//! classification's "strictly contains the other ring's vertices" test also
//! uses the exact point-in-loop membership of the candidate ring (per sampled
//! vertex, sampled fallback).
//!
//! The leaked r127 defect: an inner circle of radius 4.995 at centre distance 5
//! from a radius-10 outer circle is 0.005 inside the true outer circle, while
//! the inner circle's sampled 64-gon vertices near the offset direction fall
//! outside the outer circle's 64-chord polygon. The sampled classification and
//! the sampled cross-ring intersection both refused the face; the exact tests
//! accept it and still refuse true tangency, crossing and overlapping inner
//! loops.
//!
//! The planar-face fixtures replace the unit box's top face loops and use the
//! shared fake modeler from `hole_face.rs`, so every refusal is pinned before
//! any kernel call or transaction.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::p;

use crate::app_hole::face_region::face_distance::FaceFrame;
use crate::app_hole::face_region::face_intersect::exact_rings_intersect;

const PI: f64 = std::f64::consts::PI;
const TAU: f64 = std::f64::consts::TAU;

/// The unit top-face frame (`z = 1`, identity placement, `u = +X`, `v = +Y`,
/// outward normal `+Z`) used by the helper contracts.
fn unit_frame() -> FaceFrame {
    FaceFrame {
        placement: BrepPlacement::identity(),
        origin: p(0.0, 0.0, 1.0),
        u: p(1.0, 0.0, 0.0),
        v: p(0.0, 1.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
    }
}

fn single_edge_loop(curve: BrepCurve) -> BrepLoop {
    BrepLoop { edges: vec![curve] }
}

fn line_edge(start: (f64, f64), end: (f64, f64)) -> BrepCurve {
    BrepCurve::Line {
        start: p(start.0, start.1, 1.0),
        end: p(end.0, end.1, 1.0),
    }
}

fn circle_edge(center: (f64, f64), radius: f64) -> BrepCurve {
    BrepCurve::Circle {
        center: p(center.0, center.1, 1.0),
        normal: p(0.0, 0.0, 1.0),
        u_dir: p(1.0, 0.0, 0.0),
        radius,
    }
}

/// A counter-clockwise arc about +Z from `start` to `end` radians.
fn arc_edge(center: (f64, f64), radius: f64, start: f64, end: f64) -> BrepCurve {
    BrepCurve::Arc {
        center: p(center.0, center.1, 1.0),
        normal: p(0.0, 0.0, 1.0),
        u_dir: p(1.0, 0.0, 0.0),
        radius,
        start: p(
            center.0 + radius * start.cos(),
            center.1 + radius * start.sin(),
            1.0,
        ),
        end: p(
            center.0 + radius * end.cos(),
            center.1 + radius * end.sin(),
            1.0,
        ),
    }
}

/// A clockwise arc about -Z from `start` to `end` radians (the same point set
/// as the counter-clockwise arc traversed the other way).
fn reversed_arc_edge(center: (f64, f64), radius: f64, start: f64, end: f64) -> BrepCurve {
    BrepCurve::Arc {
        center: p(center.0, center.1, 1.0),
        normal: p(0.0, 0.0, -1.0),
        u_dir: p(1.0, 0.0, 0.0),
        radius,
        start: p(
            center.0 + radius * start.cos(),
            center.1 + radius * start.sin(),
            1.0,
        ),
        end: p(
            center.0 + radius * end.cos(),
            center.1 + radius * end.sin(),
            1.0,
        ),
    }
}

/// A full-circle boundary loop at `center` in the top-face plane.
fn circle_loop(center: Point3, radius: f64) -> BrepLoop {
    BrepLoop {
        edges: vec![BrepCurve::Circle {
            center,
            normal: p(0.0, 0.0, 1.0),
            u_dir: p(1.0, 0.0, 0.0),
            radius,
        }],
    }
}

/// Replace the unit box's top face loops while keeping its plane surface.
fn face_with_loops(loops: Vec<BrepLoop>) -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.reversed = false;
        face.loops = loops;
    });
    entity
}

/// Run one single-edge-pair intersection contract.
fn crossed(first: BrepCurve, second: BrepCurve) -> Option<bool> {
    exact_rings_intersect(
        &single_edge_loop(first),
        &single_edge_loop(second),
        unit_frame(),
    )
}

/// The 64-chord sampled ring the `HOLE FACE` sampler produces for `circle`.
fn sampled_ring(center: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    (0..64)
        .map(|index| {
            let angle = TAU * index as f64 / 64.0;
            [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ]
        })
        .collect()
}

fn point_to_segment(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length_squared = dx * dx + dy * dy;
    let parameter = if length_squared > 0.0 {
        (((point[0] - start[0]) * dx + (point[1] - start[1]) * dy) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = start[0] + parameter * dx;
    let y = start[1] + parameter * dy;
    ((point[0] - x).powi(2) + (point[1] - y).powi(2)).sqrt()
}

fn sampled_polygon_contains(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut previous = ring.len() - 1;
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[previous];
        let crosses = (a[1] > point[1]) != (b[1] > point[1])
            && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0];
        if crosses {
            inside = !inside;
        }
        previous = index;
    }
    inside
}

fn sampled_strictly_inside(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    for index in 0..ring.len() {
        if point_to_segment(point, ring[index], ring[(index + 1) % ring.len()]) <= 1e-9 {
            return false;
        }
    }
    sampled_polygon_contains(point, ring)
}

fn orient(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The pre-fix sampled segment intersection (copied from `face_region`'s
/// `segments_intersect` so the test can show which polygons the old topology
/// test saw as intersecting).
fn sampled_segments_intersect(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    if a[0].max(b[0]) + 1e-9 < c[0].min(d[0])
        || c[0].max(d[0]) + 1e-9 < a[0].min(b[0])
        || a[1].max(b[1]) + 1e-9 < c[1].min(d[1])
        || c[1].max(d[1]) + 1e-9 < a[1].min(b[1])
    {
        return false;
    }
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    let straddles = |p: f64, q: f64| (p > 0.0 && q < 0.0) || (p < 0.0 && q > 0.0);
    if straddles(o1, o2) && straddles(o3, o4) {
        return true;
    }
    point_to_segment(c, a, b) <= 1e-9
        || point_to_segment(d, a, b) <= 1e-9
        || point_to_segment(a, c, d) <= 1e-9
        || point_to_segment(b, c, d) <= 1e-9
}

/// The pre-fix sampled ring intersection (`face_region::rings_intersect`).
fn sampled_rings_intersect(first: &[[f64; 2]], second: &[[f64; 2]]) -> bool {
    for index in 0..first.len() {
        let a = first[index];
        let b = first[(index + 1) % first.len()];
        for other in 0..second.len() {
            if sampled_segments_intersect(a, b, second[other], second[(other + 1) % second.len()]) {
                return true;
            }
        }
    }
    false
}

fn assert_point_close(actual: Point3, expected: [f64; 3], label: &str) {
    let got = [actual.x, actual.y, actual.z];
    for (index, axis) in ["x", "y", "z"].iter().enumerate() {
        assert!(
            (got[index] - expected[index]).abs() < 1e-6,
            "{label}: {axis} expected {}, got {} (point {actual:?})",
            expected[index],
            got[index]
        );
    }
}

/// Run one successful `HOLE FACE` blind hole on face 0/1, verify one revision,
/// the three kernel calls and the undo, and return the cutter origin (the hole
/// centre on the top face).
fn applied_face_hole_center(entity: DbEntity, diameter: f64, label: &str) -> Point3 {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(diameter, Some(0.5)))
        .unwrap_or_else(|error| panic!("{label}: {error:?}"));
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "{label}: the hole is applied"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "{label}: one revision");
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "{label}: the subtract result was stored"
    );
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "{label}: extrude, transform, subtract");
    let transform = transform_of(&recorded[1]);
    let center = transform.apply_point(p(0.0, 0.0, 0.0));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap_or_else(|error| panic!("{label}: UNDO {error:?}"));
    assert_eq!(
        stored_shell_id(&app),
        0,
        "{label}: one undo restores the exact pre-hole body"
    );
    center
}

fn expect_face_loops_refusal(label: &str, entity: DbEntity, input: HoleInput, detail: &str) {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = run_hole(&mut app, &mut session, input).expect_err(label);
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_loops"), "{label}: {text}");
    assert!(
        text.contains("the face rings are not one outer loop with holes"),
        "{label}: {text}"
    );
    assert!(
        text.contains(detail),
        "{label}: expected {detail:?} in {text:?}"
    );
    assert_eq!(revision(&app), before, "{label}: no revision");
    assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "{label}: the stored body is unchanged"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "{label}: no entity added"
    );
    assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
}

#[test]
fn exact_rings_intersect_separates_the_circle_sliver_from_the_sampled_polygon() {
    let angle = PI / 64.0;
    let inner_center = [20.0 + 5.0 * angle.cos(), 20.0 + 5.0 * angle.sin()];
    let outer = circle_loop(p(20.0, 20.0, 1.0), 10.0);
    let inner = circle_loop(p(inner_center[0], inner_center[1], 1.0), 4.995);
    let frame = unit_frame();

    // True curves: 5 + 4.995 = 9.995 < 10, so the circles are 0.005 apart.
    assert_eq!(
        exact_rings_intersect(&outer, &inner, frame),
        Some(false),
        "the true circles are 0.005 apart"
    );
    assert_eq!(
        exact_rings_intersect(&inner, &outer, frame),
        Some(false),
        "the exact predicate is symmetric"
    );

    // Sampled 64-chord rings: the inner circle's sampled vertices near the
    // offset direction (π/64, the outer apothem direction) fall outside the
    // outer chord polygon, so the sampled containment and the sampled segment
    // intersection both fail.
    let outer_sampled = sampled_ring([20.0, 20.0], 10.0);
    let inner_sampled = sampled_ring(inner_center, 4.995);
    assert!(
        inner_sampled
            .iter()
            .any(|vertex| !sampled_strictly_inside(*vertex, &outer_sampled)),
        "at least one sampled inner vertex must lie outside the sampled outer ring"
    );
    assert!(
        sampled_rings_intersect(&outer_sampled, &inner_sampled),
        "the sampled rings must intersect: this is exactly what r127 refused"
    );
}

#[test]
fn hole_face_accepts_an_inner_circle_in_the_sampled_circle_sliver() {
    let angle = PI / 64.0;
    let inner_center = [20.0 + 5.0 * angle.cos(), 20.0 + 5.0 * angle.sin()];
    let outer = circle_loop(p(20.0, 20.0, 1.0), 10.0);
    let inner = circle_loop(p(inner_center[0], inner_center[1], 1.0), 4.995);

    // Exact cross-ring intersection accepts the 0.005 sliver; the exact
    // classification (inner sampled vertices against the true outer circle)
    // is required too, so both changes are exercised by this fixture.
    assert_eq!(
        exact_rings_intersect(&inner, &outer, unit_frame()),
        Some(false),
        "the true circles are 0.005 apart"
    );
    let entity = face_with_loops(vec![outer, inner]);
    let center = applied_face_hole_center(entity, 2.0, "the circle sliver");

    // Exact ring-band centroid: (A_out·C_out − A_in·C_in) / (A_out − A_in).
    let outer_area = 100.0 * PI;
    let inner_area = 4.995 * 4.995 * PI;
    let total = outer_area - inner_area;
    let expected = [
        (outer_area * 20.0 - inner_area * inner_center[0]) / total,
        (outer_area * 20.0 - inner_area * inner_center[1]) / total,
    ];
    assert_point_close(
        center,
        [expected[0], expected[1], 1.0],
        "the circle sliver centroid",
    );

    // The radius-1 hole clears the inner circle boundary by ~1.667.
    let centroid_distance =
        ((expected[0] - inner_center[0]).powi(2) + (expected[1] - inner_center[1]).powi(2)).sqrt();
    let inner_clearance = centroid_distance - 4.995;
    assert!(
        (inner_clearance - 1.667_23).abs() < 1e-3,
        "the centroid must be ~1.667 from the inner boundary, got {inner_clearance}"
    );
    assert!(
        inner_clearance >= 1.0,
        "the hole radius 1 must fit, clearance {inner_clearance}"
    );
}

#[test]
fn hole_face_still_refuses_a_true_internal_tangency() {
    let angle = PI / 64.0;
    // The tangency point is at the offset direction π/64, which is not a
    // sampled-vertex angle (sampled vertices are multiples of π/32), so the
    // exact classification passes and the exact cross-ring intersection sees
    // the tangency: 5.005 + 4.995 = 10.
    let inner_center = [20.0 + 5.005 * angle.cos(), 20.0 + 5.005 * angle.sin()];
    let outer = circle_loop(p(20.0, 20.0, 1.0), 10.0);
    let inner = circle_loop(p(inner_center[0], inner_center[1], 1.0), 4.995);
    assert_eq!(
        exact_rings_intersect(&inner, &outer, unit_frame()),
        Some(true),
        "internally tangent circles intersect at the tangency point"
    );
    let entity = face_with_loops(vec![outer, inner]);
    expect_face_loops_refusal(
        "a true internal tangency",
        entity,
        face_hole(2.0, Some(0.5)),
        "an inner loop crosses the outer loop",
    );
}

#[test]
fn hole_face_still_refuses_an_inner_circle_that_crosses_the_outer_circle() {
    let outer = circle_loop(p(20.0, 20.0, 1.0), 10.0);
    let inner = circle_loop(p(28.0, 20.0, 1.0), 5.0);
    assert_eq!(
        exact_rings_intersect(&inner, &outer, unit_frame()),
        Some(true),
        "centre distance 8 with radii 5 and 10 intersects"
    );
    // The inner circle reaches x = 33 while the radius-10 outer circle ends at
    // x = 30, so the exact classification has no candidate outer ring.
    let entity = face_with_loops(vec![outer, inner]);
    expect_face_loops_refusal(
        "an inner circle protruding past the outer circle",
        entity,
        face_hole(2.0, Some(0.5)),
        "no ring contains the others",
    );
}

#[test]
fn hole_face_refuses_overlapping_circle_inner_loops_and_accepts_disjoint_ones() {
    let outer = circle_loop(p(20.0, 20.0, 1.0), 10.0);
    let first = circle_loop(p(20.0, 21.0, 1.0), 2.0);
    let second = circle_loop(p(20.0, 22.5, 1.0), 2.0);
    assert_eq!(
        exact_rings_intersect(&first, &second, unit_frame()),
        Some(true),
        "centre distance 1.5 < 2 + 2 intersects"
    );
    let entity = face_with_loops(vec![outer.clone(), first, second]);
    expect_face_loops_refusal(
        "two overlapping circular inner loops",
        entity,
        face_hole(2.0, Some(0.5)),
        "inner loops overlap",
    );

    // Disjoint inner circles (distance 6 > 1.5 + 1.5), both strictly inside the
    // radius-10 outer circle. The material centroid is (20, 20); the radius-1
    // hole is 1.5 from each inner circle and 10 from the outer circle.
    let upper = circle_loop(p(20.0, 23.0, 1.0), 1.5);
    let lower = circle_loop(p(20.0, 17.0, 1.0), 1.5);
    assert_eq!(
        exact_rings_intersect(&upper, &lower, unit_frame()),
        Some(false),
        "centre distance 6 > 1.5 + 1.5 does not intersect"
    );
    let entity = face_with_loops(vec![outer, upper, lower]);
    let center = applied_face_hole_center(entity, 2.0, "two disjoint circular inner loops");
    assert_point_close(center, [20.0, 20.0, 1.0], "two disjoint inner circles");
}

#[test]
fn exact_rings_intersect_classifies_line_pairs() {
    // Proper crossing.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 10.0)),
            line_edge((0.0, 10.0), (10.0, 0.0))
        ),
        Some(true),
        "two crossing diagonals"
    );
    // Endpoint touch.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((10.0, 0.0), (10.0, 10.0))
        ),
        Some(true),
        "shared endpoint"
    );
    // T-junction: an endpoint of the second segment on the first.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((5.0, 0.0), (5.0, 5.0))
        ),
        Some(true),
        "T-junction"
    );
    // Parallel and separated.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((0.0, 1.0), (10.0, 1.0))
        ),
        Some(false),
        "parallel lines 1 apart"
    );
    // Collinear overlap.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((5.0, 0.0), (15.0, 0.0))
        ),
        Some(true),
        "collinear overlapping segments"
    );
    // Collinear but disjoint.
    assert_eq!(
        crossed(
            line_edge((0.0, 0.0), (10.0, 0.0)),
            line_edge((11.0, 0.0), (15.0, 0.0))
        ),
        Some(false),
        "collinear disjoint segments"
    );
    // Reversed orientation does not change the answer.
    assert_eq!(
        crossed(
            line_edge((10.0, 0.0), (0.0, 0.0)),
            line_edge((5.0, 0.0), (5.0, 5.0))
        ),
        Some(true),
        "reversed first segment at the T-junction"
    );
}

#[test]
fn exact_rings_intersect_classifies_line_circle_and_arc_pairs() {
    // Line–circle: secant, tangent, disjoint, crossing outside the segment.
    assert_eq!(
        crossed(
            line_edge((0.0, -5.0), (0.0, 5.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(true),
        "secant line"
    );
    assert_eq!(
        crossed(
            line_edge((-5.0, 3.0), (5.0, 3.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(true),
        "tangent line y = 3"
    );
    assert_eq!(
        crossed(
            line_edge((-5.0, 4.0), (5.0, 4.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(false),
        "line 4 units from the centre"
    );
    assert_eq!(
        crossed(
            line_edge((10.0, -5.0), (10.0, 5.0)),
            circle_edge((0.0, 0.0), 3.0)
        ),
        Some(false),
        "the crossing lies outside the segment"
    );

    // Line–arc: the upper semicircle of radius 3 about the origin.
    let upper = || arc_edge((0.0, 0.0), 3.0, 0.0, PI);
    assert_eq!(
        crossed(line_edge((0.0, -5.0), (0.0, 5.0)), upper()),
        Some(true),
        "crossing at the top of the upper semicircle"
    );
    assert_eq!(
        crossed(line_edge((0.0, -5.0), (0.0, -1.0)), upper()),
        Some(false),
        "crossing only the lower (missing) semicircle"
    );
    assert_eq!(
        crossed(line_edge((-5.0, 3.0), (5.0, 3.0)), upper()),
        Some(true),
        "tangent at the top of the arc"
    );
    assert_eq!(
        crossed(line_edge((-5.0, -3.0), (5.0, -3.0)), upper()),
        Some(false),
        "tangent at the bottom, outside the arc"
    );
    assert_eq!(
        crossed(line_edge((-3.0, 0.0), (-5.0, 0.0)), upper()),
        Some(true),
        "endpoint of the line touches the arc endpoint"
    );

    // Clockwise arc (normal -Z) in the first quadrant: the same point set as
    // the counter-clockwise quarter arc, but with the opposite traversal sign.
    let quarter = || reversed_arc_edge((0.0, 0.0), 3.0, PI / 2.0, 0.0);
    assert_eq!(
        crossed(line_edge((0.0, 0.0), (10.0, 10.0)), quarter()),
        Some(true),
        "line through the quadrant-1 arc"
    );
    assert_eq!(
        crossed(line_edge((0.0, 0.0), (-10.0, -10.0)), quarter()),
        Some(false),
        "line through the missing quadrant-3 arc"
    );
}

#[test]
fn exact_rings_intersect_classifies_circle_and_arc_pairs() {
    // Full circles: separated, nested, internal tangent, external tangent, two
    // intersections, coincident and concentric-different-radius.
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 1.0), circle_edge((5.0, 0.0), 1.0)),
        Some(false),
        "separated circles"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 5.0), circle_edge((1.0, 0.0), 1.0)),
        Some(false),
        "one circle inside the other"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 5.0), circle_edge((3.0, 0.0), 2.0)),
        Some(true),
        "internal tangency 5 = 3 + 2"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 1.0), circle_edge((2.0, 0.0), 1.0)),
        Some(true),
        "external tangency 2 = 1 + 1"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 1.0), circle_edge((1.0, 0.0), 1.0)),
        Some(true),
        "two intersections"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 2.0), circle_edge((0.0, 0.0), 2.0)),
        Some(true),
        "coincident equal circles"
    );
    assert_eq!(
        crossed(circle_edge((0.0, 0.0), 2.0), circle_edge((0.0, 0.0), 3.0)),
        Some(false),
        "concentric circles of different radii"
    );

    // Arcs on the same circle: disjoint spans, shared endpoint, overlapping
    // spans, and an arc against the coincident full circle.
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 1.0, 0.0, PI / 2.0),
            arc_edge((0.0, 0.0), 1.0, PI, 3.0 * PI / 2.0)
        ),
        Some(false),
        "disjoint arcs: quadrants 1 and 3"
    );
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 1.0, 0.0, PI / 2.0),
            arc_edge((0.0, 0.0), 1.0, PI / 2.0, PI)
        ),
        Some(true),
        "arcs sharing the endpoint (0, 1)"
    );
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 3.0, 0.0, PI / 2.0),
            arc_edge((0.0, 0.0), 3.0, PI / 4.0, 3.0 * PI / 4.0)
        ),
        Some(true),
        "overlapping arc spans"
    );
    assert_eq!(
        crossed(
            arc_edge((0.0, 0.0), 1.0, 0.0, PI / 2.0),
            circle_edge((0.0, 0.0), 1.0)
        ),
        Some(true),
        "arc against its own full circle"
    );

    // Circle–arc tangency at an arc endpoint (inside the span) vs outside it.
    let upper = || arc_edge((0.0, 0.0), 3.0, 0.0, PI);
    assert_eq!(
        crossed(circle_edge((5.0, 0.0), 2.0), upper()),
        Some(true),
        "circle externally tangent at the arc start (3, 0)"
    );
    assert_eq!(
        crossed(circle_edge((0.0, -6.0), 3.0), upper()),
        Some(false),
        "circle tangent at (0, -3), outside the upper semicircle"
    );

    // Two semicircular arcs close exactly one full circle: the same tangency
    // and separation results as the full circle.
    let two_arcs = || BrepLoop {
        edges: vec![
            arc_edge((20.0, 20.0), 10.0, 0.0, PI),
            arc_edge((20.0, 20.0), 10.0, PI, TAU),
        ],
    };
    let angle = PI / 64.0;
    let sliver_inner = BrepLoop {
        edges: vec![BrepCurve::Circle {
            center: p(20.0 + 5.0 * angle.cos(), 20.0 + 5.0 * angle.sin(), 1.0),
            normal: p(0.0, 0.0, 1.0),
            u_dir: p(1.0, 0.0, 0.0),
            radius: 4.995,
        }],
    };
    let tangent_inner = BrepLoop {
        edges: vec![BrepCurve::Circle {
            center: p(20.0 + 5.005 * angle.cos(), 20.0 + 5.005 * angle.sin(), 1.0),
            normal: p(0.0, 0.0, 1.0),
            u_dir: p(1.0, 0.0, 0.0),
            radius: 4.995,
        }],
    };
    assert_eq!(
        exact_rings_intersect(&sliver_inner, &two_arcs(), unit_frame()),
        Some(false),
        "sliver inner circle against the two-arc outer loop"
    );
    assert_eq!(
        exact_rings_intersect(&tangent_inner, &two_arcs(), unit_frame()),
        Some(true),
        "tangent inner circle against the two-arc outer loop"
    );
}

#[test]
fn exact_rings_intersect_returns_none_without_an_exact_description() {
    let frame = unit_frame();
    let line = single_edge_loop(line_edge((0.0, -5.0), (0.0, 5.0)));
    let unsupported = single_edge_loop(BrepCurve::Unsupported {
        type_key: "test.unsupported".into(),
    });
    let tilted = single_edge_loop(BrepCurve::Circle {
        center: p(0.0, 0.0, 1.0),
        normal: p(1.0, 0.0, 0.0),
        u_dir: p(0.0, 1.0, 0.0),
        radius: 2.0,
    });
    let zero_radius = single_edge_loop(BrepCurve::Circle {
        center: p(0.0, 0.0, 1.0),
        normal: p(0.0, 0.0, 1.0),
        u_dir: p(1.0, 0.0, 0.0),
        radius: 0.0,
    });
    let empty = BrepLoop { edges: Vec::new() };

    for (label, other) in [
        ("unsupported edge", &unsupported),
        ("tilted circle", &tilted),
        ("zero-radius circle", &zero_radius),
        ("empty loop", &empty),
    ] {
        assert_eq!(
            exact_rings_intersect(&line, other, frame),
            None,
            "{label} in the second loop must fall back to the sampled polygon"
        );
        assert_eq!(
            exact_rings_intersect(other, &line, frame),
            None,
            "{label} in the first loop must fall back to the sampled polygon"
        );
    }
}
