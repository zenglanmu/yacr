
#[test]
fn old_plane_cone_sphere_cone_and_cone_cylinder_rules_are_unchanged() {
    // Plane/cone: the old example still tilts the axis to dot(n, d) = 0.5 and
    // its flipped family mirrors it.
    let plane = MateRef::Face {
        anchor: p(0.0, 0.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
    };
    let apex = p(2.0, 3.0, 4.0);
    let cone_ref = cone(apex, p(0.0, 0.0, 1.0), deg(30.0));
    let plane_cone = tangent_delta(plane, cone_ref, false).expect("plane/cone delta");
    let direction = apply_direction(&plane_cone, p(0.0, 0.0, 1.0));
    assert!(near(dot(p(0.0, 0.0, 1.0), direction), 0.5), "{direction:?}");
    assert!(near(apply_point(&plane_cone, apex).z, 0.0));
    let flipped = tangent_delta(plane, cone_ref, true).expect("flipped plane/cone delta");
    let flipped_direction = apply_direction(&flipped, p(0.0, 0.0, 1.0));
    assert!(near(dot(p(0.0, 0.0, 1.0), flipped_direction), -0.5));

    // The old plane/cone and cone/plane rules still accept a right-angle cone
    // (theta = 90 degrees); only the new cone/cone pair refuses it.
    let right_angle = cone(apex, p(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_2);
    assert!(tangent_delta_cone(plane, right_angle, false)
        .expect("plane/cone is handled")
        .is_some());
    assert!(tangent_delta_cone(right_angle, plane, false)
        .expect("cone/plane is handled")
        .is_some());
    assert!(tangent_delta_cone(right_angle, plane, true)
        .expect("cone/plane is handled")
        .is_some());

    // Sphere/cone: external and inside families both remain solved.
    let sphere = MateRef::Center {
        anchor: p(10.0, 0.0, 4.0),
        radius: 2.0,
    };
    let cone_at_origin = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    assert!(tangent_delta(cone_at_origin, sphere, false).is_some());
    assert!(tangent_delta(cone_at_origin, sphere, true).is_some());
    assert!(tangent_delta(sphere, cone_at_origin, false).is_some());
    assert!(tangent_delta_cone(cone_at_origin, sphere, true)
        .expect("cone/sphere is handled")
        .is_some());

    // Cone/cylinder: both orders solved unflipped; cylinder first (cylinder,
    // cone) is solved flipped (the fixed perpendicular plane family), while
    // cone first (cone, cylinder) refuses the flip.
    let cylinder = MateRef::Axis {
        anchor: p(0.0, 0.0, 5.0),
        direction: p(1.0, 0.0, 0.0),
        radius: Some(1.0),
        half_angle: None,
        apex: None,
    };
    assert!(tangent_delta_cone(cone_at_origin, cylinder, false)
        .expect("cone/cylinder is handled")
        .is_some());
    assert!(tangent_delta_cone(cylinder, cone_at_origin, false)
        .expect("cylinder/cone is handled")
        .is_some());
    assert!(tangent_delta_cone(cone_at_origin, cylinder, true)
        .expect("cone/cylinder is handled")
        .is_none());
    assert!(tangent_delta_cone(cylinder, cone_at_origin, true)
        .expect("cylinder/cone is handled")
        .is_some());
    assert!(tangent_delta(cone_at_origin, cylinder, true).is_none());
    assert!(tangent_delta(cylinder, cone_at_origin, true).is_some());

    // Sphere/cylinder: the old external radial side is unchanged; flipped is
    // still refused.
    let sphere_cylinder = tangent_delta(cylinder, sphere, false).expect("sphere/cylinder delta");
    assert!(is_pure_translation(&sphere_cylinder));
    assert!(tangent_delta(cylinder, sphere, true).is_none());
}

#[test]
fn supported_and_flags_cover_cone_cone_pairs() {
    let first = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), deg(30.0));
    let second = cone(p(5.0, 2.0, 3.0), p(1.0, 0.0, 0.0), deg(20.0));

    assert!(tangent_pair_supported_cone(Some(first), Some(second)));
    assert!(tangent_pair_supported_cone(Some(second), Some(first)));
    assert!(tangent_pair_supported(Some(first), Some(second)));
    assert!(tangent_pair_supported(Some(second), Some(first)));

    assert!(tangent_delta(first, second, false).is_some());
    assert!(tangent_delta(second, first, false).is_some());
    assert!(tangent_delta(first, second, true).is_some());
    assert!(tangent_delta(second, first, true).is_some());
    assert!(tangent_delta_cone(first, second, true)
        .expect("the flipped cone/cone pair is handled")
        .is_some());
    assert!(tangent_delta_cone(second, first, true)
        .expect("the reverse flipped cone/cone pair is handled")
        .is_some());

    // The one-shot flip predicate is unchanged: cone/cone is a steady-state
    // family choice like two cylinders, not a plane/axis one-shot pair.
    assert!(!tangent_is_plane_cylinder(first, second));
    assert!(!tangent_is_plane_cylinder(second, first));
    let plane = MateRef::Face {
        anchor: p(0.0, 0.0, 0.0),
        normal: p(0.0, 0.0, 1.0),
    };
    assert!(tangent_is_plane_cylinder(plane, first));
    let cylinder = MateRef::Axis {
        anchor: p(0.0, 0.0, 5.0),
        direction: p(1.0, 0.0, 0.0),
        radius: Some(1.0),
        half_angle: None,
        apex: None,
    };
    assert!(!tangent_is_plane_cylinder(first, cylinder));
}
