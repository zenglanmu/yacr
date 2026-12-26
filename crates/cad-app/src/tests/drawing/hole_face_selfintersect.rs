//! `HOLE FACE` per-ring simplicity contracts (`hole.face_loops`).
//!
//! Every ring must be simple: non-adjacent edges may not intersect (proper
//! crossings, endpoint touches, T-junctions, collinear overlaps and
//! near-touches within the topology epsilon all count), and adjacent edges may
//! only meet at the shared vertex (no collinear overlap or fold-back). Since
//! r129 a `Line`/`Circle`/`Arc` ring is judged on its true curves
//! (`hole_face_topology.rs`); the line-only fixtures here exercise the same
//! rules through the exact predicate. A self-intersecting outer loop is
//! `hole.face_loops` with `the outer loop self-intersects`; any other
//! self-intersecting ring is `hole.face_loops` with
//! `an inner loop self-intersects`. The refusal happens before the cross-ring
//! topology test, with zero writes.
//!
//! The pre-existing degenerate-ring area check still runs first: a symmetric
//! zero-area bowtie stays `hole.face_bounds` (`the selected face has a
//! degenerate boundary loop with no finite area`), while a self-intersecting
//! polygon whose shoelace area is non-zero is the `hole.face_loops` case.
//!
//! The planar-face fixtures replace the unit box's top face loops and use the
//! shared fake modeler from `hole_face.rs`, so every refusal is pinned before
//! any kernel call or transaction. Curve loops (a 64-chord circle and two
//! sampled semicircles) are simple sampled polygons and still cut.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{face_fixture, face_hole, face_of, top_face_mut, with_exact, SHIFTED_SHELL};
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

/// Replace the top face loops while keeping the unit box's plane surface.
fn top_face_with_loops(loops: Vec<BrepLoop>) -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.reversed = false;
        face.loops = loops;
    });
    entity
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

/// Two semicircular arcs that together close one circle in the top-face plane.
fn arc_loop(center: Point3, radius: f64) -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Arc {
                center,
                normal: p(0.0, 0.0, 1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius,
                start: p(center.x + radius, center.y, center.z),
                end: p(center.x - radius, center.y, center.z),
            },
            BrepCurve::Arc {
                center,
                normal: p(0.0, 0.0, 1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius,
                start: p(center.x - radius, center.y, center.z),
                end: p(center.x + radius, center.y, center.z),
            },
        ],
    }
}

