//! Solver tests for `Constraint::PointOnArc` (PIERCE on a POINT and an ARC).
//!
//! The ARC's `start`/`sweep` are constants supplied by the caller (radians in
//! the model XY, sine-up convention); the center and radius are solver
//! variables. The two residuals are `p - q`, where `q` is the nearest point of
//! the arc segment (radial projection when the point's angle lies inside the
//! signed sweep, otherwise the nearer arc endpoint). The tests pin the center
//! with `FixedPoint` and the radius with `Radius` when they assert an exact
//! projected point.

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

fn wrap(angle: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut delta = angle % tau;
    if delta < 0.0 {
        delta += tau;
    }
    delta
}

/// The same nearest-point rule the solver's `PointOnArc` residual uses.
fn nearest_on_arc(
    point: [f64; 2],
    center: [f64; 2],
    radius: f64,
    start: f64,
    sweep: f64,
) -> [f64; 2] {
    let v = [point[0] - center[0], point[1] - center[1]];
    let dist = v[0].hypot(v[1]);
    if dist <= 1e-12 {
        let mid = start + sweep * 0.5;
        return [
            center[0] + radius * mid.cos(),
            center[1] + radius * mid.sin(),
        ];
    }
    let phi = v[1].atan2(v[0]);
    let inside = if sweep >= 0.0 {
        wrap(phi - start) <= sweep
    } else {
        wrap(start - phi) <= -sweep
    };
    if inside {
        return [
            center[0] + radius * v[0] / dist,
            center[1] + radius * v[1] / dist,
        ];
    }
    let end = start + sweep;
    let e0 = [
        center[0] + radius * start.cos(),
        center[1] + radius * start.sin(),
    ];
    let e1 = [
        center[0] + radius * end.cos(),
        center[1] + radius * end.sin(),
    ];
    let d0 = (point[0] - e0[0]).hypot(point[1] - e0[1]);
    let d1 = (point[0] - e1[0]).hypot(point[1] - e1[1]);
    if d0 <= d1 {
        e0
    } else {
        e1
    }
}

#[test]
fn point_on_arc_projects_inside_the_sweep_radially() {
    // Upper semicircle: center (0, 0), r = 5, start 0, sweep pi. The point
    // (8, 4) has angle atan2(4, 8) ~= 26.6 degrees, inside [0, pi], so it
    // stays on that ray and moves radially to radius 5.
    let mut constraints = pinned_arc([0.0, 0.0], 5.0);
    constraints.push(Constraint::PointOnArc {
        point: 1,
        center: 0,
        radius: 0,
        start: 0.0,
        sweep: std::f64::consts::PI,
    });
    let solution = solved(&[[0.0, 0.0], [8.0, 4.0]], &[5.0], &constraints);
    let at = solution.points[1];
    let center = solution.points[0];
    close(center[0], 0.0);
    close(center[1], 0.0);
    close((at[0] - center[0]).hypot(at[1] - center[1]), 5.0);
    let angle = (at[1] - center[1]).atan2(at[0] - center[0]);
    assert!(
        (0.0..=std::f64::consts::PI + 1e-9).contains(&angle),
        "the projected point stays inside the upper half: {angle}"
    );
    let scale = 5.0 / 80.0f64.sqrt();
    close(at[0], 8.0 * scale);
    close(at[1], 4.0 * scale);
}

#[test]
fn point_on_arc_outside_the_sweep_lands_on_the_nearest_endpoint() {
    // Upper semicircle endpoints are (5, 0) and (-5, 0). The point (-8, -4)
    // sits at ~206.6 degrees, outside [0, pi]; it is 5 units from (-5, 0)
    // and ~13.6 units from (5, 0), so it clamps to (-5, 0). The old
    // supporting-circle semantics would have left it on the circle at
    // (-4.472, -2.236) instead of at an endpoint.
    let mut constraints = pinned_arc([0.0, 0.0], 5.0);
    constraints.push(Constraint::PointOnArc {
        point: 1,
        center: 0,
        radius: 0,
        start: 0.0,
        sweep: std::f64::consts::PI,
    });
    let solution = solved(&[[0.0, 0.0], [-8.0, -4.0]], &[5.0], &constraints);
    close(solution.points[1][0], -5.0);
    close(solution.points[1][1], 0.0);
}

