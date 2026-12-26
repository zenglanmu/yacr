use crate::{Constraint, SolveOptions, SolveStatus};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

/// Signed distance of `center` from the infinite line `a -> b`: positive on
/// the left of the segment (the same convention as `Constraint::Tangent`).
fn signed_line_distance(points: &[[f64; 2]], a: usize, b: usize, center: usize) -> f64 {
    let ux = points[b][0] - points[a][0];
    let uy = points[b][1] - points[a][1];
    let length = ux.hypot(uy);
    (ux * (points[center][1] - points[a][1]) - uy * (points[center][0] - points[a][0])) / length
}

/// A line `(0,0)-(10,0)`, a circle centered at `(0, center_y)` with radius 2,
/// and a driving radius that keeps the radius variable at 2 so the only way to
/// satisfy the tangency is to move the line/center.
fn tangent_solve(center_y: f64, side: Option<f64>) -> crate::Solution {
    let solution = crate::solve_with_radii(
        &[[0.0, 0.0], [10.0, 0.0], [0.0, center_y]],
        &[2.0],
        &[
            Constraint::Tangent {
                a: 0,
                b: 1,
                center: 2,
                radius: 0,
                side,
            },
            Constraint::Radius {
                radius: 0,
                value: 2.0,
            },
        ],
        SolveOptions::default(),
    )
    .expect("tangent solve");
    assert!(
        matches!(
            solution.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ),
        "center_y {center_y}, side {side:?}: {solution:?}"
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    close(solution.radii[0], 2.0);
    solution
}

#[test]
fn tangent_stored_side_drives_the_placement_from_either_starting_side() {
    // A stored `+1` side always converges to `signed = +radius`, even when the
    // center starts on the opposite side of the line: the solver pulls the
    // geometry to the stored side instead of following the current side.
    for center_y in [10.0, -10.0] {
        let solution = tangent_solve(center_y, Some(1.0));
        let signed = signed_line_distance(&solution.points, 0, 1, 2);
        close(signed, 2.0);
        assert!(
            signed > 0.0,
            "the stored +side wins over the start side (center_y {center_y}): {signed}"
        );
    }

    // A stored `-1` side always converges to `signed = -radius`.
    for center_y in [10.0, -10.0] {
        let solution = tangent_solve(center_y, Some(-1.0));
        let signed = signed_line_distance(&solution.points, 0, 1, 2);
        close(signed, -2.0);
        assert!(
            signed < 0.0,
            "the stored -side wins over the start side (center_y {center_y}): {signed}"
        );
    }
}

#[test]
fn tangent_without_a_stored_side_keeps_the_current_side() {
    // Legacy rows carry no side: the solver derives it from the starting
    // geometry and keeps the center on that side, as before minor 90.
    for (center_y, expected) in [(10.0, 2.0), (-10.0, -2.0)] {
        let solution = tangent_solve(center_y, None);
        let signed = signed_line_distance(&solution.points, 0, 1, 2);
        close(signed, expected);
        assert!(
            signed.signum() == expected.signum(),
            "center_y {center_y}: the current side is kept: {signed}"
        );
    }
}
