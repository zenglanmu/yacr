use crate::{solve, Constraint, SolveError, SolveOptions, SolveStatus};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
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

#[test]
fn horizontal_and_vertical_project_without_drift() {
    let horizontal = solved(
        &[[0.0, 0.0], [4.0, 3.0]],
        &[Constraint::Horizontal { a: 0, b: 1 }],
    );
    close(horizontal.points[0][1], horizontal.points[1][1]);
    close(horizontal.points[0][1], 1.5);
    close(horizontal.points[0][0], 0.0);
    close(horizontal.points[1][0], 4.0);

    let vertical = solved(
        &[[0.0, 0.0], [3.0, 4.0]],
        &[Constraint::Vertical { a: 0, b: 1 }],
    );
    close(vertical.points[0][0], vertical.points[1][0]);
    close(vertical.points[0][0], 1.5);
}

#[test]
fn coincident_meets_the_two_endpoints() {
    let solution = solved(
        &[[0.0, 0.0], [2.0, 0.0], [2.0, 3.0], [5.0, 3.0]],
        &[Constraint::Coincident { a: 1, b: 2 }],
    );
    close(solution.points[1][0], solution.points[2][0]);
    close(solution.points[1][1], solution.points[2][1]);
}

#[test]
fn parallel_perpendicular_and_equal_length_hold() {
    let parallel = solved(
        &[[0.0, 0.0], [2.0, 0.0], [0.0, 1.0], [2.0, 2.0]],
        &[Constraint::Parallel {
            a1: 0,
            b1: 1,
            a2: 2,
            b2: 3,
        }],
    );
    let d1 = [
        parallel.points[1][0] - parallel.points[0][0],
        parallel.points[1][1] - parallel.points[0][1],
    ];
    let d2 = [
        parallel.points[3][0] - parallel.points[2][0],
        parallel.points[3][1] - parallel.points[2][1],
    ];
    close(d1[0] * d2[1] - d1[1] * d2[0], 0.0);

    let perpendicular = solved(
        &[[0.0, 0.0], [2.0, 0.0], [0.0, 1.0], [1.0, 3.0]],
        &[Constraint::Perpendicular {
            a1: 0,
            b1: 1,
            a2: 2,
            b2: 3,
        }],
    );
    let d1 = [
        perpendicular.points[1][0] - perpendicular.points[0][0],
        perpendicular.points[1][1] - perpendicular.points[0][1],
    ];
    let d2 = [
        perpendicular.points[3][0] - perpendicular.points[2][0],
        perpendicular.points[3][1] - perpendicular.points[2][1],
    ];
    close(d1[0] * d2[0] + d1[1] * d2[1], 0.0);

    let equal = solved(
        &[[0.0, 0.0], [2.0, 0.0], [0.0, 1.0], [5.0, 1.0]],
        &[Constraint::EqualLength {
            a1: 0,
            b1: 1,
            a2: 2,
            b2: 3,
        }],
    );
    let left =
        (equal.points[1][0] - equal.points[0][0]).hypot(equal.points[1][1] - equal.points[0][1]);
    let right =
        (equal.points[3][0] - equal.points[2][0]).hypot(equal.points[3][1] - equal.points[2][1]);
    close(left, right);
}

#[test]
fn a_driving_distance_sets_the_length() {
    let solution = solved(
        &[[0.0, 0.0], [3.0, 4.0]],
        &[Constraint::Distance {
            a: 0,
            b: 1,
            value: 10.0,
        }],
    );
    let length = (solution.points[1][0] - solution.points[0][0])
        .hypot(solution.points[1][1] - solution.points[0][1]);
    close(length, 10.0);
}

