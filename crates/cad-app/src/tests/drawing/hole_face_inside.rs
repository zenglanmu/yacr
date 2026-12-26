//! `HOLE FACE` exact point-in-loop hole-centre material membership
//! (`face_inside`).
//!
//! The hole centre's material membership is now exact for loops made of
//! `Line`/`Circle`/`Arc` edges: the 2D even-odd ray parity against the true
//! curves (a boundary point at most `1e-9` from the loop is not strictly
//! inside), with a fallback to the sampled polygon only when an edge has no
//! exact 2D description (`Unsupported`, a tilted circular edge, ...). Ring
//! simplicity and inner-loop nesting are exact on the true curves since r129
//! (`hole_face_topology.rs`); r128 made outer/inner classification exact
//! against the candidate ring's true curves (on the other ring's sampled
//! vertices) and cross-ring edge intersection exact (`hole_face_cross.rs`).
//!
//! The helper contracts pin the analytic membership and show the sliver
//! between a circle and its 64-chord inscribed polygon: at the angle halfway
//! between two sampled vertices (`π/64`), the sampled chord is the apothem
//! `5·cos(π/64) ≈ 4.993977`, so a radius-4.999 point is outside the sampled
//! polygon and inside the true circle. The end-to-end fixture replaces the unit
//! box's top face loops and uses the shared fake modeler from `hole_face.rs`.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::{p, plane_face};

use crate::app_hole::face_region::face_distance::FaceFrame;
use crate::app_hole::face_region::face_inside::exact_point_strictly_inside_loop;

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

/// A full-circle loop in the top-face plane.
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

/// The 64-chord sampled ring the `HOLE FACE` sampler produces for `circle`.
fn sampled_ring(center: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    (0..64)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / 64.0;
            [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ]
        })
        .collect()
}

/// Distance from `point` to the segment `start..end` (the sampled-polygon
/// edge distance rule).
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

/// The sampled-polygon even-odd membership used before this round.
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

/// The sampled-polygon strictly-inside membership: inside the polygon and not
/// within `1e-9` of an edge.
fn sampled_strictly_inside(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    for index in 0..ring.len() {
        if point_to_segment(point, ring[index], ring[(index + 1) % ring.len()]) <= 1e-9 {
            return false;
        }
    }
    sampled_polygon_contains(point, ring)
}

#[test]
fn exact_membership_of_a_full_circle_separates_the_sliver_from_the_sampled_polygon() {
    let frame = unit_frame();
    let circle = circle_loop(p(0.0, 0.0, 1.0), 5.0);
    let sampled = sampled_ring([0.0, 0.0], 5.0);
    let exact = |point: [f64; 2]| exact_point_strictly_inside_loop(&circle, frame, point);

    // Centre and a point near the angle-0 vertex are inside both ways.
    assert_eq!(exact([0.0, 0.0]), Some(true), "the circle centre");
    assert!(sampled_strictly_inside([0.0, 0.0], &sampled));
    assert_eq!(exact([4.999, 0.0]), Some(true), "near the angle-0 vertex");
    assert!(sampled_strictly_inside([4.999, 0.0], &sampled));

    // Halfway between the sampled vertices at 0 and 2π/64 the 64-chord chord
    // is the apothem r·cos(π/64) ≈ 4.993977 < 4.999: the sampled polygon says
    // outside while the true circle says inside.
    let angle = PI / 64.0;
    let apothem = 5.0 * angle.cos();
    assert!(
        apothem > 4.99,
        "the 64-chord apothem {apothem} must sit above 4.99"
    );
    assert!(
        apothem < 4.999,
        "the 64-chord apothem {apothem} must sit between 4.99 and 4.999"
    );
    let sliver = [4.999 * angle.cos(), 4.999 * angle.sin()];
    assert_eq!(exact(sliver), Some(true), "exact membership at {sliver:?}");
    assert!(
        !sampled_strictly_inside(sliver, &sampled),
        "the sampled 64-gon must miss the sliver point {sliver:?}"
    );

    // A point inside the sampled apothem is inside both ways.
    let inside_sample = [4.99 * angle.cos(), 4.99 * angle.sin()];
    assert_eq!(exact(inside_sample), Some(true));
    assert!(sampled_strictly_inside(inside_sample, &sampled));

    // Outside the true circle.
    let outside = [5.01 * angle.cos(), 5.01 * angle.sin()];
    assert_eq!(exact(outside), Some(false));
    assert!(!sampled_strictly_inside(outside, &sampled));

    // Boundary tolerance: the boundary itself and anything within 1e-9 of it
    // is not strictly inside; 1e-6 and 2e-9 inside are.
    assert_eq!(exact([5.0, 0.0]), Some(false), "on the boundary");
    assert_eq!(exact([4.999999, 0.0]), Some(true), "1e-6 inside");
    assert_eq!(
        exact([5.0 - 5e-10, 0.0]),
        Some(false),
        "within the 1e-9 boundary band"
    );
    assert_eq!(
        exact([5.0 - 2e-9, 0.0]),
        Some(true),
        "outside the 1e-9 boundary band"
    );
}

