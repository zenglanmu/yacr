//! Solver tests for `Constraint::TangentEllipse` (TANGENT on a LINE + ELLIPSE).
//!
//! The ellipse is a set of constants, so only the line endpoints move. The
//! single residual is `signed - side * h` with
//! `signed = dot(n, center - a)` (`n` the unit left normal of `a -> b`) and
//! `h = sqrt((A * dot(n, e1))^2 + (B * dot(n, e2))^2)` the ellipse support
//! half-width along `n`. The least-squares projection may translate and rotate
//! the line, so the tests recompute `signed` and `h` from the solved endpoints
//! rather than assuming a horizontal line after the solve.

use crate::{solve, Constraint, SolveError, SolveOptions, SolveStatus};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-5, "{a} != {b}");
}

fn axis_ellipse(side: Option<f64>) -> Constraint {
    Constraint::TangentEllipse {
        a: 0,
        b: 1,
        center: [0.0, 6.0],
        e1: [1.0, 0.0],
        e2: [0.0, 1.0],
        major: 10.0,
        minor: 5.0,
        side,
    }
}

/// Signed distance of the ellipse center from the solved line `a -> b` and
/// the ellipse support half-width along the line normal, recomputed from the
/// solved endpoints and the ellipse constants.
fn signed_and_half_width(
    points: &[[f64; 2]],
    center: [f64; 2],
    e1: [f64; 2],
    e2: [f64; 2],
    major: f64,
    minor: f64,
) -> (f64, f64) {
    let dx = points[1][0] - points[0][0];
    let dy = points[1][1] - points[0][1];
    let length = dx.hypot(dy);
    let u = [dx / length, dy / length];
    let n = [-u[1], u[0]];
    let signed = n[0] * (center[0] - points[0][0]) + n[1] * (center[1] - points[0][1]);
    let along_major = n[0] * e1[0] + n[1] * e1[1];
    let along_minor = n[0] * e2[0] + n[1] * e2[1];
    let half_width = (major * along_major).hypot(minor * along_minor);
    (signed, half_width)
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

#[test]
fn the_stored_side_drives_the_placement_from_either_starting_side() {
    // The line starts horizontal at y=0 (center above, signed +6) or y=12
    // (center below, signed -6). The stored side must win over the start side.
    for (y0, side) in [(0.0, 1.0), (12.0, 1.0)] {
        let solution = solved(&[[0.0, y0], [10.0, y0]], &[axis_ellipse(Some(side))]);
        let (signed, half_width) = signed_and_half_width(
            &solution.points,
            [0.0, 6.0],
            [1.0, 0.0],
            [0.0, 1.0],
            10.0,
            5.0,
        );
        close(signed, side * half_width);
        assert!(signed > 0.0, "y0 {y0}: the +side wins: {signed}");
        let mid_y = (solution.points[0][1] + solution.points[1][1]) * 0.5;
        assert!(
            (mid_y - y0).abs() > 1e-3,
            "y0 {y0}: the line moved to the tangent placement: {solution:?}"
        );
    }

    for (y0, side) in [(0.0, -1.0), (12.0, -1.0)] {
        let solution = solved(&[[0.0, y0], [10.0, y0]], &[axis_ellipse(Some(side))]);
        let (signed, half_width) = signed_and_half_width(
            &solution.points,
            [0.0, 6.0],
            [1.0, 0.0],
            [0.0, 1.0],
            10.0,
            5.0,
        );
        close(signed, side * half_width);
        assert!(signed < 0.0, "y0 {y0}: the -side wins: {signed}");
        let mid_y = (solution.points[0][1] + solution.points[1][1]) * 0.5;
        assert!(
            (mid_y - y0).abs() > 1e-3,
            "y0 {y0}: the line moved to the tangent placement: {solution:?}"
        );
    }
}

#[test]
fn a_missing_side_keeps_the_current_side() {
    // y=0: the center is above the line (signed +6) -> +side.
    let solution = solved(&[[0.0, 0.0], [10.0, 0.0]], &[axis_ellipse(None)]);
    let (signed, half_width) = signed_and_half_width(
        &solution.points,
        [0.0, 6.0],
        [1.0, 0.0],
        [0.0, 1.0],
        10.0,
        5.0,
    );
    close(signed, half_width);
    assert!(signed > 0.0, "{signed}");

    // y=8: the center is below the line (signed -2) -> -side.
    let solution = solved(&[[0.0, 8.0], [10.0, 8.0]], &[axis_ellipse(None)]);
    let (signed, half_width) = signed_and_half_width(
        &solution.points,
        [0.0, 6.0],
        [1.0, 0.0],
        [0.0, 1.0],
        10.0,
        5.0,
    );
    close(signed, -half_width);
    assert!(signed < 0.0, "{signed}");
    let mid_y = (solution.points[0][1] + solution.points[1][1]) * 0.5;
    assert!(
        mid_y > 8.0 + 1e-3,
        "the line lands above the center: {solution:?}"
    );
}

#[test]
fn a_rotated_ellipse_keeps_its_support_half_width() {
    let e1 = [
        std::f64::consts::FRAC_1_SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2,
    ];
    let e2 = [-e1[1], e1[0]];
    let rotated = |side: Option<f64>| Constraint::TangentEllipse {
        a: 0,
        b: 1,
        center: [0.0, 6.0],
        e1,
        e2,
        major: 10.0,
        minor: 5.0,
        side,
    };
    // A line that must stay horizontal has n=(0,1), so
    // h = sqrt((10^2 + 5^2) / 2) = sqrt(62.5).
    let expected_half_width = 62.5_f64.sqrt();
    for (side, expected_y) in [
        (1.0, 6.0 - expected_half_width),
        (-1.0, 6.0 + expected_half_width),
    ] {
        let solution = solved(
            &[[0.0, 0.0], [10.0, 0.0]],
            &[Constraint::Horizontal { a: 0, b: 1 }, rotated(Some(side))],
        );
        let (signed, half_width) =
            signed_and_half_width(&solution.points, [0.0, 6.0], e1, e2, 10.0, 5.0);
        close(half_width, expected_half_width);
        close(signed, side * expected_half_width);
        close(solution.points[0][1], expected_y);
        close(solution.points[1][1], expected_y);
    }

    // Without the Horizontal constraint the line may rotate as well; the
    // invariant is signed = side * h recomputed from the solved endpoints.
    for side in [1.0, -1.0] {
        let solution = solved(&[[0.0, 0.0], [10.0, 0.0]], &[rotated(Some(side))]);
        let (signed, half_width) =
            signed_and_half_width(&solution.points, [0.0, 6.0], e1, e2, 10.0, 5.0);
        close(signed, side * half_width);
        assert!(signed.signum() == side, "side {side}: {signed}");
        assert!(
            (5.0 - 1e-6..=10.0 + 1e-6).contains(&half_width),
            "the support half-width stays within the semi-axes: {half_width}"
        );
    }
}

#[test]
fn a_degenerate_or_non_finite_ellipse_and_bad_parameters_are_refused() {
    let bad_ellipses = [
        Constraint::TangentEllipse {
            a: 0,
            b: 1,
            center: [0.0, 0.0],
            e1: [1.0, 0.0],
            e2: [0.0, 1.0],
            major: 0.0,
            minor: 5.0,
            side: Some(1.0),
        },
        Constraint::TangentEllipse {
            a: 0,
            b: 1,
            center: [0.0, 0.0],
            e1: [1.0, 0.0],
            e2: [0.0, 1.0],
            major: 10.0,
            minor: f64::NAN,
            side: Some(1.0),
        },
        Constraint::TangentEllipse {
            a: 0,
            b: 1,
            center: [0.0, 0.0],
            e1: [f64::INFINITY, 0.0],
            e2: [0.0, 1.0],
            major: 10.0,
            minor: 5.0,
            side: Some(1.0),
        },
        Constraint::TangentEllipse {
            a: 0,
            b: 1,
            center: [0.0, 0.0],
            e1: [1.0, 0.0],
            e2: [0.0, f64::NAN],
            major: 10.0,
            minor: 5.0,
            side: Some(1.0),
        },
        Constraint::TangentEllipse {
            a: 0,
            b: 1,
            center: [f64::NAN, 0.0],
            e1: [1.0, 0.0],
            e2: [0.0, 1.0],
            major: 10.0,
            minor: 5.0,
            side: Some(1.0),
        },
    ];
    for constraint in bad_ellipses {
        let error = solve(
            &[[0.0, 0.0], [10.0, 0.0]],
            &[constraint],
            SolveOptions::default(),
        )
        .expect_err("a degenerate ellipse is refused");
        assert_eq!(error, SolveError::InvalidEllipse);
    }

    for side in [0.5, 0.0, -2.0, f64::NAN, f64::INFINITY] {
        let error = solve(
            &[[0.0, 0.0], [10.0, 0.0]],
            &[axis_ellipse(Some(side))],
            SolveOptions::default(),
        )
        .expect_err("a side other than +1/-1 is refused");
        assert_eq!(error, SolveError::InvalidTangentSide, "side {side}");
    }

    let degenerate = solve(
        &[[1.0, 1.0], [1.0, 1.0]],
        &[axis_ellipse(Some(1.0))],
        SolveOptions::default(),
    )
    .expect_err("a zero-length line is refused");
    assert_eq!(degenerate, SolveError::Degenerate { a: 0, b: 1 });

    let missing = solve(
        &[[0.0, 0.0], [10.0, 0.0]],
        &[Constraint::TangentEllipse {
            a: 0,
            b: 7,
            center: [0.0, 6.0],
            e1: [1.0, 0.0],
            e2: [0.0, 1.0],
            major: 10.0,
            minor: 5.0,
            side: Some(1.0),
        }],
        SolveOptions::default(),
    )
    .expect_err("a missing endpoint is refused");
    assert_eq!(
        missing,
        SolveError::IndexOutOfRange {
            index: 7,
            points: 2
        }
    );
}

#[test]
fn a_pinned_line_off_the_ellipse_tangent_conflicts() {
    let solution = solve(
        &[[0.0, 0.0], [10.0, 0.0]],
        &[
            Constraint::FixedPoint {
                point: 0,
                x: 0.0,
                y: 0.0,
            },
            Constraint::FixedPoint {
                point: 1,
                x: 10.0,
                y: 0.0,
            },
            axis_ellipse(Some(1.0)),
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
