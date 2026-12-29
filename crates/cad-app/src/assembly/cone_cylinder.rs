    use super::*;
    use crate::assembly::mate_tangent::{
        tangent_delta, tangent_is_plane_cylinder, tangent_pair_supported,
    };
    use crate::assembly::mate_tangent_cone::{tangent_delta_cone, tangent_pair_supported_cone};

    const THIRTY_DEGREES: f64 = std::f64::consts::FRAC_PI_6;

    fn p(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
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

    fn is_pure_translation(transform: &Transform3) -> bool {
        let identity = Transform3::identity().matrix;
        (0..3).all(|row| {
            (0..3)
                .all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
        })
    }

    fn cone(apex: Point3, direction: Point3, half_angle: f64) -> MateRef {
        MateRef::Axis {
            anchor: apex,
            direction,
            radius: None,
            half_angle: Some(half_angle),
            apex: Some(apex),
        }
    }

    fn cylinder(anchor: Point3, direction: Point3, radius: f64) -> MateRef {
        MateRef::Axis {
            anchor,
            direction,
            radius: Some(radius),
            half_angle: None,
            apex: None,
        }
    }

    #[test]
    fn cone_first_cylinder_translates_to_the_unflipped_tangent_plane() {
        let apex = p(0.0, 0.0, 0.0);
        let direction = p(0.0, 0.0, 1.0);
        let cylinder_anchor = p(0.0, 0.0, 5.0);
        let cylinder_direction = p(1.0, 0.0, 0.0);
        let radius = 1.0;
        let cone_ref = cone(apex, direction, THIRTY_DEGREES);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cone_ref, cylinder_ref, false).expect("cone/cylinder delta");
        assert!(is_pure_translation(&delta), "{:?}", delta.matrix);
        assert!(!is_identity(&delta), "the initial pair is not solved");

        let cone_geometry =
            validate_cone(Some(THIRTY_DEGREES), Some(apex), direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cone_cylinder_plane(&cone_geometry, &cylinder_geometry).expect("plane");
        assert!(near(length(normal), 1.0), "{normal:?}");
        assert!(near(dot(normal, direction), side * THIRTY_DEGREES.sin()));
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(near(side, 1.0), "the tie picks the +1 family: {side}");

        let moved_anchor = apply_point(&delta, cylinder_anchor);
        assert!(
            near(dot(normal, sub(moved_anchor, apex)), -side * radius),
            "the axis is at the opposite-side tangent distance: {moved_anchor:?}"
        );
        let cone_side = if dot(normal, direction) > 0.0 {
            1.0
        } else {
            -1.0
        };
        assert!(near(cone_side, side), "the cone lies on side s");
        assert!(
            dot(normal, sub(moved_anchor, apex)) < 0.0,
            "the cylinder lies on the opposite side"
        );

        // Re-solving the settled pair is the identity.
        let settled = cylinder(moved_anchor, cylinder_direction, radius);
        let again = tangent_delta(cone_ref, settled, false).expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The same inputs produce the same deterministic delta.
        let repeat = tangent_delta(cone_ref, cylinder_ref, false).expect("repeat delta");
        assert_eq!(repeat.matrix, delta.matrix);
    }

    #[test]
    fn cone_first_cylinder_flipped_is_refused() {
        let cone_ref = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        let cylinder_ref = cylinder(p(0.0, 0.0, 5.0), p(1.0, 0.0, 0.0), 1.0);
        assert!(tangent_delta_cone(cone_ref, cylinder_ref, true)
            .expect("handled pair")
            .is_none());
        assert!(tangent_delta(cone_ref, cylinder_ref, true).is_none());
        assert!(tangent_delta(cone_ref, cylinder_ref, false).is_some());
        assert!(tangent_pair_supported_cone(
            Some(cone_ref),
            Some(cylinder_ref)
        ));
        assert!(!tangent_is_plane_cylinder(cone_ref, cylinder_ref));
    }

    #[test]
    fn cylinder_first_cone_rotates_about_its_apex_onto_the_plane() {
        let cylinder_anchor = p(0.0, 0.0, 0.0);
        let cylinder_direction = p(0.0, 0.0, 1.0);
        let radius = 1.0;
        let apex = p(2.0, 0.0, 0.0);
        let cone_direction = p(0.0, 1.0, 0.0);
        let half_angle = 20.0f64.to_radians();
        let cone_ref = cone(apex, cone_direction, half_angle);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cylinder_ref, cone_ref, false).expect("cylinder/cone delta");
        assert!(!is_pure_translation(&delta), "{:?}", delta.matrix);

        let cone_geometry =
            validate_cone(Some(half_angle), Some(apex), cone_direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cylinder_cone_plane(&cylinder_geometry, &cone_geometry, false).expect("plane");
        assert!(near(length(normal), 1.0), "{normal:?}");
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(near(side, 1.0));
        assert!(near(normal.x, 1.0) && near(normal.y, 0.0) && near(normal.z, 0.0));

        let moved_apex = apply_point(&delta, apex);
        let moved_direction = apply_direction(&delta, cone_direction);
        assert!(near(moved_apex.x, radius), "{moved_apex:?}");
        assert!(near(moved_apex.y, 0.0) && near(moved_apex.z, 0.0));
        assert!(near(dot(normal, sub(moved_apex, cylinder_anchor)), radius));
        assert!(near(dot(normal, moved_direction), side * half_angle.sin()));
        assert!(near(length(moved_direction), 1.0));
        assert!(
            near(moved_direction.x, half_angle.sin()),
            "{moved_direction:?}"
        );
        assert!(
            near(moved_direction.y, half_angle.cos()),
            "{moved_direction:?}"
        );
        assert!(near(dot(normal, cone_direction), 0.0));
        assert!(
            !near(moved_direction.y, cone_direction.y),
            "the axis rotated"
        );

        // Re-solving the settled pair is the identity.
        let settled = cone(moved_apex, moved_direction, half_angle);
        let again = tangent_delta(cylinder_ref, settled, false).expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The delta is deterministic for the same inputs.
        let repeat = tangent_delta(cylinder_ref, cone_ref, false).expect("repeat delta");
        assert_eq!(repeat.matrix, delta.matrix);
    }

    #[test]
    fn cylinder_first_cone_flipped_uses_the_fixed_perpendicular_normal() {
        let cylinder_anchor = p(0.0, 0.0, 0.0);
        let cylinder_direction = p(0.0, 0.0, 1.0);
        let radius = 1.0;
        let apex = p(2.0, 0.0, 0.0);
        let cone_direction = p(0.0, 1.0, 0.0);
        let half_angle = 20.0f64.to_radians();
        let cone_ref = cone(apex, cone_direction, half_angle);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cylinder_ref, cone_ref, true).expect("flipped delta");
        assert!(!is_pure_translation(&delta), "{:?}", delta.matrix);
        assert!(!is_identity(&delta), "the initial pair is not solved");
        assert!(tangent_delta_cone(cylinder_ref, cone_ref, true)
            .expect("handled pair")
            .is_some());
        assert!(!tangent_is_plane_cylinder(cylinder_ref, cone_ref));

        let cone_geometry =
            validate_cone(Some(half_angle), Some(apex), cone_direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cylinder_cone_plane(&cylinder_geometry, &cone_geometry, true).expect("plane");
        assert!(near(length(normal), 1.0), "{normal:?}");
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(near(side, 1.0));
        assert!(
            near(normal.x, 0.0) && near(normal.y, 1.0) && near(normal.z, 0.0),
            "the fixed perpendicular to the cylinder axis: {normal:?}"
        );

        let moved_apex = apply_point(&delta, apex);
        let moved_direction = apply_direction(&delta, cone_direction);
        assert!(near(dot(normal, sub(moved_apex, cylinder_anchor)), radius));
        assert!(near(dot(normal, moved_direction), side * half_angle.sin()));
        assert!(near(length(moved_direction), 1.0));
        assert!(
            near(moved_apex.x, 2.0) && near(moved_apex.y, 1.0) && near(moved_apex.z, 0.0),
            "{moved_apex:?}"
        );
        assert!(
            near(moved_direction.x, 0.0)
                && near(moved_direction.y, half_angle.sin())
                && near(moved_direction.z, -half_angle.cos()),
            "{moved_direction:?}"
        );
        assert!(
            dot(normal, moved_direction) > 0.0
                && dot(normal, sub(cylinder_anchor, moved_apex)) < 0.0,
            "the cone and the cylinder stay on opposite sides"
        );

        // Re-solving the settled pair is the identity.
        let settled = cone(moved_apex, moved_direction, half_angle);
        let again = tangent_delta(cylinder_ref, settled, true).expect("settled flipped delta");
        assert!(is_identity(&again), "{again:?}");

        // The delta is deterministic for the same inputs.
        let repeat = tangent_delta(cylinder_ref, cone_ref, true).expect("repeat flipped delta");
        assert_eq!(repeat.matrix, delta.matrix);

        // The unflipped radial family and the flipped fixed-perpendicular
        // family differ for this off-axis apex.
        let unflipped = tangent_delta(cylinder_ref, cone_ref, false).expect("unflipped delta");
        assert_ne!(unflipped.matrix, delta.matrix);
        let (radial, radial_side) =
            cylinder_cone_plane(&cylinder_geometry, &cone_geometry, false).expect("plane");
        assert!(near(radial_side, 1.0));
        assert!(
            near(radial.x, 1.0) && near(radial.y, 0.0) && near(radial.z, 0.0),
            "{radial:?}"
        );

        // When the apex lies on the cylinder axis the unflipped fallback already
        // uses perpendicular_to(e), so both spellings coincide (degenerate).
        let on_axis = cone(p(0.0, 0.0, 2.0), cone_direction, half_angle);
        let unflipped_on_axis =
            tangent_delta(cylinder_ref, on_axis, false).expect("on-axis unflipped delta");
        let flipped_on_axis =
            tangent_delta(cylinder_ref, on_axis, true).expect("on-axis flipped delta");
        assert_eq!(unflipped_on_axis.matrix, flipped_on_axis.matrix);
    }

    #[test]
    fn cone_first_with_h_equal_to_sin_theta_uses_the_single_normal() {
        let half_angle = THIRTY_DEGREES;
        let direction = p(0.5, 0.0, 0.75f64.sqrt());
        let apex = p(0.0, 0.0, 0.0);
        let cylinder_anchor = p(3.0, 4.0, 5.0);
        let cylinder_direction = p(0.0, 0.0, 1.0);
        let radius = 1.0;
        let cone_ref = cone(apex, direction, half_angle);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cone_ref, cylinder_ref, false).expect("boundary delta");
        assert!(is_pure_translation(&delta));
        let cone_geometry = validate_cone(Some(half_angle), Some(apex), direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cone_cylinder_plane(&cone_geometry, &cylinder_geometry).expect("plane");
        assert!(near(length(normal), 1.0));
        assert!(near(dot(normal, direction), side * half_angle.sin()));
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(
            near(normal.x.abs(), 1.0),
            "the normal is the single u: {normal:?}"
        );
        let moved_anchor = apply_point(&delta, cylinder_anchor);
        assert!(near(dot(normal, sub(moved_anchor, apex)), -side * radius));
        let settled = cylinder(moved_anchor, cylinder_direction, radius);
        let again = tangent_delta(cone_ref, settled, false).expect("settled delta");
        assert!(is_identity(&again), "{again:?}");
    }

    #[test]
    fn cone_first_with_h_below_sin_theta_or_zero_is_refused() {
        let cylinder_ref = cylinder(p(3.0, 0.0, 5.0), p(0.0, 0.0, 1.0), 1.0);
        let shallow = p(0.1, 0.0, 0.99f64.sqrt());
        let cone_ref = cone(p(0.0, 0.0, 0.0), shallow, THIRTY_DEGREES);
        assert!(tangent_delta_cone(cone_ref, cylinder_ref, false)
            .expect("handled pair")
            .is_none());
        assert!(tangent_delta(cone_ref, cylinder_ref, false).is_none());
        assert!(!tangent_pair_supported_cone(
            Some(cone_ref),
            Some(cylinder_ref)
        ));
        assert!(!tangent_pair_supported(Some(cone_ref), Some(cylinder_ref)));
        // The reverse selection order still has a tangent placement.
        assert!(tangent_delta(cylinder_ref, cone_ref, false).is_some());
        assert!(tangent_pair_supported(Some(cylinder_ref), Some(cone_ref)));

        // The cone axis parallel to the cylinder axis has h = 0.
        let parallel_cone = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        assert!(tangent_delta(parallel_cone, cylinder_ref, false).is_none());
        assert!(!tangent_pair_supported_cone(
            Some(parallel_cone),
            Some(cylinder_ref)
        ));
    }

    #[test]
    fn invalid_cone_and_cylinder_refs_are_refused() {
        let good_cone = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        let good_cylinder = cylinder(p(0.0, 0.0, 5.0), p(1.0, 0.0, 0.0), 1.0);
        assert!(tangent_pair_supported(Some(good_cone), Some(good_cylinder)));
        assert!(tangent_pair_supported(Some(good_cylinder), Some(good_cone)));

        for half_angle in [0.0, -0.25, f64::NAN, 2.0] {
            let bad_cone = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), half_angle);
            assert!(
                tangent_delta_cone(bad_cone, good_cylinder, false)
                    .expect("handled pair")
                    .is_none(),
                "{half_angle}"
            );
            assert!(tangent_delta_cone(good_cylinder, bad_cone, false)
                .expect("handled pair")
                .is_none());
            assert!(!tangent_pair_supported_cone(
                Some(bad_cone),
                Some(good_cylinder)
            ));
            assert!(!tangent_pair_supported_cone(
                Some(good_cylinder),
                Some(bad_cone)
            ));
            assert!(!tangent_pair_supported(Some(bad_cone), Some(good_cylinder)));
            assert!(!tangent_pair_supported(Some(good_cylinder), Some(bad_cone)));
        }
        let no_apex = MateRef::Axis {
            anchor: p(0.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
            radius: None,
            half_angle: Some(THIRTY_DEGREES),
            apex: None,
        };
        assert!(tangent_delta_cone(no_apex, good_cylinder, false)
            .expect("handled pair")
            .is_none());
        assert!(tangent_delta_cone(good_cylinder, no_apex, false)
            .expect("handled pair")
            .is_none());
        let zero_direction_cone = MateRef::Axis {
            anchor: p(0.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 0.0),
            radius: None,
            half_angle: Some(THIRTY_DEGREES),
            apex: Some(p(0.0, 0.0, 0.0)),
        };
        assert!(
            tangent_delta_cone(zero_direction_cone, good_cylinder, false)
                .expect("handled pair")
                .is_none()
        );
        for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let bad_cylinder = cylinder(p(0.0, 0.0, 5.0), p(1.0, 0.0, 0.0), radius);
            assert!(
                tangent_delta_cone(good_cone, bad_cylinder, false)
                    .expect("handled pair")
                    .is_none(),
                "{radius}"
            );
            assert!(tangent_delta_cone(bad_cylinder, good_cone, false)
                .expect("handled pair")
                .is_none());
            assert!(!tangent_pair_supported_cone(
                Some(good_cone),
                Some(bad_cylinder)
            ));
            assert!(!tangent_pair_supported_cone(
                Some(bad_cylinder),
                Some(good_cone)
            ));
        }
        let zero_direction_cylinder = MateRef::Axis {
            anchor: p(0.0, 0.0, 5.0),
            direction: p(0.0, 0.0, 0.0),
            radius: Some(1.0),
            half_angle: None,
            apex: None,
        };
        assert!(
            tangent_delta_cone(good_cone, zero_direction_cylinder, false)
                .expect("handled pair")
                .is_none()
        );
        let non_finite_anchor = MateRef::Axis {
            anchor: p(f64::NAN, 0.0, 5.0),
            direction: p(1.0, 0.0, 0.0),
            radius: Some(1.0),
            half_angle: None,
            apex: None,
        };
        assert!(tangent_delta_cone(good_cone, non_finite_anchor, false)
            .expect("handled pair")
            .is_none());
        // A radius-bearing axis with a half angle/apex is not a valid cylinder.
        let mixed_cylinder = MateRef::Axis {
            anchor: p(0.0, 0.0, 5.0),
            direction: p(1.0, 0.0, 0.0),
            radius: Some(1.0),
            half_angle: Some(THIRTY_DEGREES),
            apex: Some(p(0.0, 0.0, 0.0)),
        };
        assert!(tangent_delta_cone(good_cone, mixed_cylinder, false)
            .expect("handled pair")
            .is_none());
        assert!(!tangent_pair_supported_cone(
            Some(good_cone),
            Some(mixed_cylinder)
        ));
    }
