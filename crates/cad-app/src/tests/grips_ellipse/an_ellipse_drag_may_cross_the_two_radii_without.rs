#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_ellipse_drag_may_cross_the_two_radii_without_being_clamped() {
    // The domain model has no `minor <= major` invariant (`cad-db` only requires a
    // positive finite ratio, and the renderer draws `|major| * |ratio|`), so this
    // is neither refused nor re-normalised: the stored roles simply swap visually.
    let geometry = flat();
    // Minor handle dragged far out: ratio 3 (> 1), major axis untouched.
    let dragged = apply_grip(
        &geometry,
        &grip_id(51, GripKind::Quadrant, 1),
        p3(15.0, 0.0, 0.0),
    )
    .expect("a ratio above 1 is representable");
    let (_, _, major_axis, ratio, ..) = parts(&dragged);
    assert_bits_eq(major_axis, p3(5.0, 0.0, 0.0), "the major axis is untouched");
    close(ratio, 3.0, "ratio = 15 / 5");

    // Major handle dragged inside the stored minor radius: ratio 2.5 / 1 = 2.5.
    let dragged = apply_grip(
        &geometry,
        &grip_id(51, GripKind::Quadrant, 0),
        p3(1.0, 0.0, 0.0),
    )
    .expect("shrinking the major radius below the minor one is representable");
    let (_, _, major_axis, ratio, ..) = parts(&dragged);
    close(
        len3(major_axis),
        1.0,
        "the major radius is the in-plane distance",
    );
    close(ratio, 2.5, "the minor radius 2.5 over the new major 1");
}

// ---------------------------------------------------------------------------
// 4. Refusals
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_quadrant_drag_that_would_zero_a_radius_is_refused_by_name() {
    let geometry = flat();
    for index in 0..=3u8 {
        // The centre itself: in-plane distance 0.
        let error = apply_grip(
            &geometry,
            &grip_id(51, GripKind::Quadrant, index),
            p3(0.0, 0.0, 0.0),
        )
        .expect_err("a zero radius is refused, never clamped");
        assert_reason(error, REASON_DEGENERATE_RADIUS);
    }
    // Purely along the normal through the centre: also 0 in the plane.
    let error = apply_grip(
        &geometry,
        &grip_id(51, GripKind::Quadrant, 0),
        p3(0.0, 0.0, 7.0),
    )
    .expect_err("an off-plane target over the centre is a zero radius");
    assert_reason(error, REASON_DEGENERATE_RADIUS);

    // Never clamped: a tiny but non-zero radius is stored exactly as computed.
    let dragged = apply_grip(
        &geometry,
        &grip_id(51, GripKind::Quadrant, 1),
        p3(1e-9, 0.0, 0.0),
    )
    .expect("a tiny positive radius is a real edit, not a degenerate one");
    let (_, _, major_axis, ratio, ..) = parts(&dragged);
    assert_bits_eq(major_axis, p3(5.0, 0.0, 0.0), "the major axis is untouched");
    close(ratio, 1e-9 / 5.0, "stored exactly, with no minimum ratio");
}
#[test]
pub(crate) fn a_quadrant_drag_on_a_geometry_with_no_derivable_frame_is_refused_by_name() {
    // A zero-length major axis: no plane frame, so no quadrant handle exists
    // (the entity exposes the centre only) and the drag is refused by name.
    let broken = ellipse(
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(0.0, 0.0, 0.0),
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    assert_eq!(
        grips_for_entity(&ent(53, broken.clone())).len(),
        1,
        "a frame-less ellipse exposes the centre grip only"
    );
    let error = apply_grip(
        &broken,
        &grip_id(53, GripKind::Quadrant, 0),
        p3(4.0, 0.0, 0.0),
    )
    .expect_err("no in-plane radius can be derived");
    assert_reason(error, REASON_DEGENERATE_RADIUS);

    // A normal parallel to the major axis: same story.
    let parallel = ellipse(
        p3(0.0, 0.0, 0.0),
        p3(1.0, 0.0, 0.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.0,
        std::f64::consts::TAU,
    );
    assert_eq!(grips_for_entity(&ent(54, parallel.clone())).len(), 1);
    let error = apply_grip(
        &parallel,
        &grip_id(54, GripKind::Quadrant, 1),
        p3(0.0, 4.0, 0.0),
    )
    .expect_err("the normal is parallel to the major axis");
    assert_reason(error, REASON_DEGENERATE_RADIUS);
}
#[test]
pub(crate) fn a_quadrant_drag_that_would_not_change_a_radius_writes_nothing() {
    let geometry = flat();
    // Exactly at the major handle.
    let error = apply_grip(
        &geometry,
        &grip_id(51, GripKind::Quadrant, 0),
        p3(5.0, 0.0, 0.0),
    )
    .expect_err("a drag onto the handle is nothing to write");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);

    // Off the plane at the stored major radius: the radius rule ignores the
    // out-of-plane offset, so this is equally a no-op.
    let error = apply_grip(
        &geometry,
        &grip_id(51, GripKind::Quadrant, 0),
        p3(5.0, 0.0, 3.0),
    )
    .expect_err("an off-plane target at the stored radius writes nothing");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);

    // Exactly at the minor handle, and at any point of the same in-plane radius.
    for target in [p3(0.0, 2.5, 0.0), p3(1.5, 2.0, 0.0), p3(0.0, 2.5, 4.0)] {
        let error = apply_grip(&geometry, &grip_id(51, GripKind::Quadrant, 1), target)
            .expect_err("the minor radius would stay 2.5");
        assert_reason(error, REASON_ZERO_DISPLACEMENT);
    }
}
#[test]
pub(crate) fn ellipse_refuses_a_kind_or_index_it_has_no_handle_for() {
    let geometry = flat();
    for (kind, index) in [
        (GripKind::Endpoint, 0u8),
        (GripKind::Endpoint, 1),
        (GripKind::Midpoint, 2),
        (GripKind::Vertex, 0),
        (GripKind::ControlPoint, 0),
        (GripKind::Insertion, 0),
        (GripKind::Point, 0),
        (GripKind::Center, 1),
        (GripKind::Quadrant, 4),
        (GripKind::Quadrant, u8::MAX),
    ] {
        let error = apply_grip(&geometry, &grip_id(51, kind, index), p3(1.0, 1.0, 0.0))
            .expect_err("an ELLIPSE has no handle for this kind/index");
        assert_reason(error, REASON_STALE_HANDLE);
    }
}
#[test]
pub(crate) fn an_ellipse_id_is_stale_even_when_the_target_is_the_handle() {
    // Handle identity is validated before the geometry rules, so a wrong kind
    // never reaches the zero-displacement check.
    let geometry = flat();
    let error = apply_grip(
        &geometry,
        &grip_id(51, GripKind::Center, 3),
        p3(0.0, 0.0, 0.0),
    )
    .expect_err("a centre index above 0 is stale");
    assert_reason(error, REASON_STALE_HANDLE);
}
#[test]
pub(crate) fn a_non_finite_target_is_refused_before_the_radius_rule() {
    let geometry = flat();
    for target in [
        p3(f64::NAN, 0.0, 0.0),
        p3(0.0, f64::INFINITY, 0.0),
        p3(0.0, 0.0, f64::NEG_INFINITY),
    ] {
        let error = apply_grip(&geometry, &grip_id(51, GripKind::Quadrant, 0), target)
            .expect_err("a non-finite target is refused");
        assert_reason(error, REASON_NON_FINITE_TARGET);
        let error = apply_grip(&geometry, &grip_id(51, GripKind::Center, 0), target)
            .expect_err("a non-finite centre target is refused");
        assert_reason(error, REASON_NON_FINITE_TARGET);
    }
}

