//! Solver tests for `Constraint::MidpointArc` (MIDPOINT on a POINT and an ARC).
//!
//! The arc's mid-sweep direction `e` is a constant supplied by the caller:
//! `e = (cos(start + sweep / 2), sin(start + sweep / 2))`. The two residuals
//! are `p - (center + radius * e)` in X and Y. Center and radius are solver
//! variables (a free arc may move/resize), so the tests pin them with the
//! existing `FixedPoint`/`Radius` primitives when they expect the exact
//! mid-sweep point.

use crate::{solve_with_radii, Constraint, SolveError, SolveOptions, SolveStatus};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{a} != {b}");
}

fn solved(points: &[[f64; 2]], radii: &[f64], constraints: &[Constraint]) -> crate::Solution {
    let solution =
        solve_with_radii(points, radii, constraints, SolveOptions::default()).expect("solve");
    assert!(
        matches!(
            solution.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ),
        "{solution:?}"
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    solution
}

fn pinned_arc(center: [f64; 2], radius: f64) -> Vec<Constraint> {
    vec![
        Constraint::FixedPoint {
            point: 0,
            x: center[0],
            y: center[1],
        },
        Constraint::Radius {
            radius: 0,
            value: radius,
        },
    ]
}

#[test]
fn midpoint_arc_puts_the_point_at_the_half_sweep_point() {
    // Center (10, 10), radius 5, start 0, sweep pi (CCW): the mid-sweep angle
    // is pi/2, so `e = (0, 1)` and the arc midpoint is (10, 15).
    let mut constraints = pinned_arc([10.0, 10.0], 5.0);
    constraints.push(Constraint::MidpointArc {
        point: 1,
        center: 0,
        radius: 0,
        e: [0.0, 1.0],
    });
    let solution = solved(&[[10.0, 10.0], [12.0, 12.0]], &[5.0], &constraints);
    close(solution.points[1][0], 10.0);
    close(solution.points[1][1], 15.0);
    // The pinned center and radius do not drift.
    close(solution.points[0][0], 10.0);
    close(solution.points[0][1], 10.0);
    close(solution.radii[0], 5.0);
}

#[test]
fn midpoint_arc_uses_the_stored_direction_for_a_reversed_sweep() {
    // Start pi/2, sweep -pi/2 (clockwise): the mid-sweep angle is pi/4, so
    // `e = (cos 45, sin 45)` and the midpoint is center + r * e.
    let e = [
        std::f64::consts::FRAC_1_SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2,
    ];
    let mut constraints = pinned_arc([2.0, 3.0], 4.0);
    constraints.push(Constraint::MidpointArc {
        point: 1,
        center: 0,
        radius: 0,
        e,
    });
    let solution = solved(&[[2.0, 3.0], [0.0, 0.0]], &[4.0], &constraints);
    close(solution.points[1][0], 2.0 + 4.0 * e[0]);
    close(solution.points[1][1], 3.0 + 4.0 * e[1]);
}

#[test]
fn midpoint_arc_with_a_free_center_and_radius_still_reaches_zero_residual() {
    // Nothing is pinned: the solver may move the POINT, the arc center and
    // the radius. The residual is zero exactly when the point equals
    // center + radius * e.
    let e = [0.0, 1.0];
    let solution = solved(
        &[[1.0, 2.0], [4.0, 4.0]],
        &[3.0],
        &[Constraint::MidpointArc {
            point: 1,
            center: 0,
            radius: 0,
            e,
        }],
    );
    close(
        solution.points[1][0],
        solution.points[0][0] + solution.radii[0] * e[0],
    );
    close(
        solution.points[1][1],
        solution.points[0][1] + solution.radii[0] * e[1],
    );
}

#[test]
fn midpoint_arc_rejects_a_non_finite_direction() {
    let error = solve_with_radii(
        &[[10.0, 10.0], [12.0, 12.0]],
        &[5.0],
        &[Constraint::MidpointArc {
            point: 1,
            center: 0,
            radius: 0,
            e: [f64::NAN, 1.0],
        }],
        SolveOptions::default(),
    )
    .expect_err("a non-finite arc direction has no midpoint");
    assert_eq!(error, SolveError::InvalidMidpointArc);
}
