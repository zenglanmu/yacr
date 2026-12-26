//! `HOLE FACE` ring-topology contracts (`hole.face_loops`).
//!
//! A face is exactly one outer loop that strictly contains every vertex of
//! every other loop, plus inner loops that are strictly inside the outer loop,
//! edge-disjoint from the outer loop and pairwise edge-disjoint and non-nested.
//! Illegal topology is `hole.face_loops` with zero writes; a valid topology
//! whose area arithmetic or hole circle fit fails stays `hole.face_bounds`.
//!
//! The planar-face fixtures replace the unit box's top face loops and use the
//! shared fake modeler from `hole_face.rs`, so every refusal is pinned before
//! any kernel call or transaction.

use super::*;
use cad_domain::Point3;

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    approx, expect_point, face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact,
    SHIFTED_SHELL,
};
use super::solids::{p, plane_face};

/// A CCW square cycle in the plane `z` (the outward top normal is +Z).
fn square(x: f64, y: f64, size: f64, z: f64) -> Vec<Point3> {
    vec![
        p(x, y, z),
        p(x + size, y, z),
        p(x + size, y + size, z),
        p(x, y + size, z),
    ]
}

/// Replace the unit box's top face with `outer` first, then `holes`.
fn face_from_cycles(outer: &[Point3], holes: &[&[Point3]]) -> DbEntity {
    let outer_face = plane_face(1, outer);
    let hole_faces: Vec<_> = holes.iter().map(|cycle| plane_face(0, cycle)).collect();
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.surface = outer_face.surface.clone();
        face.reversed = false;
        face.loops = Vec::new();
        face.loops.push(outer_face.loops[0].clone());
        for hole in hole_faces {
            face.loops.push(hole.loops[0].clone());
        }
    });
    entity
}

/// Replace the top face loops in an explicit order (`outer` only provides the
/// plane surface and normal, so the outer loop may appear anywhere or last).
fn face_with_loop_order(outer: &[Point3], loops_in_order: &[&[Point3]]) -> DbEntity {
    let outer_face = plane_face(1, outer);
    let ring_faces: Vec<_> = loops_in_order
        .iter()
        .map(|cycle| plane_face(0, cycle))
        .collect();
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.surface = outer_face.surface.clone();
        face.reversed = false;
        face.loops = ring_faces
            .into_iter()
            .map(|ring| ring.loops[0].clone())
            .collect();
    });
    entity
}

/// Independent signed polygon area from the shoelace sum (projected XY).
fn polygon_area_2d(points: &[Point3]) -> f64 {
    let count = points.len();
    let mut twice_area = 0.0;
    for index in 0..count {
        let a = points[index];
        let b = points[(index + 1) % count];
        twice_area += a.x * b.y - b.x * a.y;
    }
    0.5 * twice_area
}

/// Independent polygon centroid from the shoelace sums (projected XY).
fn polygon_centroid_2d(points: &[Point3]) -> [f64; 2] {
    let count = points.len();
    let mut twice_area = 0.0;
    let mut weighted_x = 0.0;
    let mut weighted_y = 0.0;
    for index in 0..count {
        let a = points[index];
        let b = points[(index + 1) % count];
        let cross = a.x * b.y - b.x * a.y;
        twice_area += cross;
        weighted_x += (a.x + b.x) * cross;
        weighted_y += (a.y + b.y) * cross;
    }
    let factor = 1.0 / (3.0 * twice_area);
    [weighted_x * factor, weighted_y * factor]
}

/// Independent area-weighted material centroid of outer minus holes.
fn region_centroid(outer: &[Point3], holes: &[&[Point3]]) -> [f64; 2] {
    let outer_area = polygon_area_2d(outer).abs();
    let outer_center = polygon_centroid_2d(outer);
    let mut total = outer_area;
    let mut weighted_x = outer_area * outer_center[0];
    let mut weighted_y = outer_area * outer_center[1];
    for hole in holes {
        let area = polygon_area_2d(hole).abs();
        let center = polygon_centroid_2d(hole);
        total -= area;
        weighted_x -= area * center[0];
        weighted_y -= area * center[1];
    }
    [weighted_x / total, weighted_y / total]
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

fn expect_face_bounds_refusal(label: &str, entity: DbEntity, input: HoleInput, radius_text: &str) {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, input).expect_err(label);
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{label}: {text}");
    let expected = format!("the hole (radius {radius_text}) does not fit inside the face boundary");
    assert!(
        text.contains(&expected),
        "{label}: expected {expected:?} in {text:?}"
    );
    assert_eq!(revision(&app), before, "{label}: no revision");
    assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "{label}: the stored body is unchanged"
    );
    assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
}

