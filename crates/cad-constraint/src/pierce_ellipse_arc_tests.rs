//! Solver tests for `Constraint::PointOnEllipseArc` (PIERCE on a POINT and an
//! ELLIPSE segment).
//!
//! The ellipse frame (`center`, `e1`, `e2`, semi-axes, `start`, `sweep`) is a
//! set of constants supplied by the caller; only the POINT's XY coordinates
//! move. `E(theta) = center + major * cos(theta) * e1 + minor * sin(theta) *
//! e2`, and the arc covers the closed interval between `start` and `start +
//! sweep`. The two residuals are `p - q`, where `q` is the point of that arc
//! segment nearest to `p`.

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
    assert!(solution.residual < 1e-6, "{solution:?}");
    solution
}

fn axis_aligned(a: f64, b: f64, start: f64, sweep: f64) -> Constraint {
    Constraint::PointOnEllipseArc {
        point: 0,
        center: [0.0, 0.0],
        e1: [1.0, 0.0],
        e2: [0.0, 1.0],
        major: a,
        minor: b,
        start,
        sweep,
    }
}

fn ellipse_point(a: f64, b: f64, theta: f64) -> [f64; 2] {
    [a * theta.cos(), b * theta.sin()]
}

fn distance(first: [f64; 2], second: [f64; 2]) -> f64 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}

fn assert_on_ellipse(point: [f64; 2], a: f64, b: f64) {
    let equation = (point[0] / a).powi(2) + (point[1] / b).powi(2) - 1.0;
    assert!(
        equation.abs() < 1e-5,
        "{point:?} is not on the a={a} b={b} ellipse: residual {equation}"
    );
}

fn assert_locally_nearest_inside_range(
    source: [f64; 2],
    solved_point: [f64; 2],
    a: f64,
    b: f64,
    lo: f64,
    hi: f64,
) {
    let theta = (solved_point[1] / b).atan2(solved_point[0] / a);
    let base = distance(source, solved_point);
    for delta in [1e-3, 1e-2, 0.2] {
        for angle in [theta - delta, theta + delta] {
            if angle < lo || angle > hi {
                continue;
            }
            let perturbed = ellipse_point(a, b, angle);
            let candidate = distance(source, perturbed);
            assert!(
                candidate + 1e-7 >= base,
                "theta {theta}: candidate {angle} at {candidate} is closer than the projection \
                 {base}"
            );
        }
    }
}

#[test]
fn full_ellipse_projects_the_axis_points_to_the_vertices() {
    let tau = std::f64::consts::TAU;
    for (start, sweep) in [(0.0, tau), (0.0, -tau), (0.7, tau)] {
        let solution = solved(&[[10.0, 0.0]], &[axis_aligned(5.0, 3.0, start, sweep)]);
        close(solution.points[0][0], 5.0);
        close(solution.points[0][1], 0.0);

        let solution = solved(&[[0.0, 10.0]], &[axis_aligned(5.0, 3.0, start, sweep)]);
        close(solution.points[0][0], 0.0);
        close(solution.points[0][1], 3.0);
    }
}

#[test]
fn full_ellipse_off_axis_point_lands_on_the_support_and_is_locally_nearest() {
    let source = [4.0, 5.0];
    let solution = solved(
        &[source],
        &[axis_aligned(5.0, 3.0, 0.0, std::f64::consts::TAU)],
    );
    let at = solution.points[0];
    assert_on_ellipse(at, 5.0, 3.0);
    assert!(
        (at[0] - source[0]).abs() > 1e-3 || (at[1] - source[1]).abs() > 1e-3,
        "the point moved onto the ellipse: {solution:?}"
    );
    assert_locally_nearest_inside_range(
        source,
        at,
        5.0,
        3.0,
        -std::f64::consts::TAU,
        std::f64::consts::TAU,
    );
}

#[test]
fn quarter_ellipse_outside_angle_clamps_to_the_nearer_endpoint() {
    // Quarter arc from (5, 0) at theta = 0 to (0, 3) at theta = pi/2. The
    // point (-4, 4) lies in the second quadrant; it is sqrt(17) from (0, 3)
    // and sqrt(97) from (5, 0), and the distance along the arc only grows, so
    // the nearer endpoint is (0, 3).
    let solution = solved(
        &[[-4.0, 4.0]],
        &[axis_aligned(5.0, 3.0, 0.0, std::f64::consts::FRAC_PI_2)],
    );
    close(solution.points[0][0], 0.0);
    close(solution.points[0][1], 3.0);
}

