#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn line_start_grip_drag_is_one_change_one_undo_step_and_undoes_exactly() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(LINE, GripKind::Endpoint, 0, p3(7.0, 8.0, 9.0)),
    )
    .unwrap();

    // One entity update, in one transaction, with one undo entry.
    let changes = outcome.changes.as_ref().expect("a ChangeSet is published");
    assert_eq!(changes.changes.len(), 1, "exactly one entity update");
    assert_eq!(outcome.objects, vec![ObjectId(LINE)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    let (start, end) = endpoints_of(&app, LINE);
    assert_eq!(start, p3(7.0, 8.0, 9.0), "the dragged endpoint takes `to`");
    assert_eq!(end, LINE_END, "the other endpoint keeps its exact bits");

    // Undo restores the original handle exactly (same `f64` bits, not a
    // re-derived approximation).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (start, end) = endpoints_of(&app, LINE);
    assert_eq!(start.x.to_bits(), LINE_START.x.to_bits());
    assert_eq!(start.y.to_bits(), LINE_START.y.to_bits());
    assert_eq!(start.z.to_bits(), LINE_START.z.to_bits());
    assert_eq!(end, LINE_END);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn line_end_grip_drag_leaves_the_start_endpoint_bit_identical() {
    let (mut app, mut session) = grip_app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(LINE, GripKind::Endpoint, 1, p3(-1.0, 2.0, 3.0)),
    )
    .unwrap();
    assert_eq!(outcome.changes.as_ref().unwrap().changes.len(), 1);
    assert_eq!(undo_depth(&app), 1);

    let (start, end) = endpoints_of(&app, LINE);
    // Bit-identical, not approximately equal: the drag rule returns the stored
    // point instead of recomputing a pair.
    assert_eq!(start.x.to_bits(), LINE_START.x.to_bits());
    assert_eq!(start.y.to_bits(), LINE_START.y.to_bits());
    assert_eq!(start.z.to_bits(), LINE_START.z.to_bits());
    assert_eq!(end, p3(-1.0, 2.0, 3.0));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (start, end) = endpoints_of(&app, LINE);
    assert_eq!(start, LINE_START);
    assert_eq!(end.z.to_bits(), LINE_END.z.to_bits());
    assert_eq!(end, LINE_END);
}
#[test]
pub(crate) fn line_midpoint_grip_drag_translates_one_line_in_one_undo_step() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let (start, end) = endpoints_of(&app, LINE);
    let mid = midpoint_of(start, end);
    let to = p3(mid.x + 2.5, mid.y - 1.25, mid.z + 0.75);
    // The delta the model sees is `to - midpoint` in `f64`, so compute the
    // expectation the same way instead of assuming `(mid + d) - mid == d`.
    let delta = p3(to.x - mid.x, to.y - mid.y, to.z - mid.z);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(LINE, GripKind::Midpoint, 2, to),
    )
    .unwrap();

    // One entity update, in one transaction, with one undo entry — the whole line
    // moved, but it is still one handle drag.
    assert_eq!(
        outcome.changes.as_ref().expect("a ChangeSet").changes.len(),
        1
    );
    assert_eq!(outcome.objects, vec![ObjectId(LINE)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    // Both endpoints moved by the *same* delta, so the line stays parallel and
    // keeps its length.
    let (new_start, new_end) = endpoints_of(&app, LINE);
    assert_eq!(
        new_start,
        p3(start.x + delta.x, start.y + delta.y, start.z + delta.z)
    );
    assert_eq!(
        new_end,
        p3(end.x + delta.x, end.y + delta.y, end.z + delta.z)
    );
    // Same direction and length. The difference of two translated points is
    // not bit-exact (cancellation), so this is the one tolerance in the test.
    for (axis, (before, after)) in [
        ("x", (end.x - start.x, new_end.x - new_start.x)),
        ("y", (end.y - start.y, new_end.y - new_start.y)),
        ("z", (end.z - start.z, new_end.z - new_start.z)),
    ] {
        assert!(
            (after - before).abs() < 1e-12,
            "{axis} direction must be preserved: {after} vs {before}"
        );
        assert!(
            before.abs() > 1e-3,
            "the fixture is not degenerate on {axis}"
        );
    }

    // Undo restores both endpoints exactly (same `f64` bits).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (start_after, end_after) = endpoints_of(&app, LINE);
    assert_eq!(start_after, start);
    assert_eq!(end_after, end);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn circle_quadrant_grip_drag_sets_the_radius_in_one_undo_step() {
    let (mut app, mut session) = grip_app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(CIRCLE, GripKind::Quadrant, 0, p3(8.0, 0.0, 0.0)),
    )
    .unwrap();
    assert_eq!(outcome.changes.as_ref().unwrap().changes.len(), 1);
    assert_eq!(undo_depth(&app), 1);
    match geometry_of(&app, CIRCLE) {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert_eq!(center, p3(0.0, 0.0, 0.0), "the centre stays put");
            assert_eq!(radius, 8.0, "the quadrant drag sets the radius");
            assert_eq!(normal, p3(0.0, 0.0, 1.0), "the normal stays put");
        }
        other => panic!("expected a CIRCLE, got {other:?}"),
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    match geometry_of(&app, CIRCLE) {
        SemanticGeometry::Circle { radius, .. } => {
            assert_eq!(radius, 5.0, "undo restores the stored radius");
        }
        other => panic!("expected a CIRCLE, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn a_quadrant_drag_that_would_zero_the_radius_is_refused_without_a_write() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(CIRCLE, GripKind::Quadrant, 0, p3(0.0, 0.0, 0.0)),
    )
    .unwrap_err();
    refused(error, crate::grips::REASON_DEGENERATE_RADIUS, false);
    assert_untouched(&app, revision, 0);
    match geometry_of(&app, CIRCLE) {
        SemanticGeometry::Circle { radius, .. } => assert_eq!(radius, 5.0),
        other => panic!("expected a CIRCLE, got {other:?}"),
    }
}
#[test]
pub(crate) fn arc_endpoint_grip_drag_is_one_change_one_undo_step_and_undoes_exactly() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let before = geometry_of(&app, ARC);
    let (center, normal, radius, start, sweep) = arc_parts(&app, ARC);
    // The start handle sits at angle 0; drag it to the in-plane direction of
    // angle 0.5 (off the plane in z, which the endpoint rule ignores).
    let target = p3(radius * 0.5f64.cos(), radius * 0.5f64.sin(), 42.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(ARC, GripKind::Endpoint, 0, target),
    )
    .unwrap();

    // One entity update, in one transaction, with one undo entry.
    let changes = outcome.changes.as_ref().expect("a ChangeSet is published");
    assert_eq!(changes.changes.len(), 1, "exactly one entity update");
    assert_eq!(outcome.objects, vec![ObjectId(ARC)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    let (new_center, new_normal, new_radius, new_start, new_sweep) = arc_parts(&app, ARC);
    assert_eq!(new_center, center, "the centre is bit-identical");
    assert_eq!(new_normal, normal, "the normal is bit-identical");
    assert_eq!(
        new_radius.to_bits(),
        radius.to_bits(),
        "the radius is bit-identical"
    );
    assert!(
        (new_start - 0.5).abs() < 1e-12,
        "the dragged start angle follows the target, got {new_start}"
    );
    assert!(
        (new_sweep - (sweep - 0.5)).abs() < 1e-12,
        "the sweep is recomputed in the same direction, got {new_sweep}"
    );
    assert!(
        ((new_start + new_sweep) - (start + sweep)).abs() < 1e-12,
        "the opposite endpoint keeps its angle"
    );

    // Undo restores the original geometry exactly (the stored struct, not a
    // re-derived approximation).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, ARC), before, "undo restores the arc");
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn an_arc_endpoint_drag_that_collapses_the_arc_is_refused_before_any_write() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let before = geometry_of(&app, ARC);
    // Dragging the end handle onto the start's stored position is a full turn.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(ARC, GripKind::Endpoint, 1, p3(ARC_RADIUS, 0.0, 0.0)),
    )
    .unwrap_err();
    refused(error, crate::grips::REASON_DEGENERATE_ARC, false);
    assert_untouched(&app, revision, 0);
    assert_eq!(geometry_of(&app, ARC), before);
}
#[test]
pub(crate) fn polyline_vertex_grip_drag_is_one_change_one_undo_step_and_undoes_exactly() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let before = geometry_of(&app, POLYLINE);
    let (points, bulges, closed) = polyline_parts(&app, POLYLINE);
    // The target is lifted in z: a vertex drag keeps the vertex's own z.
    let target = p3(12.0, -3.0, 9.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(POLYLINE, GripKind::Vertex, 1, target),
    )
    .unwrap();

    let changes = outcome.changes.as_ref().expect("a ChangeSet is published");
    assert_eq!(changes.changes.len(), 1, "exactly one entity update");
    assert_eq!(outcome.objects, vec![ObjectId(POLYLINE)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    let (new_points, new_bulges, new_closed) = polyline_parts(&app, POLYLINE);
    assert_eq!(
        new_points.len(),
        points.len(),
        "no vertex is added or dropped"
    );
    assert_eq!(
        new_points[1],
        p3(target.x, target.y, points[1].z),
        "the dragged vertex takes x/y and keeps its own z"
    );
    for index in [0usize, 2] {
        assert_eq!(
            new_points[index], points[index],
            "vertex {index} is untouched"
        );
    }
    assert_eq!(new_bulges, bulges, "every stored bulge is preserved");
    assert_eq!(new_closed, closed, "the closed flag is untouched");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        geometry_of(&app, POLYLINE),
        before,
        "undo restores the polyline"
    );
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn spline_control_point_grip_drag_is_one_change_one_undo_step_and_undoes_exactly() {
    let (mut app, mut session) = grip_app();
    let revision = revision_of(&app);
    let before = geometry_of(&app, SPLINE);
    let target = p3(-2.5, 9.75, 0.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::GripStretch,
        drag(SPLINE, GripKind::ControlPoint, 2, target),
    )
    .unwrap();

    // One entity update, in one transaction, with one undo entry.
    let changes = outcome.changes.as_ref().expect("a ChangeSet is published");
    assert_eq!(changes.changes.len(), 1, "exactly one entity update");
    assert_eq!(outcome.objects, vec![ObjectId(SPLINE)]);
    assert_eq!(revision_of(&app), Revision(revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);

    // One definition point moved; `degree`/`knots`/`weights` are untouched, so the
    // stored NURBS is a different curve on the same parameterisation (no re-fit).
    match geometry_of(&app, SPLINE) {
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => {
            assert_eq!(degree, 3, "the degree is untouched");
            assert_eq!(
                knots,
                vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                "the knot vector is bit-identical"
            );
            assert_eq!(weights, vec![1.0; 4], "the weight vector is bit-identical");
            assert_eq!(control_points.len(), 4, "no control point is added");
            assert_eq!(control_points[2], target, "the dragged control point");
            assert_eq!(
                control_points[0],
                p3(0.0, 0.0, 1.0),
                "control point 0 is untouched"
            );
        }
        other => panic!("expected a SPLINE, got {other:?}"),
    }

    // Undo restores the original definition exactly (the stored NURBS struct).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        geometry_of(&app, SPLINE),
        before,
        "undo restores the spline"
    );
    assert_eq!(undo_depth(&app), 0);
}