#[test]
fn hole_face_refuses_two_disjoint_rings_with_face_loops() {
    // Two 10x10 squares that do not contain one another: no outer candidate.
    let first = square(0.0, 0.0, 10.0, 1.0);
    let second = square(20.0, 0.0, 10.0, 1.0);
    let entity = face_with_loop_order(&first, &[first.as_slice(), second.as_slice()]);
    expect_face_loops_refusal(
        "two disjoint rings",
        entity,
        face_hole(1.0, Some(0.5)),
        "no ring contains the others",
    );
}

#[test]
fn hole_face_refuses_an_inner_loop_that_protrudes_outside_the_outer_loop() {
    // Inner [30,45]^2 has corners outside the 40x40 outer square.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let inner = square(30.0, 30.0, 15.0, 1.0);
    let entity = face_from_cycles(&outer, &[inner.as_slice()]);
    expect_face_loops_refusal(
        "an inner loop protruding outside the outer loop",
        entity,
        face_hole(1.0, Some(0.5)),
        "no ring contains the others",
    );
}

#[test]
fn hole_face_refuses_an_inner_loop_edge_that_crosses_the_outer_loop() {
    // U-shaped outer loop; the bridging inner rectangle has all four vertices
    // strictly inside the U but its horizontal edges cross the notch walls.
    let outer = [
        p(0.0, 0.0, 1.0),
        p(10.0, 0.0, 1.0),
        p(10.0, 10.0, 1.0),
        p(7.0, 10.0, 1.0),
        p(7.0, 3.0, 1.0),
        p(3.0, 3.0, 1.0),
        p(3.0, 10.0, 1.0),
        p(0.0, 10.0, 1.0),
    ];
    let bridge = [
        p(1.0, 5.0, 1.0),
        p(9.0, 5.0, 1.0),
        p(9.0, 6.0, 1.0),
        p(1.0, 6.0, 1.0),
    ];
    let entity = face_from_cycles(&outer, &[bridge.as_slice()]);
    expect_face_loops_refusal(
        "an inner edge crossing the outer loop",
        entity,
        face_hole(0.4, Some(0.5)),
        "an inner loop crosses the outer loop",
    );
}

#[test]
fn hole_face_refuses_two_overlapping_inner_loops() {
    // [5,15]^2 and [10,20]^2 overlap; both lie strictly inside the outer loop.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let first = square(5.0, 5.0, 10.0, 1.0);
    let second = square(10.0, 10.0, 10.0, 1.0);
    let entity = face_from_cycles(&outer, &[first.as_slice(), second.as_slice()]);
    expect_face_loops_refusal(
        "two overlapping inner loops",
        entity,
        face_hole(1.0, Some(0.5)),
        "inner loops overlap",
    );
}

#[test]
fn hole_face_refuses_a_nested_inner_loop() {
    // [10,15]^2 sits entirely inside [5,25]^2: an island inside a hole.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let enclosing = square(5.0, 5.0, 20.0, 1.0);
    let island = square(10.0, 10.0, 5.0, 1.0);
    let entity = face_from_cycles(&outer, &[enclosing.as_slice(), island.as_slice()]);
    expect_face_loops_refusal(
        "a nested inner loop",
        entity,
        face_hole(1.0, Some(0.5)),
        "an inner loop is nested inside another inner loop",
    );
}