#[test]
fn quarter_ellipse_interior_angle_projects_onto_the_arc_segment() {
    let source = [2.0, 1.0];
    let solution = solved(
        &[source],
        &[axis_aligned(5.0, 3.0, 0.0, std::f64::consts::FRAC_PI_2)],
    );
    let at = solution.points[0];
    assert_on_ellipse(at, 5.0, 3.0);
    let theta = (at[1] / 3.0).atan2(at[0] / 5.0);
    assert!(
        (-1e-6..=std::f64::consts::FRAC_PI_2 + 1e-6).contains(&theta),
        "the projected angle {theta} left [0, pi/2]"
    );
    assert_locally_nearest_inside_range(
        source,
        at,
        5.0,
        3.0,
        -1e-6,
        std::f64::consts::FRAC_PI_2 + 1e-6,
    );
}

#[test]
fn reverse_sweep_quarter_ellipse_uses_the_same_segment() {
    // start = pi/2, sweep = -pi/2 sweeps from (0, 3) back to (5, 0): the sign
    // only orders the endpoints, the covered point set is the same quarter.
    let reverse = axis_aligned(
        5.0,
        3.0,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    );
    let forward = axis_aligned(5.0, 3.0, 0.0, std::f64::consts::FRAC_PI_2);
    for constraint in [reverse, forward] {
        let solution = solved(&[[-4.0, 4.0]], &[constraint]);
        close(solution.points[0][0], 0.0);
        close(solution.points[0][1], 3.0);
    }

    let solution = solved(&[[2.0, 1.0]], &[reverse]);
    let at = solution.points[0];
    assert_on_ellipse(at, 5.0, 3.0);
    let theta = (at[1] / 3.0).atan2(at[0] / 5.0);
    assert!(
        (-1e-6..=std::f64::consts::FRAC_PI_2 + 1e-6).contains(&theta),
        "the projected angle {theta} left [0, pi/2]"
    );
}

#[test]
fn zero_or_tiny_sweep_lands_on_its_endpoint() {
    for sweep in [0.0, 1e-12, -1e-12] {
        let solution = solved(&[[10.0, 10.0]], &[axis_aligned(5.0, 3.0, 0.0, sweep)]);
        close(solution.points[0][0], 5.0);
        close(solution.points[0][1], 0.0);
    }
}

#[test]
fn a_point_at_the_center_lands_on_the_smaller_semi_axis_vertex() {
    let solution = solved(
        &[[0.0, 0.0]],
        &[axis_aligned(5.0, 3.0, 0.0, std::f64::consts::TAU)],
    );
    close(solution.points[0][0], 0.0);
    close(solution.points[0][1], 3.0);

    let solution = solved(
        &[[0.0, 0.0]],
        &[axis_aligned(3.0, 5.0, 0.0, std::f64::consts::TAU)],
    );
    close(solution.points[0][0], 3.0);
    close(solution.points[0][1], 0.0);
}

#[test]
fn circular_ellipse_falls_back_to_the_point_on_arc_rule() {
    let full = solved(
        &[[0.0, -8.0]],
        &[axis_aligned(5.0, 5.0, 0.0, std::f64::consts::TAU)],
    );
    close(full.points[0][0], 0.0);
    close(full.points[0][1], -5.0);

    // A point below the upper semicircle clamps to the nearer endpoint (-5, 0).
    let half = solved(
        &[[-8.0, -4.0]],
        &[axis_aligned(5.0, 5.0, 0.0, std::f64::consts::PI)],
    );
    close(half.points[0][0], -5.0);
    close(half.points[0][1], 0.0);
}

#[test]
fn a_degenerate_or_non_finite_ellipse_arc_is_refused() {
    let build = |center: [f64; 2],
                 e1: [f64; 2],
                 e2: [f64; 2],
                 major: f64,
                 minor: f64,
                 start: f64,
                 sweep: f64| Constraint::PointOnEllipseArc {
        point: 0,
        center,
        e1,
        e2,
        major,
        minor,
        start,
        sweep,
    };
    let ok_e1 = [1.0, 0.0];
    let ok_e2 = [0.0, 1.0];
    let cases = [
        build([f64::NAN, 0.0], ok_e1, ok_e2, 5.0, 3.0, 0.0, 1.0),
        build([0.0, 0.0], [f64::INFINITY, 0.0], ok_e2, 5.0, 3.0, 0.0, 1.0),
        build([0.0, 0.0], ok_e1, [f64::NAN, 1.0], 5.0, 3.0, 0.0, 1.0),
        build([0.0, 0.0], ok_e1, ok_e2, 0.0, 3.0, 0.0, 1.0),
        build([0.0, 0.0], ok_e1, ok_e2, 5.0, -3.0, 0.0, 1.0),
        build([0.0, 0.0], ok_e1, ok_e2, 5.0, 3.0, f64::NAN, 1.0),
        build([0.0, 0.0], ok_e1, ok_e2, 5.0, 3.0, 0.0, f64::INFINITY),
    ];
    for constraint in cases {
        let error = solve(&[[10.0, 0.0]], &[constraint], SolveOptions::default())
            .expect_err("a degenerate ellipse arc is refused");
        assert_eq!(error, SolveError::InvalidEllipse);
    }
}
