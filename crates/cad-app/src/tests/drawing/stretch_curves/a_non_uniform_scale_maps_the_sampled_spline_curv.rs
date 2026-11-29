#![allow(unused_imports, unused_macros)]
use super::*;

/// The anti-bug test for the affine-invariance claim: sample the **curve**, not
/// the control polygon. A NURBS is affinely invariant — the affine image of the
/// curve through the mapped control points with unchanged `degree`/`knots`/
/// `weights` — so every sampled parameter must land on the mapped sample. This
/// distinguishes "mapped control points" from "mapped curve": a reparameterisation,
/// a weight change, or a refit would leave the control points mapped (bit for bit)
/// while moving the sampled points.
#[test]
pub(crate) fn a_non_uniform_scale_maps_the_sampled_spline_curve_point_for_point() {
    // Explicit knots and non-unit weights, so the rational (not just polynomial)
    // form is covered: weight changes would show up as curve drift.
    let original = SemanticGeometry::Spline {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0],
        control_points: vec![
            point(0.0, 0.0),
            point(2.0, 4.0),
            point(4.0, 0.0),
            point(6.0, 4.0),
        ],
        weights: vec![1.0, 0.5, 2.0, 1.0],
        closed: false,
    };
    // Non-uniform scale + shear: no similarity check would allow this, and a
    // circle/arc/ellipse under it is refused — a spline must not be.
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = 3.0;
    matrix[1][1] = 0.5;
    matrix[0][1] = 2.0;
    let transform = Transform3 { matrix };
    let moved = cad_db::transform_geometry(&original, &transform).expect("spline scales");

    let curve_of = |geometry: &SemanticGeometry| {
        let SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } = geometry
        else {
            panic!("expected a spline, got {geometry:?}");
        };
        cad_geometry::NurbsCurve::new(
            *degree as usize,
            control_points.clone(),
            knots.clone(),
            weights.clone(),
        )
        .expect("a valid NURBS definition")
    };
    let before_curve = curve_of(&original);
    let after_curve = curve_of(&moved);
    let (t_min, t_max) = before_curve.domain();
    assert_eq!(before_curve.domain(), after_curve.domain(), "same knots");

    let mut worst: f64 = 0.0;
    let samples = 21;
    for index in 0..samples {
        let t = t_min + (t_max - t_min) * (index as f64) / ((samples - 1) as f64);
        let sampled = before_curve.evaluate(t);
        let expected = transform.apply_point(sampled);
        let actual = after_curve.evaluate(t);
        let error = (actual.x - expected.x)
            .abs()
            .max((actual.y - expected.y).abs())
            .max((actual.z - expected.z).abs());
        worst = worst.max(error);
        assert!(
            error < 1e-12,
            "t = {t}: curve sample {actual:?} != mapped sample {expected:?} (error {error:e})"
        );
    }
    assert!(
        worst < 1e-12,
        "every sampled point matches; worst deviation {worst:e}"
    );
}
#[test]
pub(crate) fn stretch_spline_window_with_no_control_point_moves_nothing_and_writes_nothing() {
    let original = spline_geometry();
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);
    // The window crosses the curve around x = 3 but contains no control point
    // (they sit at x = 0, 2, 4, 6): a control point is the addressable vertex, so
    // a curve-only crossing is explicitly unchanged rather than guessed.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(2.5, -1.0), point(3.5, 1.0)),
        point(0.0, 0.0),
        point(1.0, 2.0),
    )
    .unwrap();
    assert!(
        outcome.changes.is_none(),
        "no transaction when nothing moves"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(geometry_of(&app, 1), original);
    assert!(
        has_code(&outcome, "drawing.stretch.no_vertex"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_spline_with_an_unindexable_definition_is_refused_by_name() {
    // `weights` has one entry fewer than the control points: nothing can index
    // the definition together with its weights, so editing it would be a guess.
    // The import builder is permissive, so such an entity can exist in a drawing.
    let original = SemanticGeometry::Spline {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0],
        control_points: vec![
            point(0.0, 0.0),
            point(2.0, 0.0),
            point(4.0, 0.0),
            point(6.0, 0.0),
        ],
        weights: vec![1.0, 1.0, 1.0],
        closed: false,
    };
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(-0.5, -1.0), point(3.0, 1.0)),
        point(0.0, 0.0),
        point(1.0, 2.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(geometry_of(&app, 1), original, "nothing is written");
    assert!(
        has_code(&outcome, "drawing.stretch.spline_inconsistent"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_spline_and_line_in_one_window_are_one_transaction_and_one_undo() {
    // Command-level integration: a real crossing window with two per-vertex kinds.
    // The spline keeps its definition, the line stretches, and both land in one
    // transaction / one undo entry (one `update_entity` per changed entity).
    let spline = spline_geometry();
    let line = SemanticGeometry::Line {
        start: point(0.0, 5.0),
        end: point(6.0, 5.0),
    };
    let (mut app, mut session) = build(vec![ent(1, spline.clone(), 0), ent(2, line.clone(), 1)]);
    let before = revision(&app);
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(-0.5, -1.0), point(3.0, 6.0)),
        point(0.0, 0.0),
        point(1.0, 2.0),
    )
    .unwrap();
    let mut changed = outcome.objects.clone();
    changed.sort();
    assert_eq!(changed, vec![ObjectId(1), ObjectId(2)]);
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry");

    let (_, knots, control_points, _) = spline_of(&app, 1);
    assert_eq!(knots.len(), 7);
    assert_eq!(control_points[1], point(3.0, 2.0));
    assert_eq!(control_points[2], point(4.0, 0.0));
    let (start, end) = linear_of(&app, 2);
    assert_eq!(start, point(1.0, 7.0));
    assert_eq!(end, point(6.0, 5.0));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, 1), spline);
    assert_eq!(geometry_of(&app, 2), line);
    assert_eq!(undo_depth(&app), 0);
}

// ---------------------------------------------------------------------------
// ARC
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn stretch_arc_moves_only_the_in_window_start_point_on_the_same_circle() {
    let (mut app, mut session) = build(vec![ent(1, arc_geometry(std::f64::consts::FRAC_PI_2), 0)]);
    let before = revision(&app);
    // Contains the start point (8,5), not the end point (5,8). Moving the start
    // point to (9,6) puts it at angle `atan2(1, 4)` on the same circle.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(6.5, 4.5), point(9.5, 6.0)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    let (center, normal, radius, start, sweep) = arc_of(&app, 1);
    assert_eq!(center, point(5.0, 5.0), "the centre is bit-identical");
    assert_eq!(normal, p3(0.0, 0.0, 1.0), "the normal is bit-identical");
    assert_eq!(radius, 3.0, "the radius is bit-identical");
    assert_eq!(
        start,
        1.0f64.atan2(4.0),
        "the start angle is the moved direction"
    );
    let expected_sweep = std::f64::consts::FRAC_PI_2 - 1.0f64.atan2(4.0);
    assert!(
        (sweep - expected_sweep).abs() < 1e-12,
        "sweep {sweep} != {expected_sweep}"
    );
    assert!(sweep > 0.0, "the stored (positive) direction is preserved");
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);
    assert!(
        has_code(&outcome, "drawing.stretch"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_arc_moves_only_the_in_window_end_point_and_keeps_start_bit_identical() {
    let (mut app, mut session) = build(vec![ent(1, arc_geometry(std::f64::consts::FRAC_PI_2), 0)]);
    // Contains the end point (5,8), not the start point (8,5).
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(4.5, 6.5), point(5.5, 9.0)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    assert!(
        has_code(&outcome, "drawing.stretch"),
        "{:?}",
        outcome.diagnostics
    );
    let (center, normal, radius, start, sweep) = arc_of(&app, 1);
    assert_eq!(center, point(5.0, 5.0));
    assert_eq!(normal, p3(0.0, 0.0, 1.0));
    assert_eq!(radius, 3.0);
    assert_eq!(start, 0.0, "the out-of-window start angle is bit-identical");
    // The end point moved to (6,9): direction `atan2(4, 1)` from the centre.
    let expected_sweep = 4.0f64.atan2(1.0);
    assert!(
        (sweep - expected_sweep).abs() < 1e-12,
        "sweep {sweep} != {expected_sweep}"
    );
}
#[test]
pub(crate) fn stretch_arc_keeps_a_clockwise_arc_clockwise() {
    // `start = 0`, `sweep = -π/2`: the arc runs clockwise from the start point
    // (8,5) to the end point (5,2). The window contains only the end point.
    let (mut app, mut session) = build(vec![ent(1, arc_geometry(-std::f64::consts::FRAC_PI_2), 0)]);
    stretch(
        &mut app,
        &mut session,
        window(point(4.5, 1.0), point(5.5, 3.5)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    let (center, _, radius, start, sweep) = arc_of(&app, 1);
    assert_eq!(center, point(5.0, 5.0));
    assert_eq!(radius, 3.0);
    assert_eq!(start, 0.0, "the out-of-window start angle is bit-identical");
    // The end point (5,2) moved to (6,3): direction `atan2(-2, 1)` from the
    // centre, and the stored negative direction keeps the sign.
    let expected_sweep = (-2.0f64).atan2(1.0);
    assert!(sweep < 0.0, "the clockwise direction is preserved: {sweep}");
    assert!(
        (sweep - expected_sweep).abs() < 1e-12,
        "sweep {sweep} != {expected_sweep}"
    );
}
#[test]
pub(crate) fn stretch_arc_crossing_with_no_endpoint_inside_changes_nothing_with_diagnostic() {
    let original = arc_geometry(std::f64::consts::FRAC_PI_2);
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);
    // Crosses the middle of the arc (around (7.1, 7.1)); neither endpoint is in.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(6.8, 6.8), point(7.5, 7.5)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(geometry_of(&app, 1), original);
    assert!(
        has_code(&outcome, "drawing.stretch.no_vertex"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_arc_refuses_a_degenerate_recomputed_sweep_by_name() {
    let original = arc_geometry(std::f64::consts::FRAC_PI_2);
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);
    // The start point (8,5) is dragged exactly onto the end point (5,8): the
    // stored direction then runs a full turn, which is not a storable arc.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(6.5, 4.5), point(9.5, 6.0)),
        point(0.0, 0.0),
        point(-3.0, 3.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none(), "nothing is written");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(geometry_of(&app, 1), original, "the arc is bit-identical");
    assert!(
        has_code(&outcome, "drawing.stretch.arc_degenerate_sweep"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_arc_refuses_an_endpoint_with_no_in_plane_direction_by_name() {
    let original = arc_geometry(std::f64::consts::FRAC_PI_2);
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);
    // The start point (8,5) is dragged onto the centre (5,5): no in-plane
    // direction, so no endpoint angle exists.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(6.5, 4.5), point(9.5, 6.0)),
        point(0.0, 0.0),
        point(-3.0, 0.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none(), "nothing is written");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(geometry_of(&app, 1), original);
    assert!(
        has_code(&outcome, "drawing.stretch.arc_no_direction"),
        "{:?}",
        outcome.diagnostics
    );
}
#[test]
pub(crate) fn stretch_arc_with_a_purely_radial_drag_is_unchanged_by_name() {
    let original = arc_geometry(std::f64::consts::FRAC_PI_2);
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);
    // A purely radial drag of the start point (8,5) keeps its angle: an arc that
    // must stay on the same circle has nothing to move.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(6.5, 4.5), point(9.5, 6.0)),
        point(0.0, 0.0),
        point(1.0, 0.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none(), "nothing is written");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(geometry_of(&app, 1), original);
    assert!(
        has_code(&outcome, "drawing.stretch.arc_unchanged"),
        "{:?}",
        outcome.diagnostics
    );
}

// ---------------------------------------------------------------------------
// Regressions: the non-curve kinds keep their pre-existing behaviour
// ---------------------------------------------------------------------------