// ---------------------------------------------------------------------------
// 5. Partial ellipses (elliptical arcs): centre grip only
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_partial_ellipse_exposes_the_centre_grip_only() {
    // The same frame, but a stored parameter range that is not a full turn.
    let partial = ellipse(
        p3(1.0, 2.0, 3.0),
        p3(0.0, 0.0, 1.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.25,
        1.5,
    );
    let grips = grips_for_entity(&ent(55, partial.clone()));
    assert_eq!(
        grips.len(),
        1,
        "a partial ellipse exposes the centre grip only"
    );
    assert_eq!(grips[0].id, grip_id(55, GripKind::Center, 0));
    assert_bits_eq(grips[0].position, p3(1.0, 2.0, 3.0), "the stored centre");

    // A stored range one ulp short of a full turn is still partial; the slack is
    // the same one the tessellator uses to call a sweep "full".
    let just_short = ellipse(
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.0,
        std::f64::consts::TAU - 1e-6,
    );
    assert_eq!(
        grips_for_entity(&ent(56, just_short)).len(),
        1,
        "a range that is not a full turn is a partial ellipse"
    );
    // Within the shared slack it is a full ellipse: same handle set as the curve
    // the renderer draws.
    let nearly_full = ellipse(
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.0,
        std::f64::consts::TAU - 1e-12,
    );
    assert_eq!(
        grips_for_entity(&ent(57, nearly_full)).len(),
        5,
        "a sweep within the shared 1e-9 slack is a full ellipse"
    );
    // A negative (clockwise) full turn is full too.
    let clockwise = ellipse(
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.0,
        -std::f64::consts::TAU,
    );
    assert_eq!(grips_for_entity(&ent(58, clockwise)).len(), 5);
}
#[test]
pub(crate) fn a_partial_ellipse_refuses_quadrant_drags_by_name() {
    let partial = ellipse(
        p3(1.0, 2.0, 3.0),
        p3(0.0, 0.0, 1.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.25,
        1.5,
    );
    for index in 0..=3u8 {
        let error = apply_grip(
            &partial,
            &grip_id(55, GripKind::Quadrant, index),
            p3(9.0, 0.0, 0.0),
        )
        .expect_err("a partial ellipse exposes no quadrant handle");
        assert_reason(error, REASON_PARTIAL_ELLIPSE);
    }
    // The refusal is the handle's, so it wins over a target problem (the handle
    // identity is checked before the target's finiteness).
    let error = apply_grip(
        &partial,
        &grip_id(55, GripKind::Quadrant, 0),
        p3(f64::NAN, 0.0, 0.0),
    )
    .expect_err("the handle is missing regardless of the target");
    assert_reason(error, REASON_PARTIAL_ELLIPSE);
    // A wrong kind is still stale, not the partial refusal.
    let error = apply_grip(
        &partial,
        &grip_id(55, GripKind::Endpoint, 0),
        p3(9.0, 0.0, 0.0),
    )
    .expect_err("an ELLIPSE has no endpoint handle");
    assert_reason(error, REASON_STALE_HANDLE);
}
#[test]
pub(crate) fn a_partial_ellipse_centre_drag_is_rigid_and_keeps_the_parameter_range() {
    let partial = ellipse(
        p3(1.0, 2.0, 3.0),
        p3(0.0, 0.0, 1.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.25,
        1.5,
    );
    let dragged = apply_grip(
        &partial,
        &grip_id(55, GripKind::Center, 0),
        p3(-1.0, 4.0, 3.0),
    )
    .expect("the centre grip of a partial ellipse is draggable");
    let (center, normal, major_axis, ratio, start, sweep) = parts(&dragged);
    assert_bits_eq(center, p3(-1.0, 4.0, 3.0), "the dragged centre");
    assert_bits_eq(normal, p3(0.0, 0.0, 1.0), "the normal is untouched");
    assert_bits_eq(major_axis, p3(5.0, 0.0, 0.0), "the major axis is untouched");
    assert_eq!(ratio.to_bits(), 0.5f64.to_bits(), "the ratio is untouched");
    assert_eq!(start.to_bits(), 0.25f64.to_bits(), "the start is untouched");
    assert_eq!(sweep.to_bits(), 1.5f64.to_bits(), "the sweep is untouched");
}

// ---------------------------------------------------------------------------
// 6. Hit-testing the ellipse handles
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn grip_hit_finds_the_ellipse_centre_and_axis_points() {
    let entity: DbEntity = ent(51, flat());
    let hit = grip_hit([entity.clone()].iter(), p3(0.2, 0.1, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(51, GripKind::Center, 0));
    let hit = grip_hit([entity.clone()].iter(), p3(5.1, 0.0, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(51, GripKind::Quadrant, 0));
    let hit = grip_hit([entity.clone()].iter(), p3(0.0, 2.4, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(51, GripKind::Quadrant, 1));
    // The plan-view rule hits the axis point at another elevation.
    let elevated: DbEntity = ent(
        51,
        ellipse(
            p3(0.0, 0.0, 5.0),
            p3(0.0, 0.0, 1.0),
            p3(5.0, 0.0, 0.0),
            0.5,
            0.0,
            std::f64::consts::TAU,
        ),
    );
    assert!(grip_hit([elevated.clone()].iter(), p3(0.0, 2.5, 0.0), 1.0).is_none());
    let hit = grip_hit_planar([elevated].iter(), p3(0.0, 2.5, 0.0), 1.0).expect("a hit");
    assert_eq!(hit.id, grip_id(51, GripKind::Quadrant, 1));
    assert_bits_eq(
        hit.position,
        p3(0.0, 2.5, 5.0),
        "the stored 3D handle, never a projection",
    );
}
#[test]
pub(crate) fn an_exact_tie_between_the_ellipse_centre_and_a_quadrant_goes_to_the_centre() {
    // (2.5, 0) is 2.5 from the centre and 2.5 from quadrant 0 at (5, 0): the
    // centre is earlier in the list, so it wins — in both hit rules.
    let entity = ent(51, flat());
    let query = p3(2.5, 0.0, 0.0);
    let hit = grip_hit([entity.clone()].iter(), query, 3.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(51, GripKind::Center, 0),
        "centre wins the tie"
    );
    let hit = grip_hit_planar([entity].iter(), query, 3.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(51, GripKind::Center, 0),
        "centre wins the tie"
    );
}
#[test]
pub(crate) fn a_partial_ellipse_has_no_quadrant_hit() {
    let partial = ellipse(
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        p3(5.0, 0.0, 0.0),
        0.5,
        0.0,
        1.5,
    );
    let entity = ent(55, partial);
    // The full ellipse's quadrant 0 point is not a handle on a partial ellipse.
    assert!(grip_hit([entity.clone()].iter(), p3(5.0, 0.0, 0.0), 1.0).is_none());
    assert!(grip_hit_planar([entity.clone()].iter(), p3(5.0, 0.0, 0.0), 1.0).is_none());
    let hit = grip_hit([entity].iter(), p3(0.1, 0.1, 0.0), 1.0).expect("the centre is still there");
    assert_eq!(hit.id, grip_id(55, GripKind::Center, 0));
}
