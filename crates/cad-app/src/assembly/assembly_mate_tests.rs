#![allow(unused_imports, unused_macros)]
use super::*;

fn direction(angle: f64) -> Point3 {
    Point3 {
        x: angle.cos(),
        y: angle.sin(),
        z: 0.0,
    }
}

fn ref_direction(reference: MateRef) -> Point3 {
    match reference {
        MateRef::Face { normal, .. } => normal,
        MateRef::Edge { direction, .. } => direction,
        MateRef::Axis { direction, .. } => direction,
        // A spherical face's centre has no direction; no direction test reads
        // a centre reference through this helper.
        MateRef::Center { .. } => Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    }
}

fn apply_point(transform: &Transform3, point: Point3) -> Point3 {
    let m = &transform.matrix;
    Point3 {
        x: m[0][0] * point.x + m[0][1] * point.y + m[0][2] * point.z + m[0][3],
        y: m[1][0] * point.x + m[1][1] * point.y + m[1][2] * point.z + m[1][3],
        z: m[2][0] * point.x + m[2][1] * point.y + m[2][2] * point.z + m[2][3],
    }
}

fn axis(anchor: Point3, direction: Point3) -> MateRef {
    MateRef::Axis {
        anchor,
        direction,
        radius: Some(3.0),
        half_angle: None,
        apex: None,
    }
}

fn center(anchor: Point3) -> MateRef {
    // Concentric ignores a sphere's radius; the tangent tests live in
    // `mate_tangent.rs`.
    MateRef::Center {
        anchor,
        radius: 1.0,
    }
}

fn is_pure_translation(transform: &Transform3) -> bool {
    let identity = Transform3::identity().matrix;
    (0..3).all(|row| {
        (0..3).all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
    })
}

fn same_transform(a: &Transform3, b: &Transform3) -> bool {
    (0..3).all(|row| {
        (0..4).all(|column| (a.matrix[row][column] - b.matrix[row][column]).abs() < 1e-9)
    })
}

/// The distance from `point` to the line through `anchor` along unit `axis`.
fn line_distance(point: Point3, anchor: Point3, axis: Point3) -> f64 {
    let delta = Point3 {
        x: point.x - anchor.x,
        y: point.y - anchor.y,
        z: point.z - anchor.z,
    };
    let along = dot(delta, axis);
    let off = Point3 {
        x: delta.x - axis.x * along,
        y: delta.y - axis.y * along,
        z: delta.z - axis.z * along,
    };
    off.x.hypot(off.y).hypot(off.z)
}

fn transform_is_identity(transform: &Transform3) -> bool {
    let identity = Transform3::identity().matrix;
    (0..3).all(|row| {
        (0..4).all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
    })
}

fn apply_direction(transform: &Transform3, vector: Point3) -> Point3 {
    let m = &transform.matrix;
    Point3 {
        x: m[0][0] * vector.x + m[0][1] * vector.y + m[0][2] * vector.z,
        y: m[1][0] * vector.x + m[1][1] * vector.y + m[1][2] * vector.z,
        z: m[2][0] * vector.x + m[2][1] * vector.y + m[2][2] * vector.z,
    }
}

#[test]
fn direction_at_angle_lands_at_the_requested_angle() {
    let reference = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    let current = direction(0.3);
    for degrees in [0.0_f64, 30.0, 90.0, 180.0] {
        let target = direction_at_angle(reference, current, degrees.to_radians())
            .expect("a target direction");
        let angle = dot(reference, target).clamp(-1.0, 1.0).acos();
        assert!((angle - degrees.to_radians()).abs() < 1e-9, "{degrees}");
    }
}

