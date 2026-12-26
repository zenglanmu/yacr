//! `HOLE FACE` exact single-ring simplicity and inner-loop nesting contracts.
//!
//! Ring simplicity is now decided on the true curves for loops of
//! `Line`/`Circle`/`Arc` edges (`face_intersect::exact_ring_self_intersects`):
//! non-adjacent edges may not intersect (crossings, endpoint touches,
//! T-junctions, collinear overlaps, tangency, coincident circle arcs), and
//! adjacent edges may only meet at their common endpoint(s) — any second
//! crossing, collinear overlap/fold-back or positive-length arc overlap is a
//! self-intersection. A single-edge full circle or proper arc is simple. A loop
//! with an `Unsupported` (or otherwise unprojectable) edge returns `None` and
//! keeps the sampled `ring_is_simple` fallback.
//!
//! Inner-loop nesting tests a sampled vertex of one ring against the other
//! ring's true curves (`vertex_strictly_inside_ring`), with the sampled
//! `point_strictly_inside` fallback; the refusal message
//! `an inner loop is nested inside another inner loop` is unchanged.
//!
//! The planar-face fixtures replace the unit box's top face loops and use the
//! shared fake modeler from `hole_face.rs`, so every refusal is pinned before
//! any kernel call or transaction.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{face_fixture, face_hole, face_of, top_face_mut, with_exact, SHIFTED_SHELL};
use super::solids::p;

use crate::app_hole::face_region::face_distance::FaceFrame;
use crate::app_hole::face_region::face_intersect::exact_ring_self_intersects;

const PI: f64 = std::f64::consts::PI;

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

fn line_edge(start: (f64, f64), end: (f64, f64)) -> BrepCurve {
    BrepCurve::Line {
        start: p(start.0, start.1, 1.0),
        end: p(end.0, end.1, 1.0),
    }
}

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

/// A closed loop of straight edges through `vertices` (consecutive edges share
/// a vertex, the last closes back to the first).
fn line_loop(vertices: &[(f64, f64)]) -> BrepLoop {
    let count = vertices.len();
    let mut edges = Vec::with_capacity(count);
    for index in 0..count {
        edges.push(line_edge(vertices[index], vertices[(index + 1) % count]));
    }
    BrepLoop { edges }
}

/// Line (0,0)-(10,0) then the CCW upper semicircle from (10,0) to (0,0): the
/// two adjacent edges share both endpoints and meet nowhere else.
fn upper_semicircle_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            line_edge((0.0, 0.0), (10.0, 0.0)),
            arc_edge((5.0, 0.0), 5.0, 0.0, PI),
        ],
    }
}

/// A 20x10 slot: bottom line, right half arc, top line, left half arc.
fn slot_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            line_edge((0.0, 0.0), (20.0, 0.0)),
            arc_edge((20.0, 5.0), 5.0, -PI / 2.0, PI / 2.0),
            line_edge((20.0, 10.0), (0.0, 10.0)),
            arc_edge((0.0, 5.0), 5.0, PI / 2.0, 3.0 * PI / 2.0),
        ],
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

fn assert_applied(label: &str, entity: DbEntity, diameter: f64) {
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
    assert_eq!(
        calls.lock().unwrap().len(),
        3,
        "{label}: extrude, transform, subtract"
    );
}

