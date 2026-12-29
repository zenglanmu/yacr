
#[test]
fn concentric_axis_mate_rejects_planar_and_face_mixed_references() {
    let x = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    let axis_ref = axis(Point3::default(), x);
    let face_ref = face(x);
    let edge_ref = edge(x);
    assert!(sub_element_delta(MateKind::Concentric, None, face_ref, face_ref, false).is_none());
    assert!(sub_element_delta(MateKind::Concentric, None, edge_ref, edge_ref, false).is_none());
    assert!(sub_element_delta(MateKind::Concentric, None, axis_ref, face_ref, false).is_none());
    assert!(sub_element_delta(MateKind::Coincident, None, axis_ref, axis_ref, false).is_some());
    assert!(sub_element_delta(MateKind::Coincident, None, edge_ref, axis_ref, false).is_some());
    assert!(sub_element_delta(MateKind::Coincident, None, axis_ref, face_ref, false).is_none());
    assert!(sub_element_delta(MateKind::Parallel, None, axis_ref, face_ref, false).is_none());
    assert!(sub_element_delta(MateKind::Parallel, None, axis_ref, edge_ref, false).is_some());
    assert!(sub_element_delta(MateKind::Parallel, None, edge_ref, axis_ref, true).is_some());
}

#[test]
fn parallel_axis_mate_rotates_only_and_flips_to_the_antiparallel_target() {
    let first = axis(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    );
    let anchor = Point3 {
        x: 10.0,
        y: 5.0,
        z: 7.0,
    };
    let second = MateRef::Axis {
        anchor,
        direction: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        radius: None,
        half_angle: None,
        apex: None,
    };
    let delta = sub_element_delta(MateKind::Parallel, None, first, second, false)
        .expect("a parallel axis delta");
    let direction = apply_direction(&delta, ref_direction(second));
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the second axis is rotated onto the first: {direction:?}"
    );
    let rotated_anchor = apply_point(&delta, anchor);
    assert!(
        (rotated_anchor.x - anchor.x).abs() < 1e-9
            && (rotated_anchor.y - anchor.y).abs() < 1e-9
            && (rotated_anchor.z - anchor.z).abs() < 1e-9,
        "parallel rotates about the second anchor without translating: {rotated_anchor:?}"
    );

    let settled = MateRef::Axis {
        anchor,
        direction,
        radius: None,
        half_angle: None,
        apex: None,
    };
    let again = sub_element_delta(MateKind::Parallel, None, first, settled, false)
        .expect("a settled parallel delta");
    assert!(transform_is_identity(&again), "{again:?}");

    let flipped = sub_element_delta(MateKind::Parallel, None, first, settled, true)
        .expect("a flipped parallel delta");
    let reversed = apply_direction(&flipped, ref_direction(settled));
    assert!((reversed.z + 1.0).abs() < 1e-9, "{reversed:?}");
    let flipped_anchor = apply_point(&flipped, anchor);
    assert!(
        (flipped_anchor.x - anchor.x).abs() < 1e-9
            && (flipped_anchor.y - anchor.y).abs() < 1e-9
            && (flipped_anchor.z - anchor.z).abs() < 1e-9,
        "{flipped_anchor:?}"
    );
    let trace = flipped.matrix[0][0] + flipped.matrix[1][1] + flipped.matrix[2][2];
    assert!((trace + 1.0).abs() < 1e-9, "a 180-degree rotation: {trace}");
}