#[test]
fn hole_face_refuses_an_inner_loop_vertex_on_the_outer_edge() {
    // [30,40]^2 touches the outer edge x = 40 and the outer corner (40, 40).
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let touching = square(30.0, 30.0, 10.0, 1.0);
    let entity = face_from_cycles(&outer, &[touching.as_slice()]);
    expect_face_loops_refusal(
        "an inner vertex on the outer edge",
        entity,
        face_hole(1.0, Some(0.5)),
        "no ring contains the others",
    );
}

#[test]
fn hole_face_accepts_two_inner_loops_and_uses_the_area_centroid() {
    // Outer 40x40 with two 8x8 holes: [2,10]^2 (centroid (6, 6)) and
    // [29,37]x[26,34] (centroid (33, 30)). The second hole is clockwise to pin
    // the orientation-independent |area| again.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let first = square(2.0, 2.0, 8.0, 1.0);
    let mut second = square(29.0, 26.0, 8.0, 1.0);
    second.reverse();
    let expected = region_centroid(&outer, &[first.as_slice(), second.as_slice()]);
    assert!(
        approx(expected[0], 461.0 / 23.0) && approx(expected[1], 464.0 / 23.0),
        "the two-hole material centroid is (461/23, 464/23), got {expected:?}"
    );
    assert!(
        !(approx(expected[0], 20.0) && approx(expected[1], 20.0)),
        "the centroid is not the outer-loop-only area centroid"
    );

    let entity = face_from_cycles(&outer, &[first.as_slice(), second.as_slice()]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(2.0, Some(0.5)))
        .expect("HOLE FACE with two inner loops");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the in-material hole is applied"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "extrude, transform, subtract");
    let transform = transform_of(&recorded[1]);
    expect_point(
        transform.apply_point(p(0.0, 0.0, 0.0)),
        expected[0],
        expected[1],
        1.0,
    );
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), 0.0, 0.0, -1.0);
}

#[test]
fn hole_face_accepts_inner_loops_when_the_outer_loop_is_not_first() {
    // Same geometry with the outer loop last; containment still identifies the
    // 40x40 ring as the outer boundary and the centroid is unchanged.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let first = square(2.0, 2.0, 8.0, 1.0);
    let second = square(29.0, 26.0, 8.0, 1.0);
    let expected = region_centroid(&outer, &[first.as_slice(), second.as_slice()]);
    let entity = face_with_loop_order(
        &outer,
        &[first.as_slice(), second.as_slice(), outer.as_slice()],
    );
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let outcome = run_hole(&mut app, &mut session, face_hole(2.0, Some(0.5)))
        .expect("HOLE FACE with the outer loop last");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the in-material hole is applied"
    );
    assert_eq!(stored_shell_id(&app), SHIFTED_SHELL, "stored result");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "extrude, transform, subtract");
    let transform = transform_of(&recorded[1]);
    expect_point(
        transform.apply_point(p(0.0, 0.0, 0.0)),
        expected[0],
        expected[1],
        1.0,
    );
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), 0.0, 0.0, -1.0);
}

#[test]
fn hole_face_keeps_face_bounds_for_the_concentric_ring_and_concave_face() {
    // A valid topology (concentric 12x12 inner loop) whose material centroid
    // falls inside the inner hole stays `hole.face_bounds`.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let inner = square(14.0, 14.0, 12.0, 1.0);
    let ring = face_from_cycles(&outer, &[inner.as_slice()]);
    expect_face_bounds_refusal(
        "concentric ring centroid inside the inner loop",
        ring,
        face_hole(4.0, Some(0.5)),
        "2.00",
    );

    // A single concave U-shaped loop is a valid one-ring topology; its area
    // centroid in the notch stays `hole.face_bounds`.
    let concave = [
        p(0.0, 0.0, 1.0),
        p(10.0, 0.0, 1.0),
        p(10.0, 10.0, 1.0),
        p(7.0, 10.0, 1.0),
        p(7.0, 3.0, 1.0),
        p(3.0, 3.0, 1.0),
        p(3.0, 10.0, 1.0),
        p(0.0, 10.0, 1.0),
    ];
    let u_shape = face_from_cycles(&concave, &[]);
    expect_face_bounds_refusal(
        "centroid outside a concave face",
        u_shape,
        face_hole(2.0, Some(0.5)),
        "1.00",
    );
}
