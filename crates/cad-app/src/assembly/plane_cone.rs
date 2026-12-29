
#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn unit(v: Point3) -> Point3 {
        let len = v.x.hypot(v.y).hypot(v.z);
        p(v.x / len, v.y / len, v.z / len)
    }

    fn apply_point(transform: &Transform3, point: Point3) -> Point3 {
        let m = &transform.matrix;
        p(
            m[0][0] * point.x + m[0][1] * point.y + m[0][2] * point.z + m[0][3],
            m[1][0] * point.x + m[1][1] * point.y + m[1][2] * point.z + m[1][3],
            m[2][0] * point.x + m[2][1] * point.y + m[2][2] * point.z + m[2][3],
        )
    }

    fn apply_direction(transform: &Transform3, direction: Point3) -> Point3 {
        let m = &transform.matrix;
        p(
            m[0][0] * direction.x + m[0][1] * direction.y + m[0][2] * direction.z,
            m[1][0] * direction.x + m[1][1] * direction.y + m[1][2] * direction.z,
            m[2][0] * direction.x + m[2][1] * direction.y + m[2][2] * direction.z,
        )
    }

    fn is_identity(transform: &Transform3) -> bool {
        let identity = Transform3::identity().matrix;
        (0..3).all(|row| {
            (0..4)
                .all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
        })
    }

    fn face(anchor: Point3, normal: Point3) -> MateRef {
        MateRef::Face { anchor, normal }
    }

    fn cone_axis_ref(apex: Point3, direction: Point3, half_angle: f64) -> MateRef {
        MateRef::Axis {
            anchor: apex,
            direction,
            radius: None,
            half_angle: Some(half_angle),
            apex: Some(apex),
        }
    }

    #[test]
    fn plane_then_cone_rotates_about_the_apex_onto_the_plane() {
        let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
        let apex = p(2.0, 3.0, 4.0);
        let cone = cone_axis_ref(apex, p(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_6);

        let delta = tangent_delta_cone(plane, cone, false)
            .expect("handled pair")
            .expect("plane/cone delta");
        let direction = apply_direction(&delta, p(0.0, 0.0, 1.0));
        let normal = p(0.0, 0.0, 1.0);
        assert!((dot(normal, direction) - 0.5).abs() < 1e-9, "{direction:?}");
        assert!(
            (direction.y - 3.0f64.sqrt() / 2.0).abs() < 1e-9,
            "the axis leans along the deterministic +Y fallback: {direction:?}"
        );
        let moved_apex = apply_point(&delta, apex);
        assert!(moved_apex.z.abs() < 1e-9, "{moved_apex:?}");
        assert!(
            (moved_apex.x - apex.x).abs() < 1e-9 && (moved_apex.y - apex.y).abs() < 1e-9,
            "the rotation keeps the apex fixed in the plane: {moved_apex:?}"
        );

        // Re-solving the settled pair is the identity.
        let settled = cone_axis_ref(moved_apex, direction, std::f64::consts::FRAC_PI_6);
        let again = tangent_delta_cone(plane, settled, false)
            .expect("handled settled pair")
            .expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The flipped family mirrors the axis tilt and still passes the apex
        // through the plane.
        let flipped = tangent_delta_cone(plane, cone, true)
            .expect("handled flipped pair")
            .expect("flipped delta");
        let flipped_direction = apply_direction(&flipped, p(0.0, 0.0, 1.0));
        assert!(
            (dot(normal, flipped_direction) + 0.5).abs() < 1e-9,
            "{flipped_direction:?}"
        );
        let flipped_apex = apply_point(&flipped, apex);
        assert!(flipped_apex.z.abs() < 1e-9, "{flipped_apex:?}");
    }

    #[test]
    fn cone_then_plane_rotates_the_normal_and_moves_the_plane_through_the_apex() {
        let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
        let apex = p(2.0, 3.0, 4.0);
        let cone = cone_axis_ref(apex, p(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_6);

        let delta = tangent_delta_cone(cone, plane, false)
            .expect("handled pair")
            .expect("cone/plane delta");
        let normal = apply_direction(&delta, p(0.0, 0.0, 1.0));
        assert!(
            (dot(normal, p(0.0, 0.0, 1.0)) - 0.5).abs() < 1e-9,
            "{normal:?}"
        );
        let moved_anchor = apply_point(&delta, p(0.0, 0.0, 0.0));
        assert!(
            dot(normal, sub(apex, moved_anchor)).abs() < 1e-9,
            "the plane passes through the apex: {normal:?} {moved_anchor:?}"
        );

        // Re-solving the settled pair is the identity.
        let settled = face(moved_anchor, normal);
        let again = tangent_delta_cone(cone, settled, false)
            .expect("handled settled pair")
            .expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The flipped family mirrors the normal tilt and still passes the apex.
        let flipped = tangent_delta_cone(cone, plane, true)
            .expect("handled flipped pair")
            .expect("flipped delta");
        let flipped_normal = apply_direction(&flipped, p(0.0, 0.0, 1.0));
        assert!(
            (dot(flipped_normal, p(0.0, 0.0, 1.0)) + 0.5).abs() < 1e-9,
            "{flipped_normal:?}"
        );
        let flipped_anchor = apply_point(&flipped, p(0.0, 0.0, 0.0));
        assert!(
            dot(flipped_normal, sub(apex, flipped_anchor)).abs() < 1e-9,
            "the flipped plane passes through the apex"
        );
    }

    #[test]
    fn an_axis_in_the_plane_uses_the_positive_side_and_moves_the_apex_onto_it() {
        let plane = face(p(0.0, 0.0, 5.0), p(0.0, 0.0, 1.0));
        let apex = p(1.0, 2.0, 3.0);
        let cone = cone_axis_ref(apex, p(1.0, 0.0, 0.0), std::f64::consts::FRAC_PI_6);
        let delta = tangent_delta_cone(plane, cone, false)
            .expect("handled pair")
            .expect("delta");
        let direction = apply_direction(&delta, p(1.0, 0.0, 0.0));
        assert!(
            (dot(p(0.0, 0.0, 1.0), direction) - 0.5).abs() < 1e-9,
            "a zero dot picks the +1 family: {direction:?}"
        );
        let moved_apex = apply_point(&delta, apex);
        assert!((moved_apex.z - 5.0).abs() < 1e-9, "{moved_apex:?}");
    }

    #[test]
    fn degenerate_or_invalid_cone_axes_are_refused() {
        let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
        let apex = p(1.0, 2.0, 3.0);
        let unknown = MateRef::Axis {
            anchor: apex,
            direction: p(0.0, 0.0, 1.0),
            radius: None,
            half_angle: None,
            apex: Some(apex),
        };
        // An axis without a half angle is not a cone: not handled here (the
        // other tangent branches refuse a radius-less axis) and never supported.
        assert!(tangent_delta_cone(plane, unknown, false).is_none());
        assert!(!tangent_pair_supported_cone(Some(plane), Some(unknown)));
        for half_angle in [0.0, f64::NAN, 2.0] {
            let bad = MateRef::Axis {
                anchor: apex,
                direction: p(0.0, 0.0, 1.0),
                radius: None,
                half_angle: Some(half_angle),
                apex: Some(apex),
            };
            assert!(
                tangent_delta_cone(plane, bad, false)
                    .expect("handled")
                    .is_none(),
                "{half_angle}"
            );
            assert!(!tangent_pair_supported_cone(Some(plane), Some(bad)));
        }
        let no_apex = MateRef::Axis {
            anchor: apex,
            direction: p(0.0, 0.0, 1.0),
            radius: None,
            half_angle: Some(std::f64::consts::FRAC_PI_6),
            apex: None,
        };
        assert!(tangent_delta_cone(plane, no_apex, false)
            .expect("handled")
            .is_none());
        assert!(!tangent_pair_supported_cone(Some(plane), Some(no_apex)));
        let with_radius = MateRef::Axis {
            anchor: apex,
            direction: p(0.0, 0.0, 1.0),
            radius: Some(2.0),
            half_angle: Some(std::f64::consts::FRAC_PI_6),
            apex: Some(apex),
        };
        assert!(tangent_delta_cone(plane, with_radius, false)
            .expect("handled")
            .is_none());
        assert!(!tangent_pair_supported_cone(Some(plane), Some(with_radius)));

        // A valid cone/plane pair is supported in either order; two valid
        // cones are handled by the cone/cone module; plane/plane,
        // plane/center and cone/edge stay unhandled by these branches.
        let cone = cone_axis_ref(apex, p(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_6);
        assert!(tangent_pair_supported_cone(Some(plane), Some(cone)));
        assert!(tangent_pair_supported_cone(Some(cone), Some(plane)));
        let other_plane = face(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        assert!(tangent_delta_cone(plane, other_plane, false).is_none());
        // Two valid cones are now a handled cone/cone pair in
        // `mate_tangent_cone_pair.rs` (identical inputs still produce a
        // deterministic delta, which moves the second apex one ruling unit).
        assert!(tangent_delta_cone(cone, cone, false)
            .expect("handled pair")
            .is_some());
        assert!(tangent_pair_supported_cone(Some(cone), Some(cone)));
        let center = MateRef::Center {
            anchor: apex,
            radius: 2.0,
        };
        assert!(tangent_delta_cone(plane, center, false).is_none());
        let edge = MateRef::Edge {
            anchor: apex,
            direction: unit(p(1.0, 0.0, 0.0)),
        };
        assert!(tangent_delta_cone(plane, edge, false).is_none());
        assert!(!tangent_pair_supported_cone(Some(plane), Some(center)));
    }

    fn center(anchor: Point3, radius: f64) -> MateRef {
        MateRef::Center { anchor, radius }
    }

    fn is_pure_translation(transform: &Transform3) -> bool {
        let identity = Transform3::identity().matrix;
        (0..3).all(|row| {
            (0..3)
                .all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
        })
    }

    /// The signed distance from the cone's lateral surface to `center`
    /// (positive outside), recomputed from the final world geometry.
    fn lateral_distance(center: Point3, apex: Point3, direction: Point3, angle: f64) -> f64 {
        let (sin, cos) = angle.sin_cos();
        let separation = sub(center, apex);
        let along = dot(separation, direction);
        let radial = sub(separation, scale(direction, along));
        let rho = radial.x.hypot(radial.y).hypot(radial.z);
        rho * cos - along * sin
    }

    #[test]
    fn sphere_then_cone_moves_the_cone_onto_the_external_family() {
        let angle = std::f64::consts::FRAC_PI_6;
        let apex = p(0.0, 0.0, 0.0);
        let direction = p(0.0, 0.0, 1.0);
        let sphere_center = p(10.0, 0.0, 4.0);
        let sphere_radius = 2.0;
        let sphere = center(sphere_center, sphere_radius);
        let cone = cone_axis_ref(apex, direction, angle);
        let (sin, cos) = angle.sin_cos();
        let initial = lateral_distance(sphere_center, apex, direction, angle);
        assert!((initial - (10.0 * cos - 4.0 * sin)).abs() < 1e-12);
        assert!(
            initial > sphere_radius,
            "external initial distance: {initial}"
        );

        // Sphere first, cone second: the cone translates, the sphere stays put.
        let delta = tangent_delta_cone(sphere, cone, false)
            .expect("handled pair")
            .expect("sphere/cone delta");
        assert!(is_pure_translation(&delta), "{:?}", delta.matrix);
        let moved_apex = apply_point(&delta, apex);
        let final_distance = lateral_distance(sphere_center, moved_apex, direction, angle);
        assert!(
            (final_distance - sphere_radius).abs() < 1e-9,
            "the cone lands the sphere on the external family: {final_distance}"
        );
        // The tangency point T = C - side r_s g lies on the positive nappe:
        // u_T = u_c + side r_s sin(theta).
        let gradient = p(cos, 0.0, -sin);
        let tangent_point = sub(sphere_center, scale(gradient, sphere_radius));
        let u_t = dot(sub(tangent_point, moved_apex), direction);
        let u_c = dot(sub(sphere_center, moved_apex), direction);
        let expected_ut = u_c + sphere_radius * sin;
        assert!((u_t - expected_ut).abs() < 1e-9, "{u_t} vs {expected_ut}");
        assert!(u_t >= 0.0, "tangent point on the positive nappe: {u_t}");

        // Re-solving the settled pair is the identity.
        let settled = cone_axis_ref(moved_apex, direction, angle);
        let again = tangent_delta_cone(sphere, settled, false)
            .expect("handled settled pair")
            .expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The flipped family is the inside tangency (f = -r_s).
        let flipped = tangent_delta_cone(sphere, cone, true)
            .expect("handled flipped pair")
            .expect("flipped delta");
        let flipped_apex = apply_point(&flipped, apex);
        let flipped_distance = lateral_distance(sphere_center, flipped_apex, direction, angle);
        assert!(
            (flipped_distance + sphere_radius).abs() < 1e-9,
            "{flipped_distance}"
        );
    }

    #[test]
    fn cone_then_sphere_moves_the_sphere_to_the_gradient_shift() {
        let angle = std::f64::consts::FRAC_PI_6;
        let apex = p(0.0, 0.0, 0.0);
        let direction = p(0.0, 0.0, 1.0);
        let sphere_center = p(10.0, 0.0, 4.0);
        let sphere_radius = 2.0;
        let cone = cone_axis_ref(apex, direction, angle);
        let (sin, cos) = angle.sin_cos();
        let initial = lateral_distance(sphere_center, apex, direction, angle);
        let t = sphere_radius - initial;

        // Cone first, sphere second: the sphere moves by `t g`,
        // g = cos(theta) e - sin(theta) d = (cos, 0, -sin).
        let delta = tangent_delta_cone(cone, center(sphere_center, sphere_radius), false)
            .expect("handled pair")
            .expect("cone/sphere delta");
        assert!(is_pure_translation(&delta), "{:?}", delta.matrix);
        let moved_center = apply_point(&delta, sphere_center);
        assert!(
            (moved_center.x - (10.0 + t * cos)).abs() < 1e-9
                && moved_center.y.abs() < 1e-9
                && (moved_center.z - (4.0 - t * sin)).abs() < 1e-9,
            "the sphere follows t * g: {moved_center:?}"
        );
        let final_distance = lateral_distance(moved_center, apex, direction, angle);
        assert!(
            (final_distance - sphere_radius).abs() < 1e-9,
            "{final_distance}"
        );
        let u_t = dot(sub(moved_center, apex), direction) + sphere_radius * sin;
        assert!(u_t >= 0.0, "{u_t}");

        // Re-solving the settled pair is the identity.
        let settled = center(moved_center, sphere_radius);
        let again = tangent_delta_cone(cone, settled, false)
            .expect("handled settled pair")
            .expect("settled delta");
        assert!(is_identity(&again), "{again:?}");
    }

    #[test]
    fn inside_family_from_the_axis_or_off_it_is_solved_in_one_step() {
        let angle = std::f64::consts::FRAC_PI_6;
        let apex = p(0.0, 0.0, 0.0);
        let direction = p(0.0, 0.0, 1.0);
        let sphere_radius = 2.0;
        let (sin, cos) = angle.sin_cos();
        let cone = cone_axis_ref(apex, direction, angle);

        // On-axis centre: rho = 0, f = -u sin = -1.5 < 0 -> inside family.
        let on_axis = p(0.0, 0.0, 3.0);
        let initial = lateral_distance(on_axis, apex, direction, angle);
        assert!((initial + 1.5).abs() < 1e-12, "{initial}");
        // Cone first, sphere second: the sphere moves straight up the axis to
        // u = r_s / sin = 4 (a gradient move would cross the axis).
        let delta = tangent_delta_cone(cone, center(on_axis, sphere_radius), false)
            .expect("handled pair")
            .expect("cone/sphere delta");
        assert!(is_pure_translation(&delta), "{:?}", delta.matrix);
        let moved_center = apply_point(&delta, on_axis);
        assert!(
            moved_center.x.abs() < 1e-9
                && moved_center.y.abs() < 1e-9
                && (moved_center.z - 4.0).abs() < 1e-9,
            "{moved_center:?}"
        );
        let final_distance = lateral_distance(moved_center, apex, direction, angle);
        assert!(
            (final_distance + sphere_radius).abs() < 1e-9,
            "{final_distance}"
        );
        // u_T = u_c' + side r_s sin = 4 - 1 = 3.
        assert!((dot(sub(moved_center, apex), direction) - 2.0 * sin - 3.0).abs() < 1e-9);
        let again = tangent_delta_cone(cone, center(moved_center, sphere_radius), false)
            .expect("handled settled pair")
            .expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // Sphere first, cone second: the cone moves down along the axis so the
        // relative centre sits at u = 4.
        let delta = tangent_delta_cone(center(on_axis, sphere_radius), cone, false)
            .expect("handled pair")
            .expect("sphere/cone delta");
        let moved_apex = apply_point(&delta, apex);
        assert!(
            moved_apex.x.abs() < 1e-9
                && moved_apex.y.abs() < 1e-9
                && (moved_apex.z + 1.0).abs() < 1e-9,
            "{moved_apex:?}"
        );
        let final_distance = lateral_distance(on_axis, moved_apex, direction, angle);
        assert!(
            (final_distance + sphere_radius).abs() < 1e-9,
            "{final_distance}"
        );

        // Off-axis inside centre C = (1, 0, 4): f = cos - 4 sin ~ -1.134; the
        // generic gradient move keeps the radial side (radial_after > 0).
        let off_axis = p(1.0, 0.0, 4.0);
        let delta = tangent_delta_cone(cone, center(off_axis, sphere_radius), false)
            .expect("handled pair")
            .expect("cone/sphere delta");
        let moved = apply_point(&delta, off_axis);
        let final_distance = lateral_distance(moved, apex, direction, angle);
        assert!(
            (final_distance + sphere_radius).abs() < 1e-9,
            "{final_distance}"
        );
        // side = -1, so u_T = u_c' - r_s sin >= 0.
        let u_t = dot(sub(moved, apex), direction) - sphere_radius * sin;
        assert!(u_t >= 0.0 && cos > 0.0, "{u_t}");
    }

    #[test]
    fn a_sphere_behind_the_apex_and_bad_sphere_radii_are_refused() {
        let angle = std::f64::consts::FRAC_PI_6;
        let apex = p(0.0, 0.0, 0.0);
        let direction = p(0.0, 0.0, 1.0);
        let cone = cone_axis_ref(apex, direction, angle);
        // On the axis behind the apex: f = +1.5 > 0 picks the outside family,
        // and the tangency point lands at u_T = -3.25 + 1 = -2.25 < 0.
        let behind = center(p(0.0, 0.0, -3.0), 2.0);
        assert!(tangent_delta_cone(behind, cone, false)
            .expect("handled pair")
            .is_none());
        assert!(tangent_delta_cone(cone, behind, false)
            .expect("handled pair")
            .is_none());
        assert!(!tangent_pair_supported_cone(Some(behind), Some(cone)));
        assert!(!tangent_pair_supported_cone(Some(cone), Some(behind)));

        // A valid external pair is supported in either order.
        let valid = center(p(10.0, 0.0, 4.0), 2.0);
        assert!(tangent_pair_supported_cone(Some(valid), Some(cone)));
        assert!(tangent_pair_supported_cone(Some(cone), Some(valid)));

        for radius in [0.0, f64::NAN, f64::INFINITY] {
            let bad = center(p(10.0, 0.0, 4.0), radius);
            assert!(
                tangent_delta_cone(cone, bad, false)
                    .expect("handled pair")
                    .is_none(),
                "{radius}"
            );
            assert!(
                !tangent_pair_supported_cone(Some(bad), Some(cone)),
                "{radius}"
            );
        }
        // A negative radius is mirrored through abs like the other sphere branches.
        let negative = center(p(10.0, 0.0, 4.0), -2.0);
        assert!(tangent_delta_cone(cone, negative, false)
            .expect("handled pair")
            .is_some());

        // Cylinder-radius axes and cone/edge stay unhandled here; two valid
        // cones are handled by the cone/cone module.
        let cylinder = MateRef::Axis {
            anchor: apex,
            direction,
            radius: Some(3.0),
            half_angle: None,
            apex: None,
        };
        let other_cone = cone_axis_ref(p(7.0, 0.0, 0.0), direction, angle);
        let edge = MateRef::Edge {
            anchor: apex,
            direction: unit(p(1.0, 0.0, 0.0)),
        };
        assert!(tangent_delta_cone(valid, cylinder, false).is_none());
        assert!(tangent_delta_cone(cone, other_cone, false)
            .expect("handled pair")
            .is_some());
        assert!(tangent_delta_cone(cone, edge, false).is_none());
        assert!(!tangent_pair_supported_cone(Some(valid), Some(cylinder)));
        assert!(tangent_pair_supported_cone(Some(cone), Some(other_cone)));
        assert!(!tangent_pair_supported_cone(Some(cone), Some(edge)));
    }
}
