//! `HOLE FACE` exact hole-circle fit distance contracts.
//!
//! The fit keeps the sampled polygon for loops that cannot be measured exactly
//! (the hole centre's material membership is exact for `Line`/`Circle`/`Arc`
//! loops since r124, `hole_face_inside.rs`), and the distance from the hole
//! centre to every `Line`/`Circle`/`Arc` boundary is the exact point-to-curve
//! distance (`face_distance`). The 64-chord
//! inscribed polygon of a circle is conservative: its edges sit at the
//! apothem `r·cos(π/64)` and never reach the true curve.
//!
//! The fixtures replace the unit box's top face loops (the same shape the
//! other `hole_face_*` contracts use); the fake modeler records the cutter
//! `Transform`, so the hole centre is pinned independently of the kernel.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::{p, plane_face};

use crate::app_hole::face_region::face_area::loop_area_centroid;
use crate::app_hole::face_region::face_distance::{
    exact_distance_to_loop, loop_clearance, sampled_distance_to_loop, FaceFrame,
};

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

/// A CCW square cycle at `z = 1` (the outward top normal is +Z).
fn square_cycle(x: f64, y: f64, size: f64) -> Vec<Point3> {
    vec![
        p(x, y, 1.0),
        p(x + size, y, 1.0),
        p(x + size, y + size, 1.0),
        p(x, y + size, 1.0),
    ]
}

/// The line-only loop around `cycle`.
fn line_loop(cycle: &[Point3]) -> BrepLoop {
    plane_face(0, cycle).loops[0].clone()
}

/// A full-circle loop about `normal` at `center`.
fn circle_loop_axis(center: Point3, radius: f64, normal: Point3) -> BrepLoop {
    BrepLoop {
        edges: vec![BrepCurve::Circle {
            center,
            normal,
            u_dir: p(1.0, 0.0, 0.0),
            radius,
        }],
    }
}

/// A full-circle loop in the top-face plane.
fn circle_loop(center: Point3, radius: f64) -> BrepLoop {
    circle_loop_axis(center, radius, p(0.0, 0.0, 1.0))
}

/// Line (0,0)-(10,0) then the CCW upper semicircle from (10,0) to (0,0).
fn upper_semicircle_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(10.0, 0.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(5.0, 0.0, 1.0),
                normal: p(0.0, 0.0, 1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(10.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
        ],
    }
}

/// The same upper semicircle point set traversed clockwise: the line runs the
/// other way and the arc normal is `-Z`.
fn reversed_upper_semicircle_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(10.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(5.0, 0.0, 1.0),
                normal: p(0.0, 0.0, -1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(0.0, 0.0, 1.0),
                end: p(10.0, 0.0, 1.0),
            },
        ],
    }
}

/// The lower semicircle (mirror of `upper_semicircle_loop` in y).
fn lower_semicircle_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(10.0, 0.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(5.0, 0.0, 1.0),
                normal: p(0.0, 0.0, -1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(10.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
        ],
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

/// Replace the unit box's top face loops while keeping its plane surface.
fn face_with_loops(loops: Vec<BrepLoop>) -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.reversed = false;
        face.loops = loops;
    });
    entity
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
fn hole_face_fit_uses_the_exact_circle_distance_and_accepts_a_hole_past_the_sampled_chords() {
    // A full circle of radius 5: the exact distance from the centre to the
    // boundary is 5, while the 64-chord inscribed polygon's distance (its
    // apothem) is 5·cos(π/64) ≈ 4.993977 < 4.995, so the old sampled fit would
    // have refused this hole.
    let apothem = 5.0 * (PI / 64.0).cos();
    assert!(
        apothem < 4.995,
        "the 64-chord apothem {apothem} must be below 4.995"
    );
    assert!(
        apothem > 4.993,
        "sanity: the 64-chord apothem {apothem} is ~4.994"
    );

    let entity = face_with_loops(vec![circle_loop(p(30.0, 20.0, 1.0), 5.0)]);
    let center = applied_face_hole_center(entity, 9.99, "the exact circle fit");
    assert_point_close(center, [30.0, 20.0, 1.0], "the exact circle fit");

    // A radius just past 5 is refused by the exact distance too: zero writes.
    let entity = face_with_loops(vec![circle_loop(p(30.0, 20.0, 1.0), 5.0)]);
    let radius = 10.01 / 2.0;
    expect_face_bounds_refusal(
        "the circle fit past the true radius",
        entity,
        face_hole(10.01, Some(0.5)),
        &format!("{radius:.2}"),
    );
}