fn expect_face_loops_refusal(label: &str, entity: DbEntity, detail: &str) {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err(label);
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

fn expect_face_bounds_code(label: &str, entity: DbEntity, detail: &str) {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err(label);
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{label}: {text}");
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

fn expect_face_bounds_radius(label: &str, entity: DbEntity, input: HoleInput, radius_text: &str) {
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
fn hole_face_refuses_a_nonzero_area_bowtie_outer_loop() {
    // (0,0)-(10,0)-(2,8)-(10,8): edges (10,0)-(2,8) and (10,8)-(0,0) cross,
    // while the shoelace area is 8 (non-zero), so the degenerate-ring check
    // passes and the per-ring simplicity check refuses with `hole.face_loops`.
    let bowtie = vec![
        p(0.0, 0.0, 1.0),
        p(10.0, 0.0, 1.0),
        p(2.0, 8.0, 1.0),
        p(10.0, 8.0, 1.0),
    ];
    let entity = face_from_cycles(&bowtie, &[]);
    expect_face_loops_refusal(
        "a non-zero-area bowtie outer loop",
        entity,
        "the outer loop self-intersects",
    );
}

#[test]
fn hole_face_keeps_face_bounds_for_a_zero_area_symmetric_bowtie() {
    // The symmetric bowtie (0,0)-(10,0)-(0,8)-(10,8) has shoelace area 0, so
    // the existing degenerate-ring check runs first and stays `face_bounds`.
    let bowtie = vec![
        p(0.0, 0.0, 1.0),
        p(10.0, 0.0, 1.0),
        p(0.0, 8.0, 1.0),
        p(10.0, 8.0, 1.0),
    ];
    let entity = face_from_cycles(&bowtie, &[]);
    expect_face_bounds_code(
        "a symmetric zero-area bowtie",
        entity,
        "degenerate boundary loop with no finite area",
    );
}

#[test]
fn hole_face_refuses_a_self_intersecting_inner_loop() {
    // A square outer ring with the non-zero-area (area 8) bowtie
    // (5,5)-(15,5)-(7,13)-(15,13) as an inner loop. Every bowtie vertex lies
    // strictly inside [0,40]^2, so only the per-ring simplicity check can
    // refuse it; the outer ring is simple and stays the candidate outer loop.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let bowtie = vec![
        p(5.0, 5.0, 1.0),
        p(15.0, 5.0, 1.0),
        p(7.0, 13.0, 1.0),
        p(15.0, 13.0, 1.0),
    ];
    let entity = face_from_cycles(&outer, &[bowtie.as_slice()]);
    expect_face_loops_refusal(
        "a self-intersecting inner loop",
        entity,
        "an inner loop self-intersects",
    );
}

#[test]
fn hole_face_refuses_a_fold_back_outer_loop() {
    // (0,0) -> (10,0) -> (4,0) -> (10,4) -> (0,4): consecutive edges
    // (0,0)-(10,0) and (10,0)-(4,0) share (10,0) and overlap from (4,0) to
    // (10,0). The shoelace area is 28, so only the adjacent-edge overlap
    // (fold-back) test can refuse it.
    // Start the cycle at a corner where the first three vertices are not
    // collinear: the fixture's plane normal comes from the first three points.
    let fold_back = vec![
        p(10.0, 4.0, 1.0),
        p(0.0, 4.0, 1.0),
        p(0.0, 0.0, 1.0),
        p(10.0, 0.0, 1.0),
        p(4.0, 0.0, 1.0),
    ];
    let entity = face_from_cycles(&fold_back, &[]);
    expect_face_loops_refusal(
        "a folded-back outer edge",
        entity,
        "the outer loop self-intersects",
    );
}

#[test]
fn hole_face_refuses_a_repeated_vertex_where_non_adjacent_edges_touch() {
    // v0 and v3 are both (0,0): the non-adjacent edges (0,0)-(10,0) and
    // (10,10)-(0,0) meet at the repeated vertex, which is an endpoint touch
    // of two non-adjacent edges. The shoelace area is 100, so the degenerate
    // check passes; the adjacent edges are all non-overlapping (the closing
    // vertical edge straight-continues into the bottom edge at (0,0)).
    let repeated = vec![
        p(0.0, 0.0, 1.0),
        p(10.0, 0.0, 1.0),
        p(10.0, 10.0, 1.0),
        p(0.0, 0.0, 1.0),
        p(-10.0, 10.0, 1.0),
        p(-10.0, 0.0, 1.0),
    ];
    let entity = face_from_cycles(&repeated, &[]);
    expect_face_loops_refusal(
        "a repeated vertex touched by non-adjacent edges",
        entity,
        "the outer loop self-intersects",
    );
}

#[test]
fn hole_face_still_accepts_two_simple_inner_loops() {
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let first = square(2.0, 2.0, 8.0, 1.0);
    let mut second = square(29.0, 26.0, 8.0, 1.0);
    second.reverse();
    let entity = face_from_cycles(&outer, &[first.as_slice(), second.as_slice()]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(2.0, Some(0.5)))
        .expect("HOLE FACE with two simple inner loops");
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
    assert_eq!(
        calls.lock().unwrap().len(),
        3,
        "extrude, transform, subtract"
    );
}

#[test]
fn hole_face_keeps_face_bounds_for_a_simple_concentric_ring() {
    // A valid simple topology whose material centroid (20, 20) falls inside
    // the concentric 12x12 inner hole stays `hole.face_bounds` (radius 2.00).
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let inner = square(14.0, 14.0, 12.0, 1.0);
    let entity = face_from_cycles(&outer, &[inner.as_slice()]);
    expect_face_bounds_radius(
        "a simple concentric ring",
        entity,
        face_hole(4.0, Some(0.5)),
        "2.00",
    );
}

#[test]
fn hole_face_keeps_face_bounds_for_the_concave_u_shape() {
    // The U-shaped outer loop is a simple (concave) polygon, so simplicity
    // passes; its area centroid (5, 53/12) lies in the notch outside the
    // material and the fit check stays `hole.face_bounds` (radius 1.00).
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
    let entity = face_from_cycles(&outer, &[]);
    expect_face_bounds_radius(
        "the concave U-shaped outer loop",
        entity,
        face_hole(2.0, Some(0.5)),
        "1.00",
    );
}

#[test]
fn hole_face_accepts_sampled_circle_and_arc_loops() {
    // Full circle: 64 chords, a simple convex sampled polygon, centre
    // (0.5, 0.5, 1) -> the hole is applied with the usual three kernel calls.
    let circle = top_face_with_loops(vec![circle_loop(p(0.5, 0.5, 1.0), 0.4)]);
    let (mut app, mut session, calls) = face_fixture(vec![circle]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(0.2, Some(0.5)))
        .expect("HOLE FACE on a 64-chord circle boundary");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the in-material hole on the circle is applied"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        3,
        "extrude, transform, subtract"
    );

    // Two semicircular arcs: the same 64-chord simple sampled polygon.
    let arcs = top_face_with_loops(vec![arc_loop(p(0.5, 0.5, 1.0), 0.4)]);
    let (mut app, mut session, calls) = face_fixture(vec![arcs]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(0.2, Some(0.5)))
        .expect("HOLE FACE on an arc-sampled circle boundary");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the in-material hole on the arc-sampled circle is applied"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        3,
        "extrude, transform, subtract"
    );
}
