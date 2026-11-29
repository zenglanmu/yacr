#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dragging_the_arc_start_endpoint_moves_only_its_angle() {
    // Centre/radius/normal are bit-identical; the start angle becomes the
    // in-plane direction of the target and the sweep is recomputed so the end
    // angle (the stored `start + sweep`) stays put.
    let center = p3(1.0, 2.0, 3.0);
    let normal = p3(0.0, 0.0, 1.0);
    let radius = 5.0;
    let (start, sweep) = (0.0, 1.5);
    let geometry = arc(center, normal, radius, start, sweep);
    let (old_start_grip, old_end_grip) = (
        grips_for_entity(&ent(32, geometry.clone()))[1].position,
        grips_for_entity(&ent(32, geometry.clone()))[2].position,
    );
    // A target off the arc's plane (z = 9): the angle rule ignores that offset.
    let target = p3(
        center.x + radius * 0.5f64.cos(),
        center.y + radius * 0.5f64.sin(),
        9.0,
    );

    let dragged = apply_grip(&geometry, &grip_id(32, GripKind::Endpoint, 0), target)
        .expect("an arc start endpoint drag is supported");
    match dragged {
        SemanticGeometry::Arc {
            center: new_center,
            normal: new_normal,
            radius: new_radius,
            start: new_start,
            sweep: new_sweep,
        } => {
            assert_bits_eq(new_center, center, "the centre stays put");
            assert_bits_eq(new_normal, normal, "the normal stays put");
            assert_eq!(
                new_radius.to_bits(),
                radius.to_bits(),
                "the radius stays put"
            );
            assert!(
                (new_start - 0.5).abs() < 1e-12,
                "the start angle follows the in-plane direction, got {new_start}"
            );
            assert!(
                (new_sweep - 1.0).abs() < 1e-12,
                "the sweep shrinks to end - new start, got {new_sweep}"
            );
            // The anchored endpoint keeps its angle, so it keeps its position.
            let anchored = p3(
                new_center.x + new_radius * (new_start + new_sweep).cos(),
                new_center.y + new_radius * (new_start + new_sweep).sin(),
                new_center.z,
            );
            for (axis, (a, e)) in [
                ("x", (anchored.x, old_end_grip.x)),
                ("y", (anchored.y, old_end_grip.y)),
                ("z", (anchored.z, old_end_grip.z)),
            ] {
                assert!(
                    (a - e).abs() < 1e-9,
                    "the opposite endpoint keeps its angle: {axis} {a} vs {e}"
                );
            }
            assert!(
                old_start_grip != target,
                "the fixture drags the handle somewhere else"
            );
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn dragging_the_arc_end_endpoint_keeps_the_start_angle() {
    let center = p3(-2.0, 0.5, 7.0);
    let normal = p3(0.0, 0.0, 1.0);
    let radius = 3.0;
    let (start, sweep) = (0.4, 1.1);
    let geometry = arc(center, normal, radius, start, sweep);
    let target = p3(
        center.x + radius * 2.5f64.cos(),
        center.y + radius * 2.5f64.sin(),
        0.0,
    );

    let dragged = apply_grip(&geometry, &grip_id(32, GripKind::Endpoint, 1), target)
        .expect("an arc end endpoint drag is supported");
    match dragged {
        SemanticGeometry::Arc {
            center: new_center,
            normal: new_normal,
            radius: new_radius,
            start: new_start,
            sweep: new_sweep,
        } => {
            assert_bits_eq(new_center, center, "the centre stays put");
            assert_bits_eq(new_normal, normal, "the normal stays put");
            assert_eq!(
                new_radius.to_bits(),
                radius.to_bits(),
                "the radius stays put"
            );
            assert_eq!(
                new_start.to_bits(),
                start.to_bits(),
                "the start angle is bit-identical"
            );
            assert!(
                (new_sweep - (2.5 - start)).abs() < 1e-12,
                "the sweep grows to the new end angle, got {new_sweep}"
            );
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn an_arc_endpoint_drag_keeps_the_stored_sweep_direction() {
    // A clockwise / reflected arc (negative sweep) must stay clockwise: dragging
    // the start past the end gives the small clockwise extent, never the positive
    // complement.
    let center = p3(0.0, 0.0, 0.0);
    let normal = p3(0.0, 0.0, 1.0);
    let radius = 4.0;
    let geometry = arc(center, normal, radius, 2.0, -1.0);
    let target = p3(radius * 1.5f64.cos(), radius * 1.5f64.sin(), 0.0);
    let dragged = apply_grip(&geometry, &grip_id(32, GripKind::Endpoint, 0), target)
        .expect("a clockwise arc start drag is supported");
    match dragged {
        SemanticGeometry::Arc { start, sweep, .. } => {
            assert!((start - 1.5).abs() < 1e-12, "the new start angle");
            assert!(
                sweep < 0.0,
                "the sweep must stay negative (same direction), got {sweep}"
            );
            assert!(
                (sweep + 0.5).abs() < 1e-12,
                "the clockwise extent, got {sweep}"
            );
        }
        other => panic!("expected an ARC, got {other:?}"),
    }

    // A counter-clockwise arc dragged "behind" its anchored end keeps the
    // positive direction: the extent is the complement, not a negative sweep.
    let geometry = arc(center, normal, radius, 0.0, 1.0);
    let target = p3(radius * 2.0f64.cos(), radius * 2.0f64.sin(), 0.0);
    let dragged = apply_grip(&geometry, &grip_id(32, GripKind::Endpoint, 0), target)
        .expect("a counter-clockwise arc start drag is supported");
    match dragged {
        SemanticGeometry::Arc { sweep, .. } => {
            assert!(sweep > 0.0, "the sweep must stay positive, got {sweep}");
            assert!(
                (sweep - (std::f64::consts::TAU - 1.0)).abs() < 1e-12,
                "the counter-clockwise extent of the complement, got {sweep}"
            );
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn an_arc_endpoint_drag_that_collapses_the_arc_is_refused_by_name() {
    let center = p3(0.0, 0.0, 0.0);
    let normal = p3(0.0, 0.0, 1.0);
    let radius = 5.0;
    let geometry = arc(center, normal, radius, 0.0, 1.0);
    let at = |angle: f64| p3(radius * angle.cos(), radius * angle.sin(), 0.0);

    // ~0: the start almost reaches the anchored end angle.
    let error = apply_grip(
        &geometry,
        &grip_id(32, GripKind::Endpoint, 0),
        at(1.0 - 1e-12),
    )
    .expect_err("a near-zero sweep is refused, never clamped");
    assert_reason(error, REASON_DEGENERATE_ARC);

    // ~2π: the start almost makes the whole circle.
    let error = apply_grip(
        &geometry,
        &grip_id(32, GripKind::Endpoint, 0),
        at(1.0 + 1e-12),
    )
    .expect_err("a near-2pi sweep is refused, never clamped");
    assert_reason(error, REASON_DEGENERATE_ARC);

    // Exactly the anchored angle: the extent is a full turn (or exactly zero).
    let error = apply_grip(&geometry, &grip_id(32, GripKind::Endpoint, 1), at(0.0))
        .expect_err("an end drag onto the start is a full turn");
    assert_reason(error, REASON_DEGENERATE_ARC);

    // No in-plane direction at all: the centre itself, and a point on the normal
    // through it.
    for target in [center, p3(0.0, 0.0, 12.0)] {
        let error = apply_grip(&geometry, &grip_id(32, GripKind::Endpoint, 0), target)
            .expect_err("a target without an in-plane direction is refused");
        assert_reason(error, REASON_DEGENERATE_ARC);
    }

    // Never clamped: a tiny but real extent is stored as computed.
    let dragged = apply_grip(
        &geometry,
        &grip_id(32, GripKind::Endpoint, 0),
        at(1.0 - 1e-6),
    )
    .expect("a tiny positive sweep is a real edit, not a degenerate one");
    match dragged {
        SemanticGeometry::Arc { sweep, .. } => assert!((sweep - 1e-6).abs() < 1e-12),
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn an_arc_endpoint_drag_with_no_geometric_effect_writes_nothing() {
    let center = p3(0.0, 0.0, 0.0);
    let normal = p3(0.0, 0.0, 1.0);
    let radius = 5.0;
    let geometry = arc(center, normal, radius, 0.0, 1.0);

    // Exactly at the handle.
    let error = apply_grip(
        &geometry,
        &grip_id(32, GripKind::Endpoint, 0),
        p3(radius, 0.0, 0.0),
    )
    .expect_err("a drag onto the handle is nothing to write");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);

    // Off the plane along the same in-plane ray: the angle rule ignores the
    // out-of-plane offset, so the stored start/sweep would be unchanged.
    let error = apply_grip(
        &geometry,
        &grip_id(32, GripKind::Endpoint, 0),
        p3(radius, 0.0, 3.0),
    )
    .expect_err("an off-plane target along the same ray writes nothing");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);
}
#[test]
pub(crate) fn arc_refuses_a_kind_or_index_it_has_no_handle_for() {
    let geometry = arc(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0, 0.0, 1.0);
    for (kind, index) in [
        (GripKind::Quadrant, 0u8),
        (GripKind::Midpoint, 2),
        (GripKind::Point, 0),
        (GripKind::Vertex, 0),
        (GripKind::ControlPoint, 0),
        (GripKind::Insertion, 0),
        (GripKind::Center, 1),
        (GripKind::Endpoint, 2),
        (GripKind::Endpoint, u8::MAX),
    ] {
        let error = apply_grip(&geometry, &grip_id(32, kind, index), p3(1.0, 1.0, 0.0))
            .expect_err("an ARC has no handle for this kind/index");
        assert_reason(error, REASON_STALE_HANDLE);
    }
}
#[test]
pub(crate) fn circle_refuses_a_kind_or_index_it_has_no_handle_for() {
    let geometry = circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0);
    for (kind, index) in [
        (GripKind::Endpoint, 0u8),
        (GripKind::Endpoint, 1),
        (GripKind::Midpoint, 2),
        (GripKind::Point, 0),
        (GripKind::ControlPoint, 0),
        (GripKind::Insertion, 0),
        (GripKind::Center, 1),
        (GripKind::Quadrant, 4),
        (GripKind::Quadrant, u8::MAX),
    ] {
        let error = apply_grip(&geometry, &grip_id(31, kind, index), p3(1.0, 1.0, 0.0))
            .expect_err("a CIRCLE has no handle for this kind/index");
        assert_reason(error, REASON_STALE_HANDLE);
    }
}
#[test]
pub(crate) fn a_curve_id_is_stale_even_when_the_target_is_the_handle() {
    // The handle identity is validated before the geometry rules, so an id of
    // the wrong kind never reaches the zero-displacement check.
    let geometry = arc(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0, 0.0, 1.0);
    let error = apply_grip(
        &geometry,
        &grip_id(32, GripKind::Center, 3),
        p3(0.0, 0.0, 0.0),
    )
    .expect_err("a center index above 0 is stale");
    assert_reason(error, REASON_STALE_HANDLE);
}
#[test]
pub(crate) fn a_non_finite_target_is_refused_before_the_radius_rule() {
    let geometry = circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0);
    for target in [
        p3(f64::NAN, 0.0, 0.0),
        p3(0.0, f64::INFINITY, 0.0),
        p3(0.0, 0.0, f64::NEG_INFINITY),
    ] {
        let error = apply_grip(&geometry, &grip_id(31, GripKind::Quadrant, 0), target)
            .expect_err("a non-finite target is refused");
        assert_reason(error, crate::grips::REASON_NON_FINITE_TARGET);
    }
}
#[test]
pub(crate) fn a_geometry_with_no_grip_model_still_names_its_class() {
    // `MULTILEADER` stays on the refusal list: no grip model at all. (`SPLINE` used
    // to be this fixture, then `INSERT`; both now have handles, the insert's pinned
    // in `tests::grips_insert`.)
    let error = apply_grip(
        &multi_leader(),
        &grip_id(33, GripKind::Center, 0),
        p3(1.0, 1.0, 0.0),
    )
    .expect_err("a MULTILEADER exposes no grip model");
    assert_reason(error.clone(), REASON_UNSUPPORTED_KIND);
    assert!(reason(error).contains("AcDbMultiLeader"));
}

// ---------------------------------------------------------------------------
// 4. Hit-testing the new handles (the tie-break with the centre)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn grip_hit_finds_the_circle_centre_and_quadrant() {
    let entity: DbEntity = ent(31, circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0));
    let hit = grip_hit([entity.clone()].iter(), p3(0.2, 0.1, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(31, GripKind::Center, 0));
    let hit = grip_hit([entity].iter(), p3(-0.2, 5.1, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(31, GripKind::Quadrant, 1));
}
#[test]
pub(crate) fn an_exact_tie_between_the_centre_and_a_quadrant_goes_to_the_centre() {
    // (2.5, 0) is 2.5 from the centre and 2.5 from quadrant 0 at (5, 0): the
    // centre is earlier in the list, so it wins — in both hit rules.
    let entity = ent(31, circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0));
    let query = p3(2.5, 0.0, 0.0);
    let hit = grip_hit([entity.clone()].iter(), query, 3.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(31, GripKind::Center, 0),
        "centre wins the tie"
    );
    let hit = grip_hit_planar([entity].iter(), query, 3.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(31, GripKind::Center, 0),
        "centre wins the tie"
    );
}
#[test]
pub(crate) fn a_quadrant_is_hit_in_the_plan_view_at_another_elevation() {
    // The circle lives at z = 5; the plan-view pointer resolves onto z = 0, so
    // only the plan-view rule can arm its quadrant (3D grip editing is NOT
    // IMPLEMENTED, the host keeps the handle's own z).
    let entity = ent(31, circle(p3(0.0, 0.0, 5.0), p3(0.0, 0.0, 1.0), 5.0));
    let plan = p3(0.0, 5.1, 0.0);
    assert!(grip_hit([entity.clone()].iter(), plan, 1.0).is_none());
    let hit = grip_hit_planar([entity].iter(), plan, 1.0).expect("the plan-view rule hits");
    assert_eq!(hit.id, grip_id(31, GripKind::Quadrant, 1));
    assert_bits_eq(
        hit.position,
        p3(0.0, 5.0, 5.0),
        "the position is the stored 3D handle, never a projection",
    );
}
#[test]
pub(crate) fn a_circle_with_a_non_finite_handle_is_skipped_by_both_hit_rules() {
    // A radius of `NaN` makes every quadrant position non-finite; the centre is
    // still a valid handle, so it must remain hittable while the quadrants are
    // not.
    let entity = ent(31, circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), f64::NAN));
    // The centre is 5 away, so only a corrupt quadrant could match: neither rule
    // reports one (a `NaN` distance/position is never a hit).
    assert!(grip_hit([entity.clone()].iter(), p3(5.0, 0.0, 0.0), 1.0).is_none());
    assert!(grip_hit_planar([entity.clone()].iter(), p3(5.0, 0.0, 0.0), 1.0).is_none());
    let hit = grip_hit_planar([entity].iter(), p3(0.1, 0.1, 0.0), 1.0).expect("the centre");
    assert_eq!(hit.id, grip_id(31, GripKind::Center, 0));
}