#[test]
fn hole_face_fit_refuses_an_inner_circle_that_the_sampled_polygon_allows() {
    // Outer 40x40 square and a radius-10 inner circle at c. The material
    // centroid is C = (A_out·C_out − A_in·C_in)/(A_out − A_in). With
    // c = (20,20) − 9·(cos(π/64), sin(π/64)) the direction c→C is exactly
    // halfway between two vertices of the 64-chord sampled circle, where the
    // chord lies farthest inside the true circle and the sampled distance
    // overstates the clearance.
    let outer = line_loop(&square_cycle(0.0, 0.0, 40.0));
    let cx = 20.0 - 9.0 * (PI / 64.0).cos();
    let cy = 20.0 - 9.0 * (PI / 64.0).sin();
    let inner = circle_loop(p(cx, cy, 1.0), 10.0);
    let frame = unit_frame();

    let outer_sampled = [[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]];
    let (outer_area, outer_centroid) = loop_area_centroid(
        &outer,
        frame.placement,
        frame.origin,
        frame.u,
        frame.v,
        frame.normal,
        &outer_sampled,
    )
    .expect("the outer square encloses a finite area");
    let (inner_area, inner_centroid) = loop_area_centroid(
        &inner,
        frame.placement,
        frame.origin,
        frame.u,
        frame.v,
        frame.normal,
        &[],
    )
    .expect("the inner circle encloses a finite area");
    assert!(
        (outer_area - 1600.0).abs() < 1e-9,
        "outer area {outer_area}"
    );
    assert!(
        (inner_area - 100.0 * PI).abs() < 1e-9,
        "inner area {inner_area}"
    );
    let total = outer_area - inner_area;
    let center = [
        (outer_area * outer_centroid[0] - inner_area * inner_centroid[0]) / total,
        (outer_area * outer_centroid[1] - inner_area * inner_centroid[1]) / total,
    ];

    // The material centroid is outside the inner circle (and inside the
    // square), so only the distance decides the fit.
    let rho = ((center[0] - cx).powi(2) + (center[1] - cy).powi(2)).sqrt();
    assert!(
        rho > 10.0,
        "the centroid must stay outside the inner circle, rho {rho}"
    );
    let d_exact = exact_distance_to_loop(&inner, frame, center)
        .expect("the inner circle has an exact distance");
    assert!(
        (d_exact - (rho - 10.0)).abs() < 1e-9,
        "the exact circle distance {d_exact} must equal rho − 10 ({})",
        rho - 10.0
    );

    // The 64-chord sampled polygon is `c + 10·(cos θ, sin θ)` at the 64 angles
    // the sampler uses.
    let sampled: Vec<[f64; 2]> = (0..64)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / 64.0;
            [cx + 10.0 * angle.cos(), cy + 10.0 * angle.sin()]
        })
        .collect();
    let d_sampled = sampled_distance_to_loop(center, &sampled);
    assert!(
        d_sampled > d_exact + 1e-4,
        "the sampled chord distance {d_sampled} must exceed the exact distance {d_exact}"
    );

    // A radius between the two distances: the sampled rule would accept, the
    // exact rule refuses with `hole.face_bounds` and zero writes.
    let radius = d_exact + (d_sampled - d_exact) * 0.5;
    assert!(
        radius > d_exact,
        "the test radius {radius} must clear the exact distance {d_exact}"
    );
    assert!(
        radius < d_sampled,
        "the test radius {radius} must stay below the sampled distance {d_sampled}"
    );
    expect_face_bounds_refusal(
        "the exact inner-circle fit",
        face_with_loops(vec![outer, inner]),
        face_hole(2.0 * radius, Some(0.5)),
        &format!("{radius:.2}"),
    );
}