#[test]
fn perpendicular_axis_mate_rotates_only_and_flips_to_the_opposite_perpendicular() {
    let z = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let first = axis(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        z,
    );
    let anchor = Point3 {
        x: 10.0,
        y: 5.0,
        z: 7.0,
    };
    let second = MateRef::Axis {
        anchor,
        direction: Point3 {
            x: 0.0,
            y: 0.6,
            z: 0.8,
        },
        radius: None,
        half_angle: None,
        apex: None,
    };
    let delta = sub_element_delta(MateKind::Perpendicular, None, first, second, false)
        .expect("a perpendicular axis delta");
    let direction = apply_direction(&delta, ref_direction(second));
    assert!(
        dot(direction, z).abs() < 1e-9,
        "the second axis is perpendicular to the first: {direction:?}"
    );
    assert!(
        (direction.y - 1.0).abs() < 1e-9,
        "the target is the in-plane perpendicular closest to the current direction: {direction:?}"
    );
    let rotated_anchor = apply_point(&delta, anchor);
    assert!(
        (rotated_anchor.x - anchor.x).abs() < 1e-9
            && (rotated_anchor.y - anchor.y).abs() < 1e-9
            && (rotated_anchor.z - anchor.z).abs() < 1e-9,
        "perpendicular rotates about the second anchor without translating: {rotated_anchor:?}"
    );

    let settled = MateRef::Axis {
        anchor,
        direction,
        radius: Some(3.0),
        half_angle: None,
        apex: None,
    };
    let again = sub_element_delta(MateKind::Perpendicular, None, first, settled, false)
        .expect("a settled perpendicular delta");
    assert!(transform_is_identity(&again), "{again:?}");

    let flipped = sub_element_delta(MateKind::Perpendicular, None, first, settled, true)
        .expect("a flipped perpendicular delta");
    let reversed = apply_direction(&flipped, ref_direction(settled));
    assert!(
        (reversed.y + 1.0).abs() < 1e-9,
        "the flipped axis is the opposite perpendicular direction: {reversed:?}"
    );
    assert!(
        (dot(reversed, direction) + 1.0).abs() < 1e-9,
        "the flipped axis reverses the settled direction: {reversed:?}"
    );
    assert!(
        dot(reversed, z).abs() < 1e-9,
        "the flipped axis stays perpendicular to the first: {reversed:?}"
    );
    let flipped_anchor = apply_point(&flipped, anchor);
    assert!(
        (flipped_anchor.x - anchor.x).abs() < 1e-9
            && (flipped_anchor.y - anchor.y).abs() < 1e-9
            && (flipped_anchor.z - anchor.z).abs() < 1e-9,
        "{flipped_anchor:?}"
    );

    // Collinear axes have no in-plane direction: the deterministic
    // perpendicular fallback yields a unit perpendicular direction.
    let collinear = axis(anchor, z);
    let fallback = sub_element_delta(MateKind::Perpendicular, None, first, collinear, false)
        .expect("a collinear perpendicular fallback");
    let fallback_direction = apply_direction(&fallback, z);
    assert!(
        dot(fallback_direction, z).abs() < 1e-9,
        "{fallback_direction:?}"
    );
    let unit_length = dot(fallback_direction, fallback_direction).sqrt();
    assert!((unit_length - 1.0).abs() < 1e-9, "{fallback_direction:?}");
}