#[test]
fn exact_membership_of_a_semicircle_loop_switches_direction_for_degenerate_rays() {
    let frame = unit_frame();
    let upper = upper_semicircle_loop();
    let exact = |point: [f64; 2]| exact_point_strictly_inside_loop(&upper, frame, point);

    assert_eq!(exact([5.0, 2.0]), Some(true), "inside near the arc top");
    assert_eq!(exact([1.0, 0.5]), Some(true), "inside near the left end");
    assert_eq!(exact([5.0, 6.0]), Some(false), "outside above the arc");
    assert_eq!(exact([-1.0, 0.5]), Some(false), "outside left");
    assert_eq!(exact([12.0, 0.5]), Some(false), "outside right");

    // On the diameter line y = 0 the +X ray is collinear with the bottom line
    // and passes both arc endpoints, so the first candidate direction is
    // degenerate and the next one decides: both points are outside. (A naive
    // +X cast would count the arc start endpoint once and report the left
    // point as inside.)
    assert_eq!(exact([-5.0, 0.0]), Some(false), "left of the diameter");
    assert_eq!(exact([15.0, 0.0]), Some(false), "right of the diameter");

    // The midpoint of the diameter is on the line edge.
    assert_eq!(exact([5.0, 0.0]), Some(false), "boundary of the diameter");
}

#[test]
fn exact_membership_of_two_semicircular_arcs_matches_a_full_circle() {
    let frame = unit_frame();
    let center = p(0.0, 0.0, 1.0);
    let circle = circle_loop(center, 5.0);
    let arcs = arc_loop(center, 5.0);
    let angle = PI / 64.0;
    let sliver = [4.999 * angle.cos(), 4.999 * angle.sin()];
    let inside_sample = [4.99 * angle.cos(), 4.99 * angle.sin()];
    let outside = [5.01 * angle.cos(), 5.01 * angle.sin()];

    for point in [
        [0.0, 0.0],
        sliver,
        inside_sample,
        outside,
        [5.0, 0.0],
        [-1.0, 0.5],
        [6.0, 0.5],
        [0.5, -0.5],
    ] {
        assert_eq!(
            exact_point_strictly_inside_loop(&arcs, frame, point),
            exact_point_strictly_inside_loop(&circle, frame, point),
            "two semicircular arcs must agree with the full circle at {point:?}"
        );
    }
    assert_eq!(
        exact_point_strictly_inside_loop(&arcs, frame, [0.0, 0.0]),
        Some(true),
        "the circle centre"
    );
    assert_eq!(
        exact_point_strictly_inside_loop(&arcs, frame, sliver),
        Some(true),
        "the sliver point"
    );
    assert_eq!(
        exact_point_strictly_inside_loop(&arcs, frame, outside),
        Some(false),
        "outside"
    );
    assert_eq!(
        exact_point_strictly_inside_loop(&arcs, frame, [5.0, 0.0]),
        Some(false),
        "boundary"
    );
}

#[test]
fn exact_membership_is_independent_of_loop_direction() {
    let frame = unit_frame();
    let forward = upper_semicircle_loop();
    let reversed = reversed_upper_semicircle_loop();
    for point in [
        [5.0, 2.0],
        [1.0, 0.5],
        [5.0, 6.0],
        [-1.0, 0.5],
        [12.0, 0.5],
        [-5.0, 0.0],
        [15.0, 0.0],
        [5.0, 0.0],
    ] {
        assert_eq!(
            exact_point_strictly_inside_loop(&forward, frame, point),
            exact_point_strictly_inside_loop(&reversed, frame, point),
            "the reversed semicircle must agree at {point:?}"
        );
    }

    let square = line_loop(&square_cycle(0.0, 0.0, 10.0));
    let mut reversed_cycle = square_cycle(0.0, 0.0, 10.0);
    reversed_cycle.reverse();
    let reversed_square = line_loop(&reversed_cycle);
    for point in [
        [5.0, 5.0],
        [12.0, 5.0],
        [-1.0, 5.0],
        [5.0, -1.0],
        [5.0, 11.0],
    ] {
        assert_eq!(
            exact_point_strictly_inside_loop(&square, frame, point),
            exact_point_strictly_inside_loop(&reversed_square, frame, point),
            "the reversed square must agree at {point:?}"
        );
    }
}

