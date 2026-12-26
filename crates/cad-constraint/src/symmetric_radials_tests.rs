//! Solver tests for `Constraint::SymmetricRadials`, the primitive behind
//! `GEOMCONSTRAINT SYMMETRIC` over two CIRCLE/ARC entities about an axis LINE.
//!
//! The primitive mirrors the two center points about the axis and drives the
//! two radius variables equal. A CIRCLE and an ARC use exactly the same
//! center/radius variables, so the tests do not distinguish them here; the
//! application layer owns that mapping.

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
    solution
}

#[test]
fn two_symmetric_radials_solve_about_a_vertical_axis() {
    // Circle 1: center (2, 3), radius 2. Circle 2: center (12, 6), radius 4.
    // Axis: the vertical line x = 5, pinned at its endpoints so the solved
    // coordinates are determinate. Both centers and both radii are free, so
    // the projection distributes the correction between the two circles; the
    // solved configuration must still satisfy the three reflection/equality
    // equations.
    let solution = solved(
        &[[2.0, 3.0], [12.0, 6.0], [5.0, 0.0], [5.0, 10.0]],
        &[2.0, 4.0],
        &[
            Constraint::FixedPoint {
                point: 2,
                x: 5.0,
                y: 0.0,
            },
            Constraint::FixedPoint {
                point: 3,
                x: 5.0,
                y: 10.0,
            },
            Constraint::SymmetricRadials {
                c1: 0,
                c2: 1,
                r1: 0,
                r2: 1,
                a: 2,
                b: 3,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    let first = solution.points[0];
    let second = solution.points[1];
    close((first[0] + second[0]) * 0.5, 5.0);
    close(first[1], second[1]);
    close(solution.radii[0], solution.radii[1]);
    assert!(
        (second[0] - 12.0).abs() > 1e-3
            || (second[1] - 6.0).abs() > 1e-3
            || (solution.radii[1] - 4.0).abs() > 1e-3,
        "circle 2 must move or resize: {solution:?}"
    );
}

#[test]
fn fixed_center_and_axis_put_the_mirrored_circle_on_exact_mirror_coordinates() {
    let solution = solved(
        &[[2.0, 3.0], [12.0, 6.0], [5.0, 0.0], [5.0, 10.0]],
        &[2.0, 4.0],
        &[
            Constraint::FixedPoint {
                point: 0,
                x: 2.0,
                y: 3.0,
            },
            Constraint::FixedPoint {
                point: 2,
                x: 5.0,
                y: 0.0,
            },
            Constraint::FixedPoint {
                point: 3,
                x: 5.0,
                y: 10.0,
            },
            Constraint::Radius {
                radius: 0,
                value: 2.0,
            },
            Constraint::SymmetricRadials {
                c1: 0,
                c2: 1,
                r1: 0,
                r2: 1,
                a: 2,
                b: 3,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    // Mirror of (2, 3) about x = 5 is (8, 3); the second radius equals the
    // pinned first radius.
    close(solution.points[1][0], 8.0);
    close(solution.points[1][1], 3.0);
    close(solution.radii[0], 2.0);
    close(solution.radii[1], 2.0);
    // The pinned center and axis do not drift.
    close(solution.points[0][0], 2.0);
    close(solution.points[0][1], 3.0);
    close(solution.points[2][0], 5.0);
    close(solution.points[2][1], 0.0);
    close(solution.points[3][0], 5.0);
    close(solution.points[3][1], 10.0);
}

#[test]
fn symmetric_radials_use_the_supplied_radius_indices_about_a_horizontal_axis() {
    // Axis: y = 5, pinned at its endpoints. The first radial's radius lives at
    // index 1 and the second at index 0, proving the primitive reads
    // `r1`/`r2` rather than assuming the radii follow the center order.
    let solution = solved(
        &[[3.0, 2.0], [7.0, 8.0], [0.0, 5.0], [10.0, 5.0]],
        &[2.5, 1.5],
        &[
            Constraint::FixedPoint {
                point: 2,
                x: 0.0,
                y: 5.0,
            },
            Constraint::FixedPoint {
                point: 3,
                x: 10.0,
                y: 5.0,
            },
            Constraint::SymmetricRadials {
                c1: 0,
                c2: 1,
                r1: 1,
                r2: 0,
                a: 2,
                b: 3,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    let first = solution.points[0];
    let second = solution.points[1];
    // A horizontal axis: the centers share X and their Y midpoint is y = 5.
    close(first[0], second[0]);
    close((first[1] + second[1]) * 0.5, 5.0);
    close(solution.radii[0], solution.radii[1]);
}

#[test]
fn symmetric_radials_need_a_live_axis_and_valid_indices() {
    let error = solve_with_radii(
        &[[2.0, 3.0], [8.0, 3.0], [5.0, 5.0], [5.0, 5.0]],
        &[2.0, 2.0],
        &[Constraint::SymmetricRadials {
            c1: 0,
            c2: 1,
            r1: 0,
            r2: 1,
            a: 2,
            b: 3,
        }],
        SolveOptions::default(),
    )
    .expect_err("a zero-length axis has no reflection");
    assert_eq!(error, SolveError::Degenerate { a: 2, b: 3 });

    let error = solve_with_radii(
        &[[2.0, 3.0], [8.0, 3.0], [5.0, 0.0], [5.0, 10.0]],
        &[2.0],
        &[Constraint::SymmetricRadials {
            c1: 0,
            c2: 1,
            r1: 0,
            r2: 1,
            a: 2,
            b: 3,
        }],
        SolveOptions::default(),
    )
    .expect_err("a missing second radius variable is named");
    assert_eq!(
        error,
        SolveError::RadiusIndexOutOfRange { index: 1, radii: 1 }
    );

    let error = solve_with_radii(
        &[[2.0, 3.0], [8.0, 3.0], [5.0, 0.0], [5.0, 10.0]],
        &[2.0, 2.0],
        &[Constraint::SymmetricRadials {
            c1: 0,
            c2: 9,
            r1: 0,
            r2: 1,
            a: 2,
            b: 3,
        }],
        SolveOptions::default(),
    )
    .expect_err("a missing center point is named");
    assert_eq!(
        error,
        SolveError::IndexOutOfRange {
            index: 9,
            points: 4
        }
    );
}