#[test]
fn exact_distance_to_a_semicircle_arc_uses_the_sweep_or_the_nearest_endpoint() {
    let frame = unit_frame();
    let upper = upper_semicircle_loop();

    // (5,3): the radial projection at angle π/2 lies on the upper semicircle,
    // so the arc distance is |3 − 5| = 2 (nearer than the 3 to the bottom line).
    let distance = exact_distance_to_loop(&upper, frame, [5.0, 3.0]).expect("the upper semicircle");
    assert!((distance - 2.0).abs() < 1e-12, "p=(5,3): {distance}");

    // (12,−4): the direction from the arc centre is below the diameter and out
    // of the upper sweep; the nearest arc point is the endpoint (10,0):
    // sqrt(2² + 4²) = sqrt(20). The radial formula would give sqrt(65) − 5.
    let radial = 65.0_f64.sqrt() - 5.0;
    let endpoint = 20.0_f64.sqrt();
    assert!(
        radial < endpoint - 0.5,
        "the radial distance must differ from the endpoint one"
    );
    let arc_only = BrepLoop {
        edges: vec![upper.edges[1].clone()],
    };
    let distance = exact_distance_to_loop(&arc_only, frame, [12.0, -4.0]).expect("the arc");
    assert!(
        (distance - endpoint).abs() < 1e-12,
        "arc-only p=(12,-4): {distance}"
    );
    // The full line+arc loop agrees here because its bottom line ends at the
    // same point (10,0).
    let distance =
        exact_distance_to_loop(&upper, frame, [12.0, -4.0]).expect("the upper semicircle");
    assert!(
        (distance - endpoint).abs() < 1e-12,
        "full loop p=(12,-4): {distance}"
    );

    // The arc endpoints and an interior radial point are on the curve.
    for point in [[10.0, 0.0], [5.0, 5.0], [0.0, 0.0]] {
        let distance = exact_distance_to_loop(&upper, frame, point)
            .unwrap_or_else(|| panic!("the upper semicircle at {point:?}"));
        assert!(
            distance.abs() < 1e-12,
            "on-curve point {point:?}: {distance}"
        );
    }

    // A point at the arc centre is `radius` from every point of the arc; the
    // same is true for a full circle viewed from its centre.
    let distance =
        exact_distance_to_loop(&arc_only, frame, [5.0, 0.0]).expect("the arc at its centre");
    assert!((distance - 5.0).abs() < 1e-12, "centre to arc: {distance}");
    let circle = circle_loop(p(5.0, 0.0, 1.0), 5.0);
    let distance =
        exact_distance_to_loop(&circle, frame, [5.0, 0.0]).expect("the circle at its centre");
    assert!(
        (distance - 5.0).abs() < 1e-12,
        "centre to circle: {distance}"
    );
}

#[test]
fn exact_distance_to_a_lower_or_reversed_arc_follows_its_sweep() {
    let frame = unit_frame();

    // Lower semicircle (arc normal −Z): the lower half is the curve, so the
    // point (5,−3) measures |3 − 5| = 2 through the arc.
    let lower = lower_semicircle_loop();
    let distance =
        exact_distance_to_loop(&lower, frame, [5.0, -3.0]).expect("the lower semicircle");
    assert!((distance - 2.0).abs() < 1e-12, "p=(5,-3): {distance}");

    // The point (5,3) is above the diameter and out of the lower sweep; the
    // arc-only distance is the endpoint (0,0)/(10,0): sqrt(5² + 3²) = sqrt(34).
    let lower_arc_only = BrepLoop {
        edges: vec![lower.edges[1].clone()],
    };
    let distance =
        exact_distance_to_loop(&lower_arc_only, frame, [5.0, 3.0]).expect("the lower arc");
    assert!(
        (distance - 34.0_f64.sqrt()).abs() < 1e-12,
        "p=(5,3): {distance}"
    );

    // Reversing both endpoints and normal keeps the upper point set: the
    // reversed arc still selects the upper half (2 at (5,3)).
    let reversed = reversed_upper_semicircle_loop();
    let distance =
        exact_distance_to_loop(&reversed, frame, [5.0, 3.0]).expect("the reversed semicircle");
    assert!(
        (distance - 2.0).abs() < 1e-12,
        "reversed p=(5,3): {distance}"
    );
}

