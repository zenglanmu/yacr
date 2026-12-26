//! Solver tests for `Constraint::PointOnEllipse` (PIERCE on an ELLIPSE).
//!
//! The ellipse is a set of constants, so only the POINT variable moves. The
//! residual is `(dot(d, e1) / a)^2 + (dot(d, e2) / b)^2 - 1` with
//! `d = p - center`; the solver is a local least-squares projection, so a
//! rotated ellipse only promises a point on the support ellipse (the
//! axis-aligned cases pin the nearest-axis endpoints).

use crate::{solve, Constraint, SolveError, SolveOptions, SolveStatus};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{a} != {b}");
}

fn solved(points: &[[f64; 2]], constraints: &[Constraint]) -> crate::Solution {
    let solution = solve(points, constraints, SolveOptions::default()).expect("solve");
    assert!(
        matches!(
            solution.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ),
        "{solution:?}"
    );
    solution
}

fn axis_aligned(a: f64, b: f64) -> Constraint {
    Constraint::PointOnEllipse {
        point: 0,
        center: [0.0, 0.0],
        e1: [1.0, 0.0],
        e2: [0.0, 1.0],
        a,
        b,
    }
}

#[test]
fn a_point_beyond_the_major_axis_lands_on_the_major_vertex() {
    let solution = solved(&[[14.0, 0.0]], &[axis_aligned(10.0, 5.0)]);
    close(solution.points[0][0], 10.0);
    close(solution.points[0][1], 0.0);
    assert!(solution.residual < 1e-6, "{solution:?}");
}

#[test]
fn a_point_beyond_the_minor_axis_lands_on_the_minor_vertex() {
    let solution = solved(&[[0.0, 8.0]], &[axis_aligned(10.0, 5.0)]);
    close(solution.points[0][0], 0.0);
    close(solution.points[0][1], 5.0);
    assert!(solution.residual < 1e-6, "{solution:?}");
}

#[test]
fn an_off_axis_point_projects_onto_the_ellipse() {
    let solution = solved(&[[9.0, 4.0]], &[axis_aligned(10.0, 5.0)]);
    let [x, y] = solution.points[0];
    let residual = (x / 10.0).powi(2) + (y / 5.0).powi(2) - 1.0;
    assert!(residual.abs() < 1e-5, "{solution:?}");
    assert!(solution.residual < 1e-6, "{solution:?}");
    assert!(
        (x - 9.0).abs() > 1e-3 || (y - 4.0).abs() > 1e-3,
        "the point moved onto the ellipse: {solution:?}"
    );
    assert!(
        (0.0..=10.0).contains(&x) && (0.0..=5.0).contains(&y),
        "the projection stays in the ellipse's first-quadrant box: {solution:?}"
    );
}

#[test]
fn a_rotated_ellipse_keeps_its_major_axis_direction() {
    let a = 8.0;
    let b = 4.0;
    let e1 = [
        std::f64::consts::FRAC_1_SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2,
    ];
    let e2 = [-e1[1], e1[0]];
    let start = [12.0 * e1[0], 12.0 * e1[1]];
    let solution = solved(
        &[start],
        &[Constraint::PointOnEllipse {
            point: 0,
            center: [0.0, 0.0],
            e1,
            e2,
            a,
            b,
        }],
    );
    let [x, y] = solution.points[0];
    let u = x * e1[0] + y * e1[1];
    let v = x * e2[0] + y * e2[1];
    let residual = (u / a).powi(2) + (v / b).powi(2) - 1.0;
    assert!(residual.abs() < 1e-5, "({u}, {v}): {solution:?}");
    assert!(solution.residual < 1e-6, "{solution:?}");
    close((x * x + y * y).sqrt(), a);
    close(v, 0.0);
}

#[test]
fn a_degenerate_or_non_finite_ellipse_is_refused() {
    let cases = [
        Constraint::PointOnEllipse {
            point: 0,
            center: [0.0, 0.0],
            e1: [1.0, 0.0],
            e2: [0.0, 1.0],
            a: 0.0,
            b: 5.0,
        },
        Constraint::PointOnEllipse {
            point: 0,
            center: [0.0, 0.0],
            e1: [1.0, 0.0],
            e2: [0.0, 1.0],
            a: 10.0,
            b: f64::NAN,
        },
        Constraint::PointOnEllipse {
            point: 0,
            center: [0.0, 0.0],
            e1: [f64::INFINITY, 0.0],
            e2: [0.0, 1.0],
            a: 10.0,
            b: 5.0,
        },
    ];
    for constraint in cases {
        let error = solve(&[[14.0, 0.0]], &[constraint], SolveOptions::default())
            .expect_err("a degenerate ellipse is refused");
        assert_eq!(error, SolveError::InvalidEllipse);
    }
}

#[test]
fn a_pinned_point_off_the_ellipse_conflicts_with_pierce() {
    let solution = solve(
        &[[14.0, 0.0]],
        &[
            Constraint::FixedPoint {
                point: 0,
                x: 14.0,
                y: 0.0,
            },
            axis_aligned(10.0, 5.0),
        ],
        SolveOptions::default(),
    )
    .expect("the model is well formed");
    assert!(
        matches!(
            solution.status,
            SolveStatus::Conflict | SolveStatus::NotConverged
        ),
        "{solution:?}"
    );
    assert!(solution.residual > 1e-6, "{solution:?}");
}
