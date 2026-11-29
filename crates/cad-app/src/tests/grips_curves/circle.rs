#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn circle(center: Point3, normal: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center,
        normal,
        radius,
    }
}
pub(crate) fn arc(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center,
        normal,
        radius,
        start,
        sweep,
    }
}
pub(crate) fn assert_close(actual: Point3, expected: Point3, what: &str) {
    for (axis, (a, e)) in [
        ("x", (actual.x, expected.x)),
        ("y", (actual.y, expected.y)),
        ("z", (actual.z, expected.z)),
    ] {
        assert!((a - e).abs() < 1e-12, "{what}: {axis} is {a}, expected {e}");
    }
}
pub(crate) fn dot3(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub(crate) fn len3(v: Point3) -> f64 {
    dot3(v, v).sqrt()
}
pub(crate) fn sub3(a: Point3, b: Point3) -> Point3 {
    p3(a.x - b.x, a.y - b.y, a.z - b.z)
}

// ---------------------------------------------------------------------------
// 1. Which handles exist: centre first, then the four documented quadrants
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn circle_exposes_a_centre_then_four_quadrants() {
    // Normal +Z is the common case: the shared arbitrary-axis frame is (+X, +Y),
    // so the documented quadrant order is +X, +Y, -X, -Y in the circle's plane.
    let entity = ent(31, circle(p3(1.0, 2.0, 3.0), p3(0.0, 0.0, 1.0), 5.0));
    let grips = grips_for_entity(&entity);
    assert_eq!(grips.len(), 5, "a CIRCLE has a centre and four quadrants");
    assert_eq!(
        grips[0],
        Grip {
            id: grip_id(31, GripKind::Center, 0),
            position: p3(1.0, 2.0, 3.0),
        },
        "index 0 of Center is the stored centre"
    );
    for (index, expected) in [
        p3(6.0, 2.0, 3.0),  // 0 = +ax (+X here)
        p3(1.0, 7.0, 3.0),  // 1 = +ay (+Y here)
        p3(-4.0, 2.0, 3.0), // 2 = -ax
        p3(1.0, -3.0, 3.0), // 3 = -ay
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            grips[index + 1],
            Grip {
                id: grip_id(31, GripKind::Quadrant, index as u8),
                position: expected,
            },
            "quadrant index {index} = centre + radius * basis"
        );
    }
}
#[test]
pub(crate) fn circle_quadrant_grips_lie_in_the_circles_own_plane_frame() {
    // A tilted, unnormalized normal: the positions must come from the shared
    // arbitrary-axis frame, not from a second (x/y) frame invented for grips.
    let center = p3(1.0, 2.0, 3.0);
    let normal = p3(1.0, 2.0, -3.0);
    let radius = 5.0;
    let entity = ent(31, circle(center, normal, radius));
    let grips = grips_for_entity(&entity);
    let (ax, ay, unit_normal) = cad_geometry::arbitrary_axis(normal);
    let basis = [ax, ay, p3(-ax.x, -ax.y, -ax.z), p3(-ay.x, -ay.y, -ay.z)];
    for (index, direction) in basis.into_iter().enumerate() {
        let position = grips[index + 1].position;
        assert_close(
            position,
            p3(
                center.x + radius * direction.x,
                center.y + radius * direction.y,
                center.z + radius * direction.z,
            ),
            &format!("quadrant {index} position"),
        );
        // In the circle's plane, at the radius, with the stored 3D coordinates.
        assert!(
            dot3(sub3(position, center), unit_normal).abs() < 1e-12,
            "quadrant {index} must lie in the circle plane"
        );
        assert!(
            (len3(sub3(position, center)) - radius).abs() < 1e-12,
            "quadrant {index} must be `radius` from the centre"
        );
    }
}
#[test]
pub(crate) fn arc_exposes_the_centre_then_both_endpoint_grips() {
    // Documented order: `Center 0, Endpoint 0 (start), Endpoint 1 (end)`.
    let center = p3(4.0, -1.0, 2.0);
    let radius = 5.5;
    let (start, sweep) = (0.3, 2.7);
    let entity = ent(32, arc(center, p3(0.0, 0.0, 1.0), radius, start, sweep));
    let grips = grips_for_entity(&entity);
    assert_eq!(
        grips.len(),
        3,
        "an ARC exposes the centre and its two endpoints"
    );
    assert_eq!(
        grips[0],
        Grip {
            id: grip_id(32, GripKind::Center, 0),
            position: center,
        },
        "index 0 is still the stored centre"
    );
    // Normal +Z: the shared arbitrary-axis frame is (+X, +Y), so the endpoint
    // position is `centre + radius * (cos angle, sin angle)` in that frame.
    for (index, angle) in [(0u8, start), (1, start + sweep)] {
        assert_bits_eq(
            grips[usize::from(index) + 1].position,
            p3(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
                center.z,
            ),
            &format!("endpoint {index} position"),
        );
        assert_eq!(
            grips[usize::from(index) + 1].id,
            grip_id(32, GripKind::Endpoint, index)
        );
    }
}
#[test]
pub(crate) fn arc_endpoint_grips_lie_in_the_arcs_own_plane_frame() {
    // A tilted, unnormalized normal: the endpoint positions must come from the
    // shared arbitrary-axis frame, the same one the tessellator measures the
    // stored `start` / `sweep` angles in.
    let center = p3(1.0, 2.0, 3.0);
    let normal = p3(1.0, 2.0, -3.0);
    let radius = 4.25;
    let (start, sweep) = (0.7, -1.3);
    let entity = ent(32, arc(center, normal, radius, start, sweep));
    let grips = grips_for_entity(&entity);
    let (ax, ay, unit_normal) = cad_geometry::arbitrary_axis(normal);
    for (index, angle) in [(0u8, start), (1, start + sweep)] {
        let position = grips[usize::from(index) + 1].position;
        assert_close(
            position,
            p3(
                center.x + radius * (angle.cos() * ax.x + angle.sin() * ay.x),
                center.y + radius * (angle.cos() * ax.y + angle.sin() * ay.y),
                center.z + radius * (angle.cos() * ax.z + angle.sin() * ay.z),
            ),
            &format!("endpoint {index} position"),
        );
        assert!(
            dot3(sub3(position, center), unit_normal).abs() < 1e-12,
            "endpoint {index} must lie in the arc plane"
        );
        assert!(
            (len3(sub3(position, center)) - radius).abs() < 1e-12,
            "endpoint {index} must be `radius` from the centre"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. Dragging
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn dragging_the_circle_centre_moves_it_and_keeps_radius_and_normal() {
    let geometry = circle(p3(1.0, 2.0, 3.0), p3(0.0, 0.0, 1.0), 5.0);
    let dragged = apply_grip(
        &geometry,
        &grip_id(31, GripKind::Center, 0),
        p3(-4.0, 8.5, -2.0),
    )
    .expect("a circle centre drag is supported");
    match dragged {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert_bits_eq(center, p3(-4.0, 8.5, -2.0), "the dragged centre");
            assert_bits_eq(normal, p3(0.0, 0.0, 1.0), "the normal is untouched");
            assert_eq!(
                radius.to_bits(),
                5.0f64.to_bits(),
                "the radius is untouched"
            );
        }
        other => panic!("expected a CIRCLE, got {other:?}"),
    }
}
#[test]
pub(crate) fn each_quadrant_drag_sets_the_in_plane_radius() {
    // One target per quadrant index; the radius rule is the same for all four,
    // and the centre/normal never move.
    let geometry = circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0);
    let expected = (8.0f64 * 8.0 + 3.0 * 3.0f64).sqrt();
    for index in 0..=3u8 {
        let dragged = apply_grip(
            &geometry,
            &grip_id(31, GripKind::Quadrant, index),
            p3(8.0, 3.0, 0.0),
        )
        .unwrap_or_else(|error| panic!("quadrant {index} drag refused: {error:?}"));
        match dragged {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                assert_eq!(
                    radius, expected,
                    "quadrant {index} takes the in-plane distance"
                );
                assert_bits_eq(center, p3(0.0, 0.0, 0.0), "the centre stays put");
                assert_bits_eq(normal, p3(0.0, 0.0, 1.0), "the normal stays put");
            }
            other => panic!("expected a CIRCLE, got {other:?}"),
        }
    }
}
/// The key anti-bug test: the radius is measured **in the circle's plane**, so a
/// target lifted off the plane must not inflate it (3D distance) and a tilted
/// circle must not be measured in x/y.
#[test]
pub(crate) fn a_quadrant_drag_measures_the_radius_in_the_circle_plane_not_in_3d() {
    // Case A: XY circle, target 7 units above the plane.
    // in-plane distance = 10, 3D distance = sqrt(10^2 + 7^2) ~ 12.207, x/y = 10.
    let flat = circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0);
    let target = p3(6.0, 8.0, 7.0);
    let three_d = len3(target);
    assert!(
        (three_d - 149.0f64.sqrt()).abs() < 1e-12,
        "sanity: sqrt(6^2 + 8^2 + 7^2) is the 3D distance"
    );
    let dragged = apply_grip(&flat, &grip_id(31, GripKind::Quadrant, 0), target)
        .expect("an off-plane quadrant drag is supported");
    match dragged {
        SemanticGeometry::Circle { radius, .. } => {
            assert_eq!(radius, 10.0, "the in-plane distance, not the 3D distance");
            assert_ne!(
                radius, three_d,
                "a 3D distance would have tilted the circle"
            );
        }
        other => panic!("expected a CIRCLE, got {other:?}"),
    }

    // Case B: circle in the XZ plane (normal +Y). For this normal the shared
    // frame is ax = -X, ay = +Z, so the in-plane distance of (6, 9, 8) is 10
    // while the x/y distance is sqrt(117) ~ 10.817 — a second, x/y frame would
    // give a different radius.
    let tilted = circle(p3(1.0, 2.0, 3.0), p3(0.0, 1.0, 0.0), 5.0);
    let target = p3(1.0 + 6.0, 2.0 + 9.0, 3.0 + 8.0);
    let dragged = apply_grip(&tilted, &grip_id(31, GripKind::Quadrant, 1), target)
        .expect("a quadrant drag on a tilted circle is supported");
    match dragged {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert_eq!(radius, 10.0, "the in-plane distance of the tilted plane");
            assert!(
                (radius - 117.0f64.sqrt()).abs() > 1e-3,
                "never the x/y distance"
            );
            assert_bits_eq(center, p3(1.0, 2.0, 3.0), "the centre stays put");
            assert_bits_eq(normal, p3(0.0, 1.0, 0.0), "the normal stays put");
        }
        other => panic!("expected a CIRCLE, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_quadrant_drag_that_would_zero_the_radius_is_refused_by_name() {
    let geometry = circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0);
    // The centre itself: in-plane distance 0.
    let error = apply_grip(
        &geometry,
        &grip_id(31, GripKind::Quadrant, 0),
        p3(0.0, 0.0, 0.0),
    )
    .expect_err("a zero radius is refused, never clamped");
    assert_reason(error, REASON_DEGENERATE_RADIUS);

    // Purely along the normal through the centre: also 0 in the plane.
    let error = apply_grip(
        &geometry,
        &grip_id(31, GripKind::Quadrant, 1),
        p3(0.0, 0.0, 7.0),
    )
    .expect_err("an off-plane target over the centre is a zero radius");
    assert_reason(error, REASON_DEGENERATE_RADIUS);

    // A corrupt normal makes the in-plane radius non-finite; that is refused
    // with the same code instead of storing `NaN`.
    let corrupt = circle(p3(0.0, 0.0, 0.0), p3(f64::NAN, 0.0, 1.0), 5.0);
    let error = apply_grip(
        &corrupt,
        &grip_id(31, GripKind::Quadrant, 2),
        p3(8.0, 0.0, 0.0),
    )
    .expect_err("a non-finite radius is refused");
    assert_reason(error, REASON_DEGENERATE_RADIUS);

    // Never clamped: a tiny but non-zero radius is stored exactly as computed.
    let dragged = apply_grip(
        &geometry,
        &grip_id(31, GripKind::Quadrant, 3),
        p3(1e-9, 0.0, 0.0),
    )
    .expect("a tiny positive radius is a real edit, not a degenerate one");
    match dragged {
        SemanticGeometry::Circle { radius, .. } => {
            assert_eq!(radius, 1e-9, "stored exactly, with no minimum radius");
        }
        other => panic!("expected a CIRCLE, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_quadrant_drag_that_would_not_change_the_radius_writes_nothing() {
    let geometry = circle(p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0);
    // Exactly at the handle.
    let error = apply_grip(
        &geometry,
        &grip_id(31, GripKind::Quadrant, 0),
        p3(5.0, 0.0, 0.0),
    )
    .expect_err("a drag onto the handle is nothing to write");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);

    // Off the plane at the stored radius: the radius rule ignores the
    // out-of-plane offset, so this is equally a no-op (never an empty update).
    let error = apply_grip(
        &geometry,
        &grip_id(31, GripKind::Quadrant, 0),
        p3(5.0, 0.0, 3.0),
    )
    .expect_err("an off-plane target at the stored radius writes nothing");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);
}
#[test]
pub(crate) fn dragging_the_arc_centre_moves_it_rigidly() {
    let geometry = arc(p3(4.0, -1.0, 2.0), p3(0.0, 0.0, 1.0), 5.5, 0.3, 2.7);
    let dragged = apply_grip(
        &geometry,
        &grip_id(32, GripKind::Center, 0),
        p3(7.25, -1.5, 2.0),
    )
    .expect("an arc centre drag is supported");
    match dragged {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert_bits_eq(center, p3(7.25, -1.5, 2.0), "the dragged centre");
            assert_bits_eq(normal, p3(0.0, 0.0, 1.0), "the normal is untouched");
            assert_eq!(
                radius.to_bits(),
                5.5f64.to_bits(),
                "the radius is untouched"
            );
            assert_eq!(
                start.to_bits(),
                0.3f64.to_bits(),
                "the start angle is untouched"
            );
            assert_eq!(sweep.to_bits(), 2.7f64.to_bits(), "the sweep is untouched");
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// 3. Refusals specific to the curved geometries
// ---------------------------------------------------------------------------