#[test]
fn exact_membership_returns_none_for_unsupported_or_unprojectable_edges() {
    let frame = unit_frame();
    let point = [2.0, 1.0];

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
    let tilted = BrepLoop {
        edges: vec![BrepCurve::Circle {
            center: p(2.0, 1.0, 1.0),
            normal: p(1.0, 0.0, 0.0),
            u_dir: p(0.0, 1.0, 0.0),
            radius: 2.0,
        }],
    };
    let zero_radius = BrepLoop {
        edges: vec![BrepCurve::Circle {
            center: p(2.0, 1.0, 1.0),
            normal: p(0.0, 0.0, 1.0),
            u_dir: p(1.0, 0.0, 0.0),
            radius: 0.0,
        }],
    };
    let empty = BrepLoop { edges: Vec::new() };

    for (label, loop_) in [
        ("unsupported", &unsupported),
        ("mixed line + unsupported", &mixed),
        ("tilted circle (projection not a circle)", &tilted),
        ("zero radius", &zero_radius),
        ("empty loop", &empty),
    ] {
        assert!(
            exact_point_strictly_inside_loop(loop_, frame, point).is_none(),
            "{label} must return None so the caller falls back to the sampled polygon"
        );
    }
}

#[test]
fn hole_face_accepts_a_hole_on_the_exact_ring_material_centroid() {
    let outer = line_loop(&square_cycle(0.0, 0.0, 40.0));
    let inner = circle_loop(p(10.0, 20.0, 1.0), 8.0);
    let entity = face_with_loops(vec![outer.clone(), inner.clone()]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(2.0, Some(0.5)))
        .expect("HOLE FACE on the ring material");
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
    let center = transform.apply_point(p(0.0, 0.0, 0.0));

    // Exact material centroid of the 40x40 square minus the radius-8 circle:
    // C = (A_out·C_out − A_in·C_in)/(A_out − A_in).
    let outer_area = 1600.0;
    let inner_area = 64.0 * PI;
    let expected_x = (outer_area * 20.0 - inner_area * 10.0) / (outer_area - inner_area);
    assert!(
        (center.x - expected_x).abs() < 1e-6,
        "hole centre x {} must be the exact material centroid {expected_x}",
        center.x
    );
    assert!(
        (center.y - 20.0).abs() < 1e-6,
        "hole centre y {} must be 20",
        center.y
    );
    assert!(
        (center.z - 1.0).abs() < 1e-6,
        "hole centre z {} must be 1",
        center.z
    );

    // The exact membership agrees with the material: strictly inside the
    // outer square and strictly outside the inner circle.
    let frame = unit_frame();
    let center_2d = [expected_x, 20.0];
    assert_eq!(
        exact_point_strictly_inside_loop(&outer, frame, center_2d),
        Some(true),
        "the centroid is strictly inside the outer square"
    );
    assert_eq!(
        exact_point_strictly_inside_loop(&inner, frame, center_2d),
        Some(false),
        "the centroid is strictly outside the inner circle"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
}

#[test]
fn hole_face_refuses_a_centroid_strictly_inside_a_circular_inner_loop() {
    // Concentric circles: the exact area centroid is the common centre, which
    // is strictly inside the radius-8 inner circle even though a radius-0.5
    // hole clears every boundary (distance 8 to the inner circle, 10 to the
    // outer one). Only the material-membership test refuses.
    let outer = circle_loop(p(0.0, 0.0, 1.0), 10.0);
    let inner = circle_loop(p(0.0, 0.0, 1.0), 8.0);
    let entity = face_with_loops(vec![outer, inner]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(1.0, Some(0.5)))
        .expect_err("centroid inside the circular inner loop");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{text}");
    assert!(
        text.contains("the hole (radius 0.50) does not fit inside the face boundary"),
        "{text}"
    );
    assert_eq!(revision(&app), before, "no revision");
    assert!(!app.can_undo(&DocumentId(1)), "no undo");
    assert!(
        calls.lock().unwrap().is_empty(),
        "no kernel call before the refusal"
    );
}
