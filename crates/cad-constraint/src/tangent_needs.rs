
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
            side: Some(1.0),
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
            side: Some(1.0),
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
                side: Some(side),
            }],
            SolveOptions::default(),
        )
        .expect_err("an invalid side is not a placement");
        assert_eq!(error, SolveError::InvalidTangentSide, "{side}");
    }
}

/// Reflection of `source` about the infinite line through `a` and `b`.
fn reflect_across_line(source: [f64; 2], a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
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

/// Signed distance of a point from the infinite line `a -> b`, positive on the
/// left (the `Tangent`/`SymmetricAboutLine` convention).
fn signed_point_distance(points: &[[f64; 2]], a: usize, b: usize, at: usize) -> f64 {
    let ux = points[b][0] - points[a][0];
    let uy = points[b][1] - points[a][1];
    (ux * (points[at][1] - points[a][1]) - uy * (points[at][0] - points[a][0])) / ux.hypot(uy)
}

#[test]
fn midpoint_puts_the_point_at_the_line_midpoint() {
    let solution = solved(
        &[[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
        &[Constraint::Midpoint {
            point: 2,
            a: 0,
            b: 1,
        }],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    close(
        solution.points[2][0],
        (solution.points[0][0] + solution.points[1][0]) * 0.5,
    );
    close(
        solution.points[2][1],
        (solution.points[0][1] + solution.points[1][1]) * 0.5,
    );
}

#[test]
fn midpoint_moves_only_the_point_when_the_line_is_pinned() {
    let solution = solved(
        &[[0.0, 0.0], [10.0, 0.0], [5.0, 5.0]],
        &[
            Constraint::Coordinate {
                point: 0,
                axis: 0,
                value: 0.0,
            },
            Constraint::Coordinate {
                point: 0,
                axis: 1,
                value: 0.0,
            },
            Constraint::Coordinate {
                point: 1,
                axis: 0,
                value: 10.0,
            },
            Constraint::Coordinate {
                point: 1,
                axis: 1,
                value: 0.0,
            },
            Constraint::Midpoint {
                point: 2,
                a: 0,
                b: 1,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    close(solution.points[2][0], 5.0);
    close(solution.points[2][1], 0.0);
    // The pinned endpoints do not drift.
    close(solution.points[0][0], 0.0);
    close(solution.points[0][1], 0.0);
    close(solution.points[1][0], 10.0);
    close(solution.points[1][1], 0.0);
}

#[test]
fn symmetric_about_a_horizontal_line_pairs_two_points() {
    let solution = solved(
        &[[0.0, 0.0], [10.0, 0.0], [2.0, 3.0], [8.0, 1.0]],
        &[Constraint::SymmetricAboutLine {
            p1: 2,
            p2: 3,
            a: 0,
            b: 1,
        }],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    // The midpoint sits on the axis...
    let mid = [
        (solution.points[2][0] + solution.points[3][0]) * 0.5,
        (solution.points[2][1] + solution.points[3][1]) * 0.5,
    ];
    let origin = solution.points[0];
    let u = [
        solution.points[1][0] - origin[0],
        solution.points[1][1] - origin[1],
    ];
    let length = u[0].hypot(u[1]);
    let u = [u[0] / length, u[1] / length];
    let off_line = u[0] * (mid[1] - origin[1]) - u[1] * (mid[0] - origin[0]);
    assert!(off_line.abs() < 1e-5, "midpoint off the axis: {off_line}");
    // ...and each point is the other's mirror image about the axis.
    let mirrored = reflect_across_line(solution.points[2], solution.points[0], solution.points[1]);
    close(mirrored[0], solution.points[3][0]);
    close(mirrored[1], solution.points[3][1]);
}

#[test]
fn symmetric_about_a_tilted_axis_pairs_two_points() {
    // Axis y = x through (0, 0) and (10, 10).
    let solution = solved(
        &[[0.0, 0.0], [10.0, 10.0], [1.0, 5.0], [9.0, 1.0]],
        &[Constraint::SymmetricAboutLine {
            p1: 2,
            p2: 3,
            a: 0,
            b: 1,
        }],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    let mirrored = reflect_across_line(solution.points[2], solution.points[0], solution.points[1]);
    close(mirrored[0], solution.points[3][0]);
    close(mirrored[1], solution.points[3][1]);
    // The pair stays equidistant from the axis.
    let d1 = signed_point_distance(&solution.points, 0, 1, 2);
    let d2 = signed_point_distance(&solution.points, 0, 1, 3);
    close(d1, -d2);
}

#[test]
fn midpoint_and_symmetry_mix_with_existing_constraints() {
    let solution = solved(
        &[[0.0, 0.0], [10.0, 0.0], [5.0, 5.0], [2.0, 3.0], [8.0, 1.0]],
        &[
            Constraint::Horizontal { a: 0, b: 1 },
            Constraint::Midpoint {
                point: 2,
                a: 0,
                b: 1,
            },
            Constraint::SymmetricAboutLine {
                p1: 3,
                p2: 4,
                a: 0,
                b: 1,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    // The horizontal line keeps both endpoints at the same height.
    close(solution.points[0][1], solution.points[1][1]);
    // The midpoint point lies on the line's midpoint.
    close(
        solution.points[2][0],
        (solution.points[0][0] + solution.points[1][0]) * 0.5,
    );
    close(
        solution.points[2][1],
        (solution.points[0][1] + solution.points[1][1]) * 0.5,
    );
    // The mirrored pair is symmetric about the horizontal line.
    let mirrored = reflect_across_line(solution.points[3], solution.points[0], solution.points[1]);
    close(mirrored[0], solution.points[4][0]);
    close(mirrored[1], solution.points[4][1]);
}

#[test]
fn symmetric_needs_a_live_axis() {
    let error = solve(
        &[[3.0, 4.0], [3.0, 4.0], [2.0, 3.0], [8.0, 1.0]],
        &[Constraint::SymmetricAboutLine {
            p1: 2,
            p2: 3,
            a: 0,
            b: 1,
        }],
        SolveOptions::default(),
    )
    .expect_err("a zero-length axis has no reflection");
    assert_eq!(error, SolveError::Degenerate { a: 0, b: 1 });
}

#[test]
fn fixed_point_pins_a_point_and_line_endpoints() {
    let solution = solved(
        &[[1.0, 1.0], [4.0, 3.0]],
        &[
            Constraint::FixedPoint {
                point: 0,
                x: 0.0,
                y: 0.0,
            },
            Constraint::FixedPoint {
                point: 1,
                x: 4.0,
                y: 3.0,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    close(solution.points[0][0], 0.0);
    close(solution.points[0][1], 0.0);
    close(solution.points[1][0], 4.0);
    close(solution.points[1][1], 3.0);
    assert_eq!(solution.degrees_of_freedom(), 0);
}

#[test]
fn a_fixed_line_conflicts_with_a_conflicting_direction() {
    let solution = solve(
        &[[0.0, 0.0], [4.0, 0.0]],
        &[
            Constraint::FixedPoint {
                point: 0,
                x: 0.0,
                y: 0.0,
            },
            Constraint::FixedPoint {
                point: 1,
                x: 4.0,
                y: 0.0,
            },
            Constraint::Vertical { a: 0, b: 1 },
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
fn fixed_point_mixes_with_midpoint() {
    let solution = solved(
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
            Constraint::Midpoint {
                point: 2,
                a: 0,
                b: 1,
            },
        ],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    // The pinned endpoints stay put while the midpoint point moves to the line.
    close(solution.points[0][0], 0.0);
    close(solution.points[0][1], 0.0);
    close(solution.points[1][0], 10.0);
    close(solution.points[1][1], 0.0);
    close(solution.points[2][0], 5.0);
    close(solution.points[2][1], 0.0);
}

#[test]
fn a_non_finite_fixed_point_target_is_refused() {
    for (x, y) in [(f64::NAN, 0.0), (0.0, f64::INFINITY)] {
        let error = solve(
            &[[0.0, 0.0]],
            &[Constraint::FixedPoint { point: 0, x, y }],
            SolveOptions::default(),
        )
        .expect_err("a non-finite target is not a placement");
        assert_eq!(error, SolveError::InvalidCoordinate);
    }
}

#[test]
fn a_point_on_line_projects_onto_the_infinite_line() {
    let solution = solved(
        &[[0.0, 0.0], [10.0, 0.0], [8.0, 3.0]],
        &[Constraint::PointOnLine {
            point: 2,
            a: 0,
            b: 1,
        }],
    );
    assert!(solution.residual < 1e-6, "{solution:?}");
    let a = solution.points[0];
    let b = solution.points[1];
    let p = solution.points[2];
    let ux = b[0] - a[0];
    let uy = b[1] - a[1];
    let length = ux.hypot(uy);
    let signed_distance = (ux * (p[1] - a[1]) - uy * (p[0] - a[0])) / length;
    close(signed_distance, 0.0);
    assert!(
        (p[1] - 3.0).abs() > 1e-3,
        "the point starts off the line and must move: {p:?}"
    );
}

#[test]
fn a_point_on_circle_converges_to_the_radius() {
    // Without any pinned point the projection may split the correction between
    // the point, the center and the radius; the invariant is |p - c| == r.
    let split = solve_with_radii(
        &[[10.0, 0.0], [0.0, 0.0]],
        &[5.0],
        &[Constraint::PointOnCircle {
            point: 0,
            center: 1,
            radius: 0,
        }],
        SolveOptions::default(),
    )
    .expect("the model is well formed");
    assert!(
        matches!(
            split.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ),
        "{split:?}"
    );
    assert!(split.residual < 1e-6, "{split:?}");
    close(
        (split.points[0][0] - split.points[1][0]).hypot(split.points[0][1] - split.points[1][1]),
        split.radii[0],
    );

    // With the center pinned the radius is the solver variable the correction
    // moves: |p - c| - r is solved by either the point or the radius moving.
    let pinned = solve_with_radii(
        &[[10.0, 0.0], [0.0, 0.0]],
        &[5.0],
        &[
            Constraint::FixedPoint {
                point: 1,
                x: 0.0,
                y: 0.0,
            },
            Constraint::PointOnCircle {
                point: 0,
                center: 1,
                radius: 0,
            },
        ],
        SolveOptions::default(),
    )
    .expect("the model is well formed");
    assert!(
        matches!(
            pinned.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ),
        "{pinned:?}"
    );
    assert!(pinned.residual < 1e-6, "{pinned:?}");
    close(
        (pinned.points[0][0] - pinned.points[1][0])
            .hypot(pinned.points[0][1] - pinned.points[1][1]),
        pinned.radii[0],
    );
    assert!(
        pinned.radii[0] > 0.0
            && ((pinned.radii[0] - 5.0).abs() > 1e-3 || (pinned.points[0][0] - 10.0).abs() > 1e-3),
        "the correction moves the radius and/or the point: {pinned:?}"
    );
}

#[test]
fn a_zero_radius_is_still_a_residual_not_an_error() {
    let solution = solve_with_radii(
        &[[3.0, 4.0], [0.0, 0.0]],
        &[0.0],
        &[
            Constraint::FixedPoint {
                point: 0,
                x: 3.0,
                y: 4.0,
            },
            Constraint::FixedPoint {
                point: 1,
                x: 0.0,
                y: 0.0,
            },
            Constraint::PointOnCircle {
                point: 0,
                center: 1,
                radius: 0,
            },
        ],
        SolveOptions::default(),
    )
    .expect("a non-positive radius is a residual, not a solve error");
    assert!(solution.residual < 1e-6, "{solution:?}");
    close(solution.radii[0], 5.0);
}

#[test]
fn point_on_line_refuses_a_degenerate_line() {
    let error = solve(
        &[[3.0, 4.0], [3.0, 4.0], [5.0, 0.0]],
        &[Constraint::PointOnLine {
            point: 2,
            a: 0,
            b: 1,
        }],
        SolveOptions::default(),
    )
    .expect_err("a zero-length line has no direction");
    assert_eq!(error, SolveError::Degenerate { a: 0, b: 1 });
}