#[test]
fn exact_ring_self_intersects_accepts_simple_line_and_arc_loops() {
    let frame = unit_frame();
    let square = line_loop(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
    assert_eq!(
        exact_ring_self_intersects(&square, &frame),
        Some(false),
        "a line-only square is simple"
    );
    assert_eq!(
        exact_ring_self_intersects(&upper_semicircle_loop(), &frame),
        Some(false),
        "a line and an adjacent semicircle share both endpoints and nothing else"
    );
    assert_eq!(
        exact_ring_self_intersects(&slot_loop(), &frame),
        Some(false),
        "a two-line two-arc slot is simple"
    );
    assert_eq!(
        exact_ring_self_intersects(&circle_loop(p(0.0, 0.0, 1.0), 2.0), &frame),
        Some(false),
        "a single full circle is simple"
    );
    let single_arc = BrepLoop {
        edges: vec![arc_edge((0.0, 0.0), 2.0, 0.0, PI / 2.0)],
    };
    assert_eq!(
        exact_ring_self_intersects(&single_arc, &frame),
        Some(false),
        "a single proper arc is simple"
    );

    // line (0,0)-(1,0), a quarter arc from (1,0) to (2,1), then a line back to
    // (0,0): the adjacent line-arc pairs share exactly one endpoint each.
    let touching = BrepLoop {
        edges: vec![
            line_edge((0.0, 0.0), (1.0, 0.0)),
            arc_edge((1.0, 1.0), 1.0, -PI / 2.0, 0.0),
            line_edge((2.0, 1.0), (0.0, 0.0)),
        ],
    };
    assert_eq!(
        exact_ring_self_intersects(&touching, &frame),
        Some(false),
        "an adjacent line-arc pair touching only at the shared endpoint is legal"
    );
}

#[test]
fn exact_ring_self_intersects_refuses_crossing_and_overlapping_loops() {
    let frame = unit_frame();
    let bowtie = line_loop(&[(0.0, 0.0), (10.0, 0.0), (0.0, 8.0), (10.0, 8.0)]);
    assert_eq!(
        exact_ring_self_intersects(&bowtie, &frame),
        Some(true),
        "a bowtie's crossing non-adjacent lines self-intersect"
    );
    let fold_back = line_loop(&[(10.0, 4.0), (0.0, 4.0), (0.0, 0.0), (10.0, 0.0), (4.0, 0.0)]);
    assert_eq!(
        exact_ring_self_intersects(&fold_back, &frame),
        Some(true),
        "collinear adjacent edges folding back over each other self-intersect"
    );
    let repeated_vertex = line_loop(&[
        (0.0, 0.0),
        (10.0, 0.0),
        (10.0, 10.0),
        (0.0, 0.0),
        (-10.0, 10.0),
        (-10.0, 0.0),
    ]);
    assert_eq!(
        exact_ring_self_intersects(&repeated_vertex, &frame),
        Some(true),
        "non-adjacent edges touching at a repeated vertex self-intersect"
    );

    // Upper semicircle (1,0)->(-1,0); the line from (-1,0) to the arc interior
    // point (0.5, sqrt(3)/2) is the second intersection, and the closing chord
    // back to (1,0) completes the loop.
    let d = (0.5, 3.0_f64.sqrt() / 2.0);
    let line_arc_second = BrepLoop {
        edges: vec![
            arc_edge((0.0, 0.0), 1.0, 0.0, PI),
            line_edge((-1.0, 0.0), d),
            line_edge(d, (1.0, 0.0)),
        ],
    };
    assert_eq!(
        exact_ring_self_intersects(&line_arc_second, &frame),
        Some(true),
        "an adjacent line meeting the arc again away from the shared endpoint self-intersects"
    );

    // Arc 1 on circle (0,0) r1 spans 60°..320°; arc 2 on circle (1,0) r1 spans
    // 120°..240°. They share the endpoint P = (0.5, sqrt(3)/2) and meet again
    // at Q = (0.5, -sqrt(3)/2), an interior point of arc 1.
    let two_arc_second = BrepLoop {
        edges: vec![
            arc_edge((0.0, 0.0), 1.0, PI / 3.0, 320.0_f64.to_radians()),
            arc_edge((1.0, 0.0), 1.0, 2.0 * PI / 3.0, 4.0 * PI / 3.0),
        ],
    };
    assert_eq!(
        exact_ring_self_intersects(&two_arc_second, &frame),
        Some(true),
        "two adjacent arcs with a second intersection self-intersect"
    );
}

#[test]
fn exact_ring_self_intersects_falls_back_on_unsupported_edges() {
    let frame = unit_frame();
    let unsupported = BrepLoop {
        edges: vec![BrepCurve::Unsupported {
            type_key: "test.unsupported".into(),
        }],
    };
    assert_eq!(
        exact_ring_self_intersects(&unsupported, &frame),
        None,
        "an unsupported edge has no exact simplicity answer"
    );
    let mixed = BrepLoop {
        edges: vec![
            line_edge((0.0, 0.0), (10.0, 0.0)),
            BrepCurve::Unsupported {
                type_key: "test.unsupported".into(),
            },
        ],
    };
    assert_eq!(
        exact_ring_self_intersects(&mixed, &frame),
        None,
        "one unsupported edge in a loop falls back for the whole ring"
    );
}

#[test]
fn hole_face_refuses_a_self_intersecting_curve_loop_end_to_end() {
    // Same closed loop as the helper contract: the line from (-1,0) to the
    // upper arc's interior point (0.5, sqrt(3)/2) gives the loop a non-zero
    // exact area, so only the exact simplicity predicate can refuse it.
    let d = (0.5, 3.0_f64.sqrt() / 2.0);
    let loop_ = BrepLoop {
        edges: vec![
            arc_edge((0.0, 0.0), 1.0, 0.0, PI),
            line_edge((-1.0, 0.0), d),
            line_edge(d, (1.0, 0.0)),
        ],
    };
    let entity = face_with_loops(vec![loop_]);
    expect_face_loops_refusal(
        "a self-intersecting line-and-arc outer loop",
        entity,
        face_hole(0.2, Some(0.5)),
        "the outer loop self-intersects",
    );
}

#[test]
fn hole_face_accepts_the_simple_circle_sliver_ring() {
    // r128 sliver fixture: the radius-4.995 inner circle is 0.005 inside the
    // radius-10 outer circle; both are single-edge circles, so the exact
    // simplicity predicate returns `Some(false)` and the ring is accepted.
    let angle = PI / 64.0;
    let inner_center = [20.0 + 5.0 * angle.cos(), 20.0 + 5.0 * angle.sin()];
    let outer = circle_loop(p(20.0, 20.0, 1.0), 10.0);
    let inner = circle_loop(p(inner_center[0], inner_center[1], 1.0), 4.995);
    let entity = face_with_loops(vec![outer, inner]);
    assert_applied("the circle sliver ring", entity, 2.0);
}

#[test]
fn hole_face_refuses_nested_circular_inner_loops_and_accepts_disjoint_ones() {
    // Outer radius 10 at (20,20); inner A radius 4 at (20,25) is strictly
    // inside (5 + 4 < 10); inner B radius 1 at (20,27) is strictly inside A
    // (2 + 1 < 4) and inside the outer circle (7 + 1 < 10), with disjoint
    // edges. The exact nesting test must refuse B inside A.
    let outer = circle_loop(p(20.0, 20.0, 1.0), 10.0);
    let inner_a = circle_loop(p(20.0, 25.0, 1.0), 4.0);
    let inner_b = circle_loop(p(20.0, 27.0, 1.0), 1.0);
    let nested = face_with_loops(vec![outer.clone(), inner_a, inner_b]);
    expect_face_loops_refusal(
        "a circular inner loop nested inside another inner loop",
        nested,
        face_hole(2.0, Some(0.5)),
        "an inner loop is nested inside another inner loop",
    );

    // Non-nested circular inner loops: A radius 2 at (15,20), B radius 1 at
    // (25,20); both strictly inside the outer circle and edge-disjoint, so
    // the exact nesting test must not over-refuse.
    let first = circle_loop(p(15.0, 20.0, 1.0), 2.0);
    let second = circle_loop(p(25.0, 20.0, 1.0), 1.0);
    let disjoint = face_with_loops(vec![outer, first, second]);
    assert_applied("two disjoint circular inner loops", disjoint, 2.0);
}
