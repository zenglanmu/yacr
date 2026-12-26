//! Solver tests for two `Constraint::SymmetricAboutLine` pairs that mirror
//! two LINEs about a shared axis LINE.
//!
//! The application layer maps a `symmetric` row over three LINEs to two of
//! these primitives (start-to-start and end-to-end). No new solver variant is
//! involved; this file only pins that the existing reflection primitive works
//! for both pairs at once, that a fixed line/axis makes the mirrored line land
//! on the exact mirror points, and that a zero-length axis is still refused.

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

/// Reflection of `source` about the infinite line through `a` and `b`.
fn reflect(source: [f64; 2], a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let ux = b[0] - a[0];
    let uy = b[1] - a[1];
    let length = ux.hypot(uy);
    let u = [ux / length, uy / length];
    let wx = source[0] - a[0];
    let wy = source[1] - a[1];
    let along = wx * u[0] + wy * u[1];
    [
        a[0] + 2.0 * along * u[0] - wx,
        a[1] + 2.0 * along * u[1] - wy,
    ]
}

/// Points: 0/1 = line1 start/end, 2/3 = line2 start/end, 4/5 = axis start/end.
fn line_pair_constraints() -> [Constraint; 2] {
    [
        Constraint::SymmetricAboutLine {
            p1: 0,
            p2: 2,
            a: 4,
            b: 5,
        },
        Constraint::SymmetricAboutLine {
            p1: 1,
            p2: 3,
            a: 4,
            b: 5,
        },
    ]
}

#[test]
fn two_symmetric_pairs_solve_together_with_a_free_axis() {
    // Line1 is x=2 from y=4 to y=8, the axis is the vertical x=5, and line2
    // starts at x=12. All three lines are variables, so the least-norm
    // projection may move every endpoint; the solved configuration must still
    // be an exact reflection.
    let solution = solved(
        &[
            [2.0, 4.0],
            [2.0, 8.0],
            [12.0, 6.0],
            [12.0, 10.0],
            [5.0, 0.0],
            [5.0, 10.0],
        ],
        &line_pair_constraints(),
    );
    assert!(solution.residual < 1e-6, "{solution:?}");

    let axis_start = solution.points[4];
    let axis_end = solution.points[5];
    let mirrored_start = reflect(solution.points[0], axis_start, axis_end);
    let mirrored_end = reflect(solution.points[1], axis_start, axis_end);
    close(mirrored_start[0], solution.points[2][0]);
    close(mirrored_start[1], solution.points[2][1]);
    close(mirrored_end[0], solution.points[3][0]);
    close(mirrored_end[1], solution.points[3][1]);

    // The mirrored line really moved from its initial x=12 position.
    assert!(
        (solution.points[2][0] - 12.0).abs() > 1e-3
            || (solution.points[2][1] - 6.0).abs() > 1e-3
            || (solution.points[3][0] - 12.0).abs() > 1e-3
            || (solution.points[3][1] - 10.0).abs() > 1e-3,
        "line2 must move: {solution:?}"
    );
}

#[test]
fn fixed_line_and_axis_put_the_mirrored_line_on_exact_mirror_points() {
    let solution = solved(
        &[
            [2.0, 4.0],
            [2.0, 8.0],
            [12.0, 6.0],
            [12.0, 10.0],
            [5.0, 0.0],
            [5.0, 10.0],
        ],
        &[
            Constraint::FixedPoint {
                point: 0,
                x: 2.0,
                y: 4.0,
            },
            Constraint::FixedPoint {
                point: 1,
                x: 2.0,
                y: 8.0,
            },
            Constraint::FixedPoint {
                point: 4,
                x: 5.0,
                y: 0.0,
            },
            Constraint::FixedPoint {
                point: 5,
                x: 5.0,
                y: 10.0,
            },
            Constraint::SymmetricAboutLine {
                p1: 0,
                p2: 2,
                a: 4,
                b: 5,
            },
            Constraint::SymmetricAboutLine {
                p1: 1,
                p2: 3,
                a: 4,
                b: 5,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    close(solution.points[2][0], 8.0);
    close(solution.points[2][1], 4.0);
    close(solution.points[3][0], 8.0);
    close(solution.points[3][1], 8.0);
    // The pinned line and axis do not drift.
    close(solution.points[0][0], 2.0);
    close(solution.points[0][1], 4.0);
    close(solution.points[1][0], 2.0);
    close(solution.points[1][1], 8.0);
    close(solution.points[4][0], 5.0);
    close(solution.points[4][1], 0.0);
    close(solution.points[5][0], 5.0);
    close(solution.points[5][1], 10.0);
}

#[test]
fn symmetric_lines_need_a_live_axis() {
    let error = solve(
        &[
            [2.0, 4.0],
            [2.0, 8.0],
            [8.0, 4.0],
            [8.0, 8.0],
            [5.0, 5.0],
            [5.0, 5.0],
        ],
        &line_pair_constraints(),
        SolveOptions::default(),
    )
    .expect_err("a zero-length axis has no reflection");
    assert_eq!(error, SolveError::Degenerate { a: 4, b: 5 });
}