#[test]
fn exact_distance_to_two_semicircular_arcs_matches_a_full_circle() {
    let frame = unit_frame();
    let center = p(5.0, 0.0, 1.0);
    let circle = circle_loop(center, 5.0);
    let arcs = arc_loop(center, 5.0);
    for point in [
        [12.0, 4.0],
        [5.0, 3.0],
        [1.0, -3.0],
        [5.0, 0.0],
        [10.0, 0.0],
    ] {
        let dx: f64 = point[0] - 5.0;
        let dy: f64 = point[1];
        let expected = ((dx * dx + dy * dy).sqrt() - 5.0).abs();
        let from_circle = exact_distance_to_loop(&circle, frame, point).expect("the full circle");
        let from_arcs = exact_distance_to_loop(&arcs, frame, point).expect("two semicircular arcs");
        assert!(
            (from_circle - expected).abs() < 1e-12,
            "circle at {point:?}: {from_circle} vs {expected}"
        );
        assert!(
            (from_arcs - expected).abs() < 1e-12,
            "arcs at {point:?}: {from_arcs} vs {expected}"
        );
    }
}

#[test]
fn exact_distance_to_a_line_loop_matches_the_sampled_segment_distance() {
    let frame = unit_frame();
    let square = line_loop(&square_cycle(0.0, 0.0, 40.0));
    let sampled = [[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]];
    for point in [[20.0, 20.0], [10.0, 5.0], [39.5, 20.0], [-2.0, 10.0]] {
        let exact = exact_distance_to_loop(&square, frame, point).expect("the line square");
        let sampled_distance = sampled_distance_to_loop(point, &sampled);
        assert!(
            (exact - sampled_distance).abs() < 1e-12,
            "line distance at {point:?}: {exact} vs {sampled_distance}"
        );
    }
}

#[test]
fn exact_distance_falls_back_to_the_sampled_polygon_for_unsupported_edges() {
    let frame = unit_frame();
    let point = [2.0, 1.0];
    let sampled = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];

    let unsupported = BrepLoop {
        edges: vec![BrepCurve::Unsupported {
            type_key: "test.unsupported".into(),
        }],
    };
    let mixed = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(4.0, 0.0, 1.0),
            },
            BrepCurve::Unsupported {
                type_key: "test.unsupported".into(),
            },
        ],
    };
    assert!(exact_distance_to_loop(&unsupported, frame, point).is_none());
    assert!(exact_distance_to_loop(&mixed, frame, point).is_none());

    // The fit helper then measures the sampled polygon: from (2,1) the
    // distance to the top edge y = 2 is 1.
    let fallback = loop_clearance(&unsupported, frame, point, &sampled);
    assert!(
        (fallback - 1.0).abs() < 1e-12,
        "unsupported fallback: {fallback}"
    );
    let fallback = loop_clearance(&mixed, frame, point, &sampled);
    assert!((fallback - 1.0).abs() < 1e-12, "mixed fallback: {fallback}");

    // A line-only loop uses the exact line distance (also 1 here).
    let lines = line_loop(&square_cycle(0.0, 0.0, 4.0));
    let exact = loop_clearance(&lines, frame, point, &sampled);
    assert!((exact - 1.0).abs() < 1e-12, "line exact: {exact}");

    // A circle whose plane does not match the face plane cannot be measured as
    // a 2D circle: it also returns None and falls back.
    let tilted = circle_loop_axis(p(2.0, 1.0, 1.0), 2.0, p(1.0, 0.0, 0.0));
    assert!(exact_distance_to_loop(&tilted, frame, point).is_none());
}