#[test]
fn concentric_sphere_centres_coincide_and_land_on_an_axis_without_rotation() {
    let origin = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let axis_ref = axis(
        Point3 {
            x: 20.0,
            y: 8.0,
            z: 4.0,
        },
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    );
    let second_center = Point3 {
        x: 10.0,
        y: 5.0,
        z: 7.0,
    };

    // Sphere–sphere: the second centre lands on the first, pure translation.
    let delta = sub_element_delta(
        MateKind::Concentric,
        None,
        center(origin),
        center(second_center),
        false,
    )
    .expect("a sphere-sphere concentric delta");
    let landed = apply_point(&delta, second_center);
    assert!(
        landed.x.abs() < 1e-9 && landed.y.abs() < 1e-9 && landed.z.abs() < 1e-9,
        "the second centre lands on the first: {landed:?}"
    );
    assert!(
        is_pure_translation(&delta),
        "no rotation: {:?}",
        delta.matrix
    );
    // `flipped` has no meaning for a centre: the same translation.
    let flipped = sub_element_delta(
        MateKind::Concentric,
        None,
        center(origin),
        center(second_center),
        true,
    )
    .expect("a flipped centre delta");
    assert!(same_transform(&flipped, &delta));
    // Re-solving the settled pair is a no-op.
    let settled = sub_element_delta(
        MateKind::Concentric,
        None,
        center(origin),
        center(origin),
        false,
    )
    .expect("a settled centre delta");
    assert!(transform_is_identity(&settled), "{settled:?}");

    // Sphere first, axis second: the second axis passes through the fixed
    // centre while its origin keeps its axial coordinate.
    let delta = sub_element_delta(MateKind::Concentric, None, center(origin), axis_ref, false)
        .expect("a sphere-axis concentric delta");
    assert!(
        is_pure_translation(&delta),
        "no rotation: {:?}",
        delta.matrix
    );
    let moved_axis_anchor = apply_point(
        &delta,
        Point3 {
            x: 20.0,
            y: 8.0,
            z: 4.0,
        },
    );
    let axis_direction = Point3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    assert!(
        line_distance(origin, moved_axis_anchor, axis_direction) < 1e-9,
        "the sphere centre lies on the moved axis: {moved_axis_anchor:?}"
    );
    assert!(
        (moved_axis_anchor.y - 8.0).abs() < 1e-9
            && moved_axis_anchor.x.abs() < 1e-9
            && moved_axis_anchor.z.abs() < 1e-9,
        "the axis anchor keeps its axial slide and only moves perpendicular: {moved_axis_anchor:?}"
    );
    let flipped = sub_element_delta(MateKind::Concentric, None, center(origin), axis_ref, true)
        .expect("a flipped sphere-axis delta");
    assert!(same_transform(&flipped, &delta));
    let settled = sub_element_delta(
        MateKind::Concentric,
        None,
        center(origin),
        axis(moved_axis_anchor, axis_direction),
        false,
    )
    .expect("a settled sphere-axis delta");
    assert!(transform_is_identity(&settled), "{settled:?}");

    // Axis first, sphere second: the sphere centre moves to the closest point
    // on the fixed axis, keeping its axial coordinate.
    let delta = sub_element_delta(
        MateKind::Concentric,
        None,
        axis_ref,
        center(second_center),
        false,
    )
    .expect("an axis-sphere concentric delta");
    assert!(
        is_pure_translation(&delta),
        "no rotation: {:?}",
        delta.matrix
    );
    let landed = apply_point(&delta, second_center);
    assert!(
        line_distance(
            landed,
            Point3 {
                x: 20.0,
                y: 8.0,
                z: 4.0
            },
            axis_direction
        ) < 1e-9,
        "the sphere centre lands on the axis: {landed:?}"
    );
    assert!(
        (landed.y - 5.0).abs() < 1e-9,
        "the axial coordinate is kept (closest point): {landed:?}"
    );
    assert!(
        (dot(
            Point3 {
                x: landed.x - second_center.x,
                y: landed.y - second_center.y,
                z: landed.z - second_center.z,
            },
            axis_direction
        ))
        .abs()
            < 1e-9,
        "the move is perpendicular to the axis: {landed:?}"
    );
    let flipped = sub_element_delta(
        MateKind::Concentric,
        None,
        axis_ref,
        center(second_center),
        true,
    )
    .expect("a flipped axis-sphere delta");
    assert!(same_transform(&flipped, &delta));
    let settled = sub_element_delta(MateKind::Concentric, None, axis_ref, center(landed), false)
        .expect("a settled axis-sphere delta");
    assert!(transform_is_identity(&settled), "{settled:?}");
}

#[test]
fn concentric_centre_mates_reject_faces_edges_and_other_kinds() {
    let origin = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let sphere = center(origin);
    let face = face(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    let edge_ref = edge(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    let axis_ref = axis(
        origin,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    );
    assert!(sub_element_delta(MateKind::Concentric, None, sphere, face, false).is_none());
    assert!(sub_element_delta(MateKind::Concentric, None, face, sphere, false).is_none());
    assert!(sub_element_delta(MateKind::Concentric, None, sphere, edge_ref, false).is_none());
    assert!(sub_element_delta(MateKind::Concentric, None, edge_ref, sphere, false).is_none());
    assert!(sub_element_delta(MateKind::Concentric, None, sphere, sphere, false).is_some());
    assert!(sub_element_delta(MateKind::Coincident, None, sphere, sphere, false).is_none());
    assert!(sub_element_delta(MateKind::Parallel, None, sphere, sphere, false).is_none());
    // A spherical face and a cylindrical axis are tangent at r_sphere + r_axis.
    assert!(sub_element_delta(MateKind::Tangent, None, sphere, axis_ref, false).is_some());
    assert!(sub_element_delta(MateKind::Tangent, None, axis_ref, sphere, false).is_some());
    assert!(sub_element_delta(MateKind::Symmetric, None, sphere, sphere, false).is_none());
}
