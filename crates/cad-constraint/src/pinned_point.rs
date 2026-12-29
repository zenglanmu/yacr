
#[test]
fn a_pinned_point_off_the_line_conflicts_with_pierce() {
    let solution = solve(
        &[[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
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
            Constraint::FixedPoint {
                point: 2,
                x: 5.0,
                y: 5.0,
            },
            Constraint::PointOnLine {
                point: 2,
                a: 0,
                b: 1,
            },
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