#[test]
fn point_on_arc_reverse_sweep_mirrors_the_half_arc() {
    // start = pi, sweep = -pi sweeps clockwise from (-5, 0) through (0, 5)
    // to (5, 0): with the sine-up model-XY convention that is still the upper
    // half (the true lower half is start = pi, sweep = +pi), but the angle
    // membership is tested in the opposite direction.
    let mut constraints = pinned_arc([0.0, 0.0], 5.0);
    constraints.push(Constraint::PointOnArc {
        point: 1,
        center: 0,
        radius: 0,
        start: std::f64::consts::PI,
        sweep: -std::f64::consts::PI,
    });
    // (-8, 4) is at ~153.4 degrees, inside the clockwise sweep: radial
    // projection to (-4.472, 2.236).
    let solution = solved(&[[0.0, 0.0], [-8.0, 4.0]], &[5.0], &constraints);
    let scale = 5.0 / 80.0f64.sqrt();
    close(solution.points[1][0], -8.0 * scale);
    close(solution.points[1][1], 4.0 * scale);
    // (8, -4) is at ~-26.6 degrees, outside the sweep: nearest endpoint
    // (5, 0), not the supporting-circle point (4.472, -2.236).
    let solution = solved(&[[0.0, 0.0], [8.0, -4.0]], &[5.0], &constraints);
    close(solution.points[1][0], 5.0);
    close(solution.points[1][1], 0.0);
}

#[test]
fn point_on_arc_full_turn_matches_point_on_circle() {
    // A sweep of 2*pi contains every angle, so the arc behaves like its
    // supporting circle: the point (0, -8) projects radially to (0, -5)
    // regardless of where the stored start angle is.
    let start = 0.7;
    let mut arc_constraints = pinned_arc([0.0, 0.0], 5.0);
    arc_constraints.push(Constraint::PointOnArc {
        point: 1,
        center: 0,
        radius: 0,
        start,
        sweep: std::f64::consts::TAU,
    });
    let arc_solution = solved(&[[0.0, 0.0], [0.0, -8.0]], &[5.0], &arc_constraints);
    close(arc_solution.points[1][0], 0.0);
    close(arc_solution.points[1][1], -5.0);

    let mut circle_constraints = pinned_arc([0.0, 0.0], 5.0);
    circle_constraints.push(Constraint::PointOnCircle {
        point: 1,
        center: 0,
        radius: 0,
    });
    let circle_solution = solved(&[[0.0, 0.0], [0.0, -8.0]], &[5.0], &circle_constraints);
    close(arc_solution.points[1][0], circle_solution.points[1][0]);
    close(arc_solution.points[1][1], circle_solution.points[1][1]);
}

#[test]
fn point_inside_arc_projects_out_onto_the_segment() {
    // The point (2, 2) is inside the upper semicircle at 45 degrees. Its
    // angle is in range, so the residual pushes it radially OUT to radius 5
    // at (5/sqrt(2), 5/sqrt(2)).
    let mut constraints = pinned_arc([0.0, 0.0], 5.0);
    constraints.push(Constraint::PointOnArc {
        point: 1,
        center: 0,
        radius: 0,
        start: 0.0,
        sweep: std::f64::consts::PI,
    });
    let solution = solved(&[[0.0, 0.0], [2.0, 2.0]], &[5.0], &constraints);
    let at = solution.points[1];
    let scale = 5.0 * std::f64::consts::FRAC_1_SQRT_2;
    close(at[0], scale);
    close(at[1], scale);
    close(at[0].hypot(at[1]), 5.0);
}

#[test]
fn point_on_arc_with_free_center_and_radius_reaches_zero_residual() {
    // Nothing is pinned: the solver may move the POINT, the arc center and
    // the radius. The residual reaches zero exactly when the point equals the
    // nearest arc point computed with the solved center/radius.
    let start = 0.0;
    let sweep = std::f64::consts::PI;
    let solution = solved(
        &[[0.0, 0.0], [8.0, 4.0]],
        &[5.0],
        &[Constraint::PointOnArc {
            point: 1,
            center: 0,
            radius: 0,
            start,
            sweep,
        }],
    );
    let nearest = nearest_on_arc(
        solution.points[1],
        solution.points[0],
        solution.radii[0],
        start,
        sweep,
    );
    close(solution.points[1][0], nearest[0]);
    close(solution.points[1][1], nearest[1]);
}

#[test]
fn point_on_arc_rejects_non_finite_angles_and_radius() {
    for (start, sweep) in [
        (f64::NAN, std::f64::consts::PI),
        (0.0, f64::INFINITY),
        (0.0, f64::NEG_INFINITY),
    ] {
        let mut constraints = pinned_arc([0.0, 0.0], 5.0);
        constraints.push(Constraint::PointOnArc {
            point: 1,
            center: 0,
            radius: 0,
            start,
            sweep,
        });
        let error = solve_with_radii(
            &[[0.0, 0.0], [8.0, 4.0]],
            &[5.0],
            &constraints,
            SolveOptions::default(),
        )
        .expect_err("a non-finite arc angle is refused");
        assert_eq!(error, SolveError::InvalidArc);
    }
    let mut constraints = pinned_arc([0.0, 0.0], 5.0);
    constraints.push(Constraint::PointOnArc {
        point: 1,
        center: 0,
        radius: 0,
        start: 0.0,
        sweep: std::f64::consts::PI,
    });
    let error = solve_with_radii(
        &[[0.0, 0.0], [8.0, 4.0]],
        &[f64::NAN],
        &constraints,
        SolveOptions::default(),
    )
    .expect_err("a non-finite arc radius is refused");
    assert_eq!(error, SolveError::InvalidArc);
}