#[test]
fn a_face_angle_mate_rotates_the_second_normal_to_the_requested_angle() {
    let first = MateRef::Face {
        anchor: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        normal: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let second = MateRef::Face {
        anchor: Point3 {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        },
        normal: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    for degrees in [30.0_f64, 90.0, 180.0] {
        let delta = sub_element_delta(MateKind::Angle, Some(degrees), first, second, false)
            .expect("an angle delta");
        let rotated = apply_direction(&delta, ref_direction(second));
        let angle = dot(rotated, ref_direction(first)).clamp(-1.0, 1.0).acos();
        assert!((angle - degrees.to_radians()).abs() < 1e-9, "{degrees}");
    }
}

#[test]
fn a_face_perpendicular_mate_puts_the_second_normal_at_ninety_degrees() {
    let first = MateRef::Face {
        anchor: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        normal: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let second = MateRef::Face {
        anchor: Point3 {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        },
        normal: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let delta = sub_element_delta(MateKind::Perpendicular, None, first, second, false)
        .expect("a perpendicular delta");
    let rotated = apply_direction(&delta, ref_direction(second));
    let angle = dot(rotated, ref_direction(first)).clamp(-1.0, 1.0).acos();
    assert!((angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
}

#[test]
fn a_lock_sub_element_mate_contributes_no_delta() {
    let face = MateRef::Face {
        anchor: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        normal: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    assert!(sub_element_delta(MateKind::Lock, None, face, face, false).is_none());
    assert!(sub_element_delta(MateKind::LockRotation, None, face, face, false).is_none());
}

#[test]
fn an_edge_angle_mate_rotates_the_second_direction_to_the_requested_angle() {
    let first = MateRef::Edge {
        anchor: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        direction: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let second = MateRef::Edge {
        anchor: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        direction: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let delta = sub_element_delta(MateKind::Angle, Some(60.0), first, second, false)
        .expect("an angle delta");
    let rotated = apply_direction(&delta, ref_direction(second));
    let angle = dot(rotated, ref_direction(first)).clamp(-1.0, 1.0).acos();
    assert!((angle - 60.0_f64.to_radians()).abs() < 1e-9);
}

#[test]
fn an_axis_angle_mate_rotates_about_the_anchor_and_mirrors_when_flipped() {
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
        x: 4.0,
        y: 5.0,
        z: 6.0,
    };
    let second = axis(
        anchor,
        Point3 {
            x: 0.0,
            y: -0.6,
            z: 0.8,
        },
    );
    let delta = sub_element_delta(MateKind::Angle, Some(30.0), first, second, false)
        .expect("an axis angle delta");
    let rotated = apply_direction(&delta, ref_direction(second));
    let angle = dot(rotated, ref_direction(first)).clamp(-1.0, 1.0).acos();
    assert!((angle - 30.0_f64.to_radians()).abs() < 1e-9, "{rotated:?}");
    let moved = apply_point(&delta, anchor);
    assert!(
        (moved.x - anchor.x).abs() < 1e-9
            && (moved.y - anchor.y).abs() < 1e-9
            && (moved.z - anchor.z).abs() < 1e-9,
        "an axis angle mate only rotates about the second anchor: {moved:?}"
    );
    let settled = sub_element_delta(
        MateKind::Angle,
        Some(30.0),
        first,
        axis(anchor, rotated),
        false,
    )
    .expect("a settled axis angle delta");
    assert!(
        transform_is_identity(&settled),
        "an axis already at the angle is a steady fixed point"
    );

    let flipped = sub_element_delta(MateKind::Angle, Some(30.0), first, second, true)
        .expect("a flipped axis angle delta");
    let flipped_dir = apply_direction(&flipped, ref_direction(second));
    let flipped_angle = dot(flipped_dir, ref_direction(first))
        .clamp(-1.0, 1.0)
        .acos();
    assert!(
        (flipped_angle - 30.0_f64.to_radians()).abs() < 1e-9,
        "{flipped_dir:?}"
    );
    assert!(
        dot(rotated, flipped_dir) < 0.99,
        "the flipped axis mirrors to the other side of the first axis"
    );
    let flipped_moved = apply_point(&flipped, anchor);
    assert!(
        (flipped_moved.x - anchor.x).abs() < 1e-9
            && (flipped_moved.y - anchor.y).abs() < 1e-9
            && (flipped_moved.z - anchor.z).abs() < 1e-9,
        "the flipped axis angle mate only rotates about the second anchor: {flipped_moved:?}"
    );

    assert!(sub_element_delta(MateKind::Angle, Some(0.0), first, second, true).is_none());
    assert!(sub_element_delta(MateKind::Angle, Some(180.0), first, second, true).is_none());
    assert!(sub_element_delta(MateKind::Angle, Some(180.5), first, second, false).is_none());
    assert!(sub_element_delta(MateKind::Angle, Some(f64::NAN), first, second, false).is_none());
    assert!(sub_element_delta(MateKind::Angle, None, first, second, false).is_none());
}

fn face(normal: Point3) -> MateRef {
    MateRef::Face {
        anchor: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        normal,
    }
}

fn edge(direction: Point3) -> MateRef {
    MateRef::Edge {
        anchor: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        direction,
    }
}

#[test]
fn flipping_a_face_coincident_makes_the_normals_point_the_same_way() {
    let first = face(Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    });
    let second = face(Point3 {
        x: 0.0,
        y: 0.0,
        z: -1.0,
    });
    let not_flipped = sub_element_delta(MateKind::Coincident, None, first, second, false)
        .expect("default face delta");
    let aligned = apply_direction(&not_flipped, ref_direction(second));
    assert!(
        (dot(aligned, ref_direction(first)) + 1.0).abs() < 1e-9,
        "opposed by default"
    );

    let flipped = sub_element_delta(MateKind::Coincident, None, first, second, true)
        .expect("flipped face delta");
    let reversed = apply_direction(&flipped, ref_direction(second));
    assert!(
        (dot(reversed, ref_direction(first)) - 1.0).abs() < 1e-9,
        "the flipped face mate aligns the normals in the same direction"
    );
}

#[test]
fn flipping_an_edge_or_parallel_mate_reverses_the_target() {
    let x = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    for (kind, first, second) in [
        (MateKind::Coincident, edge(x), edge(x)),
        (MateKind::Parallel, edge(x), edge(x)),
        (MateKind::Parallel, face(x), face(x)),
    ] {
        let delta = sub_element_delta(kind, None, first, second, true)
            .unwrap_or_else(|| panic!("{kind:?} flipped delta"));
        let rotated = apply_direction(&delta, ref_direction(second));
        assert!(
            (dot(rotated, ref_direction(first)) + 1.0).abs() < 1e-9,
            "{kind:?} flipped reverses the direction"
        );
    }
}

#[test]
fn flipping_an_angle_or_perpendicular_mirrors_the_second_direction() {
    let first = face(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    let second = first;
    let cases: [(MateKind, Option<f64>, f64); 2] = [
        (MateKind::Angle, Some(45.0), 45.0),
        (MateKind::Perpendicular, None, 90.0),
    ];
    for (kind, value, degrees) in cases {
        let plain = sub_element_delta(kind, value, first, second, false).expect("plain");
        let flipped = sub_element_delta(kind, value, first, second, true).expect("flipped");
        let plain_dir = apply_direction(&plain, ref_direction(second));
        let flipped_dir = apply_direction(&flipped, ref_direction(second));
        for direction in [plain_dir, flipped_dir] {
            let angle = dot(direction, ref_direction(first)).clamp(-1.0, 1.0).acos();
            assert!((angle - degrees.to_radians()).abs() < 1e-9, "{kind:?}");
        }
        assert!(
            dot(plain_dir, flipped_dir) < 0.99,
            "{kind:?} flips to the other side"
        );
    }
    assert!(sub_element_delta(MateKind::Angle, Some(0.0), first, second, true).is_none());
    assert!(sub_element_delta(MateKind::Angle, Some(180.0), first, second, true).is_none());
}

#[test]
fn concentric_axis_mate_aligns_the_lines_and_keeps_the_axial_slide() {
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
    let second = axis(
        Point3 {
            x: 10.0,
            y: 5.0,
            z: 7.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let delta = sub_element_delta(MateKind::Concentric, None, first, second, false)
        .expect("a concentric axis delta");
    let direction = apply_direction(&delta, ref_direction(second));
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    let moved = apply_point(
        &delta,
        Point3 {
            x: 10.0,
            y: 5.0,
            z: 7.0,
        },
    );
    assert!(moved.x.abs() < 1e-9 && moved.y.abs() < 1e-9, "{moved:?}");
    assert!(
        (moved.z - 7.0).abs() < 1e-9,
        "the axial slide is kept: {moved:?}"
    );

    // Solving the same pair again is a no-op.
    let settled = axis(moved, direction);
    let again = sub_element_delta(MateKind::Concentric, None, first, settled, false)
        .expect("a settled delta");
    assert!(transform_is_identity(&again), "{again:?}");

    // The flipped orientation reverses the axis direction by 180 degrees
    // while keeping the anchor on the same line.
    let flipped = sub_element_delta(MateKind::Concentric, None, first, settled, true)
        .expect("a flipped concentric delta");
    let reversed = apply_direction(&flipped, direction);
    assert!((reversed.z + 1.0).abs() < 1e-9, "{reversed:?}");
    let flipped_anchor = apply_point(&flipped, moved);
    assert!(
        flipped_anchor.x.abs() < 1e-9 && flipped_anchor.y.abs() < 1e-9,
        "{flipped_anchor:?}"
    );
    let trace = flipped.matrix[0][0] + flipped.matrix[1][1] + flipped.matrix[2][2];
    assert!((trace + 1.0).abs() < 1e-9, "a 180-degree rotation: {trace}");
}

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