#[test]
fn an_inconsistent_set_is_reported_as_conflict() {
    let solution = solve(
        &[[0.0, 0.0], [3.0, 4.0]],
        &[
            Constraint::Horizontal { a: 0, b: 1 },
            Constraint::Vertical { a: 0, b: 1 },
            Constraint::Distance {
                a: 0,
                b: 1,
                value: 5.0,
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
    assert!(solution.residual > 1e-6);
}

#[test]
fn under_constraint_reports_the_remaining_degrees_of_freedom() {
    let solution = solved(
        &[[0.0, 0.0], [4.0, 3.0]],
        &[Constraint::Horizontal { a: 0, b: 1 }],
    );
    assert_eq!(solution.variables, 4);
    assert_eq!(solution.rank, 1);
    assert_eq!(solution.degrees_of_freedom(), 3);
}

#[test]
fn bad_indices_and_zero_length_directions_are_refused() {
    let error = solve(
        &[[0.0, 0.0]],
        &[Constraint::Horizontal { a: 0, b: 2 }],
        SolveOptions::default(),
    )
    .unwrap_err();
    assert!(matches!(error, SolveError::IndexOutOfRange { .. }));

    let error = solve(
        &[[0.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
        &[Constraint::Parallel {
            a1: 0,
            b1: 1,
            a2: 2,
            b2: 3,
        }],
        SolveOptions::default(),
    )
    .unwrap_err();
    assert!(matches!(error, SolveError::Degenerate { .. }));

    let error = solve(
        &[[0.0, 0.0], [1.0, 0.0]],
        &[Constraint::Distance {
            a: 0,
            b: 1,
            value: -1.0,
        }],
        SolveOptions::default(),
    )
    .unwrap_err();
    assert_eq!(error, SolveError::InvalidDistance);
}

#[test]
fn a_driving_angle_sets_the_angle_between_two_segments() {
    let solution = solved(
        &[[0.0, 0.0], [2.0, 0.0], [0.0, 1.0], [1.0, 3.0]],
        &[Constraint::Angle {
            a1: 0,
            b1: 1,
            a2: 2,
            b2: 3,
            value: std::f64::consts::FRAC_PI_4,
        }],
    );
    let d1 = [
        solution.points[1][0] - solution.points[0][0],
        solution.points[1][1] - solution.points[0][1],
    ];
    let d2 = [
        solution.points[3][0] - solution.points[2][0],
        solution.points[3][1] - solution.points[2][1],
    ];
    let angle = (d1[0] * d2[1] - d1[1] * d2[0]).atan2(d1[0] * d2[0] + d1[1] * d2[1]);
    close(angle.abs(), std::f64::consts::FRAC_PI_4);
}

#[test]
fn a_non_positive_or_reflex_driving_angle_is_refused() {
    for value in [0.0, -0.5, std::f64::consts::PI, 4.0, f64::NAN] {
        let error = solve(
            &[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 2.0]],
            &[Constraint::Angle {
                a1: 0,
                b1: 1,
                a2: 2,
                b2: 3,
                value,
            }],
            SolveOptions::default(),
        )
        .expect_err("an invalid angle is not a model to project");
        assert_eq!(error, SolveError::InvalidAngle, "{value}");
    }
}

#[test]
fn a_driving_radius_and_diameter_set_the_radius_variable() {
    let solution = solve(
        &[[0.0, 0.0]],
        &[Constraint::Radius {
            radius: 0,
            value: 5.0,
        }],
        SolveOptions::default(),
    )
    .expect_err("radius variables need solve_with_radii");
    assert_eq!(
        solution,
        SolveError::RadiusIndexOutOfRange { index: 0, radii: 0 }
    );

    let radius = crate::solve_with_radii(
        &[[0.0, 0.0]],
        &[1.0],
        &[Constraint::Radius {
            radius: 0,
            value: 5.0,
        }],
        SolveOptions::default(),
    )
    .expect("radius solve");
    close(radius.radii[0], 5.0);
    assert_eq!(radius.variables, 3, "center x/y plus one radius variable");

    let diameter = crate::solve_with_radii(
        &[[0.0, 0.0]],
        &[1.0],
        &[Constraint::Diameter {
            radius: 0,
            value: 12.0,
        }],
        SolveOptions::default(),
    )
    .expect("diameter solve");
    close(diameter.radii[0], 6.0);
}

#[test]
fn a_non_positive_radius_or_diameter_is_refused() {
    for constraint in [
        Constraint::Radius {
            radius: 0,
            value: 0.0,
        },
        Constraint::Diameter {
            radius: 0,
            value: -2.0,
        },
    ] {
        let error = crate::solve_with_radii(
            &[[0.0, 0.0]],
            &[1.0],
            &[constraint],
            SolveOptions::default(),
        )
        .expect_err("invalid radius");
        assert_eq!(error, SolveError::InvalidRadius);
    }
}

#[test]
fn axis_distances_and_coordinates_drive_one_point() {
    let solution = solved(
        &[[1.0, 2.0], [7.0, 5.0]],
        &[
            Constraint::AxisDistance {
                a: 0,
                b: 1,
                axis: 0,
                value: 9.0,
            },
            Constraint::AxisDistance {
                a: 0,
                b: 1,
                axis: 1,
                value: 3.0,
            },
        ],
    );
    close(solution.points[1][0] - solution.points[0][0], 9.0);
    close(solution.points[1][1] - solution.points[0][1], 3.0);

    let coordinate = solved(
        &[[1.0, 2.0], [7.0, 5.0]],
        &[Constraint::Coordinate {
            point: 1,
            axis: 1,
            value: -4.0,
        }],
    );
    close(coordinate.points[1][1], -4.0);
}

#[test]
fn an_invalid_axis_or_non_finite_coordinate_is_refused() {
    for constraint in [
        Constraint::AxisDistance {
            a: 0,
            b: 1,
            axis: 2,
            value: 1.0,
        },
        Constraint::Coordinate {
            point: 0,
            axis: 0,
            value: f64::NAN,
        },
    ] {
        let error = solve(
            &[[0.0, 0.0], [1.0, 1.0]],
            &[constraint],
            SolveOptions::default(),
        )
        .expect_err("invalid coordinate constraint");
        assert_eq!(error, SolveError::InvalidCoordinate);
    }
}

/// Signed distance of `center` from the infinite line `a -> b`: positive on
/// the left of the segment (the same convention as `Constraint::Tangent`).
fn signed_line_distance(points: &[[f64; 2]], a: usize, b: usize, center: usize) -> f64 {
    let ux = points[b][0] - points[a][0];
    let uy = points[b][1] - points[a][1];
    let length = ux.hypot(uy);
    (ux * (points[center][1] - points[a][1]) - uy * (points[center][0] - points[a][0])) / length
}

#[test]
fn tangent_drives_the_center_to_one_radius_from_the_line() {
    let solution = crate::solve_with_radii(
        &[[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
        &[2.0],
        &[Constraint::Tangent {
            a: 0,
            b: 1,
            center: 2,
            radius: 0,
            side: 1.0,
        }],
        SolveOptions::default(),
    )
    .expect("tangent solve");
    assert!(
        matches!(
            solution.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ),
        "{solution:?}"
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    let signed = signed_line_distance(&solution.points, 0, 1, 2);
    close(signed, solution.radii[0]);
    assert!(signed > 0.0, "the +side placement is kept: {signed}");
}

#[test]
fn tangent_keeps_the_minus_side_when_the_center_is_below_the_line() {
    let solution = crate::solve_with_radii(
        &[[0.0, 0.0], [10.0, 0.0], [5.0, -4.0]],
        &[1.0],
        &[Constraint::Tangent {
            a: 0,
            b: 1,
            center: 2,
            radius: 0,
            side: -1.0,
        }],
        SolveOptions::default(),
    )
    .expect("tangent solve");
    assert!(
        matches!(
            solution.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ),
        "{solution:?}"
    );
    let signed = signed_line_distance(&solution.points, 0, 1, 2);
    close(signed, -solution.radii[0]);
    assert!(signed < 0.0, "the -side placement is kept: {signed}");
}

#[test]
fn tangent_converges_from_near_and_far_starts() {
    for (center_y, side) in [(2.1, 1.0), (100.0, 1.0), (-2.1, -1.0), (-100.0, -1.0)] {
        let solution = crate::solve_with_radii(
            &[[0.0, 0.0], [10.0, 0.0], [5.0, center_y]],
            &[2.0],
            &[Constraint::Tangent {
                a: 0,
                b: 1,
                center: 2,
                radius: 0,
                side,
            }],
            SolveOptions::default(),
        )
        .expect("tangent solve");
        assert!(
            matches!(
                solution.status,
                SolveStatus::Solved | SolveStatus::UnderConstrained
            ),
            "center_y {center_y}: {solution:?}"
        );
        let signed = signed_line_distance(&solution.points, 0, 1, 2);
        close(signed, side * solution.radii[0]);
    }
}

#[test]
fn tangent_needs_a_live_line_radius_and_side() {
    // A zero-length segment is a degenerate direction, like Parallel/Angle.
    let error = crate::solve_with_radii(
        &[[0.0, 0.0], [0.0, 0.0], [5.0, 5.0]],
        &[1.0],
        &[Constraint::Tangent {
            a: 0,
            b: 1,
            center: 2,
            radius: 0,
            side: 1.0,
        }],
        SolveOptions::default(),
    )
    .expect_err("a degenerate line has no signed distance");
    assert_eq!(error, SolveError::Degenerate { a: 0, b: 1 });

    // The circle radius must be a supplied radius variable.
    let error = solve(
        &[[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
        &[Constraint::Tangent {
            a: 0,
            b: 1,
            center: 2,
            radius: 0,
            side: 1.0,
        }],
        SolveOptions::default(),
    )
    .expect_err("no radius variable was supplied");
    assert_eq!(
        error,
        SolveError::RadiusIndexOutOfRange { index: 0, radii: 0 }
    );

    // The side is a closed choice, never a silently accepted scalar.
    for side in [0.0, 2.0, f64::NAN] {
        let error = crate::solve_with_radii(
            &[[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
            &[1.0],
            &[Constraint::Tangent {
                a: 0,
                b: 1,
                center: 2,
                radius: 0,
                side,
            }],
            SolveOptions::default(),
        )
        .expect_err("an invalid side is not a placement");
        assert_eq!(error, SolveError::InvalidTangentSide, "{side}");
    }
}
