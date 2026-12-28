//! Unit tests for the planar, cylindrical and spherical tangent mate deltas
//! and the pairing rules in `mate_tangent.rs`.

use super::assembly_mate::{dot, MateRef};
use super::mate_tangent::{sub, tangent_delta, tangent_pair_supported};
use cad_domain::{MateKind, Point3, Transform3};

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

fn is_pure_translation(transform: &Transform3) -> bool {
    let identity = Transform3::identity().matrix;
    (0..3).all(|row| {
        (0..3)
            .all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
    })
}

fn face(anchor: Point3, normal: Point3) -> MateRef {
    MateRef::Face { anchor, normal }
}

fn axis(anchor: Point3, direction: Point3) -> MateRef {
    axis_with_radius(anchor, direction, 3.0)
}

fn axis_with_radius(anchor: Point3, direction: Point3, radius: f64) -> MateRef {
    MateRef::Axis {
        anchor,
        direction,
        radius: Some(radius),
        half_angle: None,
        apex: None,
    }
}

/// A conical face's axis: same axis information, but no single radius.
fn cone_axis(anchor: Point3, direction: Point3) -> MateRef {
    MateRef::Axis {
        anchor,
        direction,
        radius: None,
        half_angle: None,
        apex: None,
    }
}

/// A spherical face's centre and world radius.
fn center(anchor: Point3, radius: f64) -> MateRef {
    MateRef::Center { anchor, radius }
}

#[test]
fn face_then_axis_rotates_and_offsets_the_cylinder_side() {
    let plane = face(p(10.0, 10.0, 0.0), p(0.0, 1.0, 0.0));
    let cylinder = axis(p(20.0, 0.0, 0.0), unit(p(0.0, 1.0, 1.0)));
    let delta = tangent_delta(plane, cylinder, false).expect("tangent delta");
    let direction = apply_direction(&delta, unit(p(0.0, 1.0, 1.0)));
    assert!(
        (dot(direction, p(0.0, 1.0, 0.0))).abs() < 1e-9,
        "{direction:?}"
    );
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    let moved = apply_point(&delta, p(20.0, 0.0, 0.0));
    assert!(
        (moved.x - 20.0).abs() < 1e-9 && (moved.y - 7.0).abs() < 1e-9,
        "{moved:?}"
    );
    assert!((moved.z).abs() < 1e-9, "{moved:?}");

    // Re-solving is a no-op and the plane/axis slide stays free.
    let settled = axis(moved, direction);
    assert!(is_identity(
        &tangent_delta(plane, settled, false).expect("settled delta")
    ));
    let slid = axis(p(25.0, 7.0, 2.0), direction);
    assert!(is_identity(
        &tangent_delta(plane, slid, false).expect("slide delta")
    ));
}

#[test]
fn axis_then_face_rotates_and_offsets_the_plane_side() {
    let cylinder = axis(p(0.0, 20.0, 0.0), unit(p(1.0, 1.0, 0.0)));
    let plane = face(p(10.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
    let delta = tangent_delta(cylinder, plane, false).expect("tangent delta");
    let normal = apply_direction(&delta, p(1.0, 0.0, 0.0));
    assert!(
        dot(normal, p(1.0, 0.0, 0.0)) < 1.0 - 1e-6,
        "rotated: {normal:?}"
    );
    assert!(
        dot(normal, unit(p(1.0, 1.0, 0.0))).abs() < 1e-9,
        "{normal:?}"
    );
    let moved = apply_point(&delta, p(10.0, 0.0, 0.0));
    let signed = dot(sub(p(0.0, 20.0, 0.0), moved), normal);
    assert!((signed + 3.0).abs() < 1e-9, "distance = radius: {signed}");

    // Re-solving is a no-op and sliding along the axis/in-plane keeps it.
    assert!(is_identity(
        &tangent_delta(cylinder, face(moved, normal), false).expect("settled delta")
    ));
    let slid_anchor = p(
        moved.x + unit(p(1.0, 1.0, 0.0)).x * 2.0,
        moved.y + unit(p(1.0, 1.0, 0.0)).y * 2.0,
        moved.z + 3.0,
    );
    assert!(is_identity(
        &tangent_delta(cylinder, face(slid_anchor, normal), false).expect("slide delta")
    ));
}

#[test]
fn parallel_axis_and_normal_use_the_deterministic_perpendicular_fallback() {
    let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let cylinder = axis(p(0.0, 0.0, 5.0), p(0.0, 0.0, 1.0));
    let delta = tangent_delta(plane, cylinder, false).expect("degenerate delta");
    let direction = apply_direction(&delta, p(0.0, 0.0, 1.0));
    assert!(direction.z.abs() < 1e-9, "{direction:?}");
    let moved = apply_point(&delta, p(0.0, 0.0, 5.0));
    assert!((moved.z - 3.0).abs() < 1e-9, "{moved:?}");

    let reverse = tangent_delta(cylinder, plane, false).expect("reverse degenerate delta");
    let normal = apply_direction(&reverse, p(0.0, 0.0, 1.0));
    assert!(normal.z.abs() < 1e-9, "{normal:?}");
    let moved_plane = apply_point(&reverse, p(0.0, 0.0, 0.0));
    let signed = dot(sub(p(0.0, 0.0, 5.0), moved_plane), normal);
    assert!((signed - 3.0).abs() < 1e-9, "{signed}");
}

#[test]
fn two_axes_rotate_parallel_offset_to_radius_sum_and_keep_slides() {
    let first = axis_with_radius(p(0.0, 0.0, 0.0), unit(p(0.0, 0.0, 1.0)), 2.0);
    let second = axis_with_radius(p(3.0, 4.0, 7.0), unit(p(1.0, 0.0, 0.0)), 5.0);
    let delta = tangent_delta(first, second, false).expect("tangent delta");
    // The second axis points at the first direction after rotating about
    // its own anchor, which the rotation keeps fixed.
    let direction = apply_direction(&delta, p(1.0, 0.0, 0.0));
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    let moved = apply_point(&delta, p(3.0, 4.0, 7.0));
    assert!((moved.x - 4.2).abs() < 1e-9, "{moved:?}");
    assert!((moved.y - 5.6).abs() < 1e-9, "{moved:?}");
    assert!(
        (moved.z - 7.0).abs() < 1e-9,
        "the axial slide is kept: {moved:?}"
    );
    let distance = (moved.x * moved.x + moved.y * moved.y).sqrt();
    assert!((distance - 7.0).abs() < 1e-9, "{distance}");

    // Re-solving is a no-op and the axial slide stays free.
    let settled = axis_with_radius(moved, direction, 5.0);
    assert!(is_identity(
        &tangent_delta(first, settled, false).expect("settled delta")
    ));
    let slid = axis_with_radius(p(4.2, 5.6, 12.5), direction, 5.0);
    assert!(is_identity(
        &tangent_delta(first, slid, false).expect("slide delta")
    ));
}

#[test]
fn two_coaxial_axes_use_the_deterministic_perpendicular_fallback() {
    let first = axis_with_radius(p(0.0, 0.0, 0.0), unit(p(0.0, 0.0, 1.0)), 2.0);
    let second = axis_with_radius(p(0.0, 0.0, 5.0), unit(p(0.0, 0.0, 1.0)), 3.0);
    let delta = tangent_delta(first, second, false).expect("degenerate delta");
    let moved = apply_point(&delta, p(0.0, 0.0, 5.0));
    assert!(
        moved.x.abs() < 1e-9 && (moved.y - 5.0).abs() < 1e-9 && (moved.z - 5.0).abs() < 1e-9,
        "{moved:?}"
    );
    let settled = axis_with_radius(moved, p(0.0, 0.0, 1.0), 3.0);
    assert!(is_identity(
        &tangent_delta(first, settled, false).expect("settled delta")
    ));
}

#[test]
fn tangent_delta_rejects_other_reference_pairs() {
    let x = p(1.0, 0.0, 0.0);
    let face_ref = face(p(0.0, 0.0, 0.0), x);
    let edge_ref = MateRef::Edge {
        anchor: p(0.0, 0.0, 0.0),
        direction: x,
    };
    let axis_ref = axis(p(0.0, 0.0, 0.0), x);
    let cone_ref = cone_axis(p(0.0, 0.0, 0.0), x);
    let center_ref = center(p(0.0, 0.0, 5.0), 3.0);
    assert!(tangent_delta(face_ref, face_ref, false).is_none());
    assert!(tangent_delta(edge_ref, edge_ref, false).is_none());
    assert!(tangent_delta(face_ref, edge_ref, false).is_none());
    assert!(tangent_delta(edge_ref, axis_ref, false).is_none());
    assert!(tangent_delta(axis_ref, edge_ref, false).is_none());
    // A plane and a sphere centre are a tangent pair in either order.
    assert!(tangent_delta(face_ref, center_ref, false).is_some());
    assert!(tangent_delta(center_ref, face_ref, false).is_some());
    assert!(tangent_delta(face_ref, center_ref, true).is_some());
    assert!(tangent_delta(center_ref, face_ref, true).is_some());
    // Two sphere centres are a tangent pair: external tangency on the
    // current centre line (both orders work), internal tangency for
    // unequal radii, and a coincident equal pair still has a deterministic
    // external solution.
    let other_center = center(p(10.0, 0.0, 0.0), 2.0);
    assert!(tangent_delta(center_ref, other_center, false).is_some());
    assert!(tangent_delta(other_center, center_ref, false).is_some());
    assert!(tangent_delta(center_ref, center_ref, false).is_some());
    // Equal radii have no internal sphere tangency.
    assert!(tangent_delta(center_ref, center_ref, true).is_none());
    // A sphere centre and a cylinder axis are externally tangent in
    // either order on the current radial side; a flipped spelling has no
    // other side and is refused. A conical axis has no radius, and a
    // centre with an edge is refused.
    assert!(tangent_delta(center_ref, axis_ref, false).is_some());
    assert!(tangent_delta(axis_ref, center_ref, false).is_some());
    assert!(tangent_delta(center_ref, axis_ref, true).is_none());
    assert!(tangent_delta(axis_ref, center_ref, true).is_none());
    assert!(tangent_pair_supported(Some(center_ref), Some(axis_ref)));
    assert!(tangent_pair_supported(Some(axis_ref), Some(center_ref)));
    assert!(tangent_delta(center(p(0.0, 0.0, 5.0), 0.0), axis_ref, false).is_none());
    assert!(tangent_delta(center(p(0.0, 0.0, 5.0), f64::NAN), axis_ref, false).is_none());
    assert!(tangent_delta(
        center(p(0.0, 0.0, 5.0), 2.0),
        axis_with_radius(p(0.0, 0.0, 0.0), x, 0.0),
        false
    )
    .is_none());
    assert!(tangent_delta(center_ref, cone_ref, false).is_none());
    assert!(tangent_delta(cone_ref, center_ref, false).is_none());
    assert!(tangent_delta(center_ref, edge_ref, false).is_none());
    assert!(tangent_delta(edge_ref, center_ref, false).is_none());
    // A conical axis with no known half angle/apex is refused: cone/plane,
    // plane/cone, cone/cone and cone/cylinder (either order) are all None,
    // flipped or not. A cone with a valid half angle and apex is solved in
    // `mate_tangent_cone`.
    assert!(tangent_delta(face_ref, cone_ref, false).is_none());
    assert!(tangent_delta(cone_ref, face_ref, false).is_none());
    assert!(tangent_delta(cone_ref, cone_ref, false).is_none());
    assert!(tangent_delta(axis_ref, cone_ref, false).is_none());
    assert!(tangent_delta(cone_ref, axis_ref, false).is_none());
    assert!(tangent_delta(face_ref, cone_ref, true).is_none());
    assert!(tangent_delta(axis_ref, cone_ref, true).is_none());
    assert_eq!(MateKind::Tangent.token(), "tangent");
}

#[test]
fn flipped_plane_axis_tangent_targets_the_opposite_side() {
    let plane = face(p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0));
    let cylinder = axis_with_radius(p(5.0, 4.0, 0.0), p(1.0, 0.0, 0.0), 3.0);

    let unflipped = tangent_delta(plane, cylinder, false).expect("unflipped delta");
    let moved = apply_point(&unflipped, p(5.0, 4.0, 0.0));
    assert!((moved.y - 3.0).abs() < 1e-9, "{moved:?}");

    let flipped = tangent_delta(plane, cylinder, true).expect("flipped delta");
    let moved = apply_point(&flipped, p(5.0, 4.0, 0.0));
    assert!((moved.y + 3.0).abs() < 1e-9, "{moved:?}");

    // In the reverse order the plane moves, and the signed axis-to-plane
    // distance lands on the opposite side as well.
    let reverse = tangent_delta(cylinder, plane, true).expect("flipped reverse delta");
    let moved_plane = apply_point(&reverse, p(0.0, 0.0, 0.0));
    let normal = apply_direction(&reverse, p(0.0, 1.0, 0.0));
    let signed = dot(sub(p(5.0, 4.0, 0.0), moved_plane), normal);
    assert!((signed + 3.0).abs() < 1e-9, "{signed}");
}

#[test]
fn flipped_cylinder_cylinder_tangent_uses_the_radius_difference() {
    let first = axis_with_radius(p(0.0, 0.0, 0.0), unit(p(0.0, 0.0, 1.0)), 3.0);
    let second = axis_with_radius(p(5.0, 0.0, 2.0), unit(p(1.0, 0.0, 0.0)), 1.0);

    let delta = tangent_delta(first, second, true).expect("internal delta");
    let direction = apply_direction(&delta, p(1.0, 0.0, 0.0));
    assert!((direction.z - 1.0).abs() < 1e-9, "{direction:?}");
    let moved = apply_point(&delta, p(5.0, 0.0, 2.0));
    assert!((moved.x - 2.0).abs() < 1e-9, "{moved:?}");
    assert!(
        moved.y.abs() < 1e-9 && (moved.z - 2.0).abs() < 1e-9,
        "the axial slide is kept: {moved:?}"
    );

    // Settling the internal tangency again is a no-op.
    let settled = axis_with_radius(moved, direction, 1.0);
    assert!(is_identity(
        &tangent_delta(first, settled, true).expect("settled internal delta")
    ));

    // The unflipped spelling still uses the external radius sum.
    let external = tangent_delta(first, second, false).expect("external delta");
    let moved_external = apply_point(&external, p(5.0, 0.0, 2.0));
    assert!((moved_external.x - 4.0).abs() < 1e-9, "{moved_external:?}");
}

#[test]
fn flipped_equal_radius_cylinders_have_no_internal_tangent() {
    let first = axis_with_radius(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 3.0);
    let second = axis_with_radius(p(5.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 3.0);
    assert!(tangent_delta(first, second, true).is_none());
    assert!(tangent_delta(first, second, false).is_some());
}

#[test]
fn face_then_center_moves_the_sphere_to_the_current_side_without_rotation() {
    let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let sphere = center(p(2.0, 3.0, 10.0), 3.0);
    let delta = tangent_delta(plane, sphere, false).expect("tangent delta");
    let moved = apply_point(&delta, p(2.0, 3.0, 10.0));
    assert!(
        (moved.x - 2.0).abs() < 1e-9
            && (moved.y - 3.0).abs() < 1e-9
            && (moved.z - 3.0).abs() < 1e-9,
        "the sphere centre lands at distance = radius on the current side: {moved:?}"
    );
    assert!(
        is_pure_translation(&delta),
        "the sphere tangent adds no rotation: {:?}",
        delta.matrix
    );
    // Re-solving is a no-op and the in-plane slide stays free.
    let settled = center(moved, 3.0);
    assert!(is_identity(
        &tangent_delta(plane, settled, false).expect("settled delta")
    ));
    let slid = center(p(7.0, -4.0, 3.0), 3.0);
    assert!(is_identity(
        &tangent_delta(plane, slid, false).expect("slide delta")
    ));

    // A flipped plane/sphere tangent targets the opposite side.
    let flipped = tangent_delta(plane, sphere, true).expect("flipped delta");
    let moved_flipped = apply_point(&flipped, p(2.0, 3.0, 10.0));
    assert!(
        (moved_flipped.z + 3.0).abs() < 1e-9,
        "the flipped delta targets the opposite side: {moved_flipped:?}"
    );
}

#[test]
fn center_then_face_moves_the_plane_to_the_current_side_without_rotation() {
    let sphere = center(p(2.0, 3.0, 10.0), 3.0);
    let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
    let delta = tangent_delta(sphere, plane, false).expect("tangent delta");
    let moved_anchor = apply_point(&delta, p(0.0, 0.0, 0.0));
    assert!(
        moved_anchor.x.abs() < 1e-9
            && moved_anchor.y.abs() < 1e-9
            && (moved_anchor.z - 7.0).abs() < 1e-9,
        "the plane moves so the centre-to-plane distance is the radius: {moved_anchor:?}"
    );
    let normal = apply_direction(&delta, p(0.0, 0.0, 1.0));
    assert!((normal.z - 1.0).abs() < 1e-9, "{normal:?}");
    let signed = dot(sub(p(2.0, 3.0, 10.0), moved_anchor), normal);
    assert!((signed - 3.0).abs() < 1e-9, "{signed}");
    assert!(
        is_pure_translation(&delta),
        "the plane tangent adds no rotation: {:?}",
        delta.matrix
    );

    // Re-solving is a no-op and the in-plane slide stays free.
    let settled = face(moved_anchor, normal);
    assert!(is_identity(
        &tangent_delta(sphere, settled, false).expect("settled delta")
    ));
    let slid = face(p(5.0, -6.0, 7.0), normal);
    assert!(is_identity(
        &tangent_delta(sphere, slid, false).expect("slide delta")
    ));

    // A flipped sphere/plane tangent moves the plane to the other side.
    let flipped = tangent_delta(sphere, plane, true).expect("flipped delta");
    let moved_flipped = apply_point(&flipped, p(0.0, 0.0, 0.0));
    let normal = apply_direction(&flipped, p(0.0, 0.0, 1.0));
    let signed = dot(sub(p(2.0, 3.0, 10.0), moved_flipped), normal);
    assert!(
        (signed + 3.0).abs() < 1e-9,
        "the flipped plane lands on the other side: {moved_flipped:?}, {signed}"
    );
}

#[test]
fn two_spheres_move_along_the_centre_line_to_sum_and_difference() {
    let first = center(p(0.0, 0.0, 0.0), 3.0);
    let second = center(p(10.0, 0.0, 0.0), 2.0);

    let external = tangent_delta(first, second, false).expect("external delta");
    assert!(is_pure_translation(&external));
    let moved = apply_point(&external, p(10.0, 0.0, 0.0));
    assert!(
        (moved.x - 5.0).abs() < 1e-9 && moved.y.abs() < 1e-9 && moved.z.abs() < 1e-9,
        "external tangency puts the centre at r1 + r2 on the same line: {moved:?}"
    );
    let settled = center(moved, 2.0);
    assert!(is_identity(
        &tangent_delta(first, settled, false).expect("settled external delta")
    ));

    let internal = tangent_delta(first, second, true).expect("internal delta");
    let moved_internal = apply_point(&internal, p(10.0, 0.0, 0.0));
    assert!(
        (moved_internal.x - 1.0).abs() < 1e-9
            && moved_internal.y.abs() < 1e-9
            && moved_internal.z.abs() < 1e-9,
        "internal tangency puts the centre at |r1 - r2|: {moved_internal:?}"
    );
    let settled_internal = center(moved_internal, 2.0);
    assert!(is_identity(
        &tangent_delta(first, settled_internal, true).expect("settled internal delta")
    ));
}

#[test]
fn two_spheres_use_plus_x_when_their_centres_coincide() {
    let first = center(p(0.0, 0.0, 0.0), 3.0);
    let second = center(p(0.0, 0.0, 0.0), 2.0);
    let external = tangent_delta(first, second, false).expect("coincident external delta");
    let moved = apply_point(&external, p(0.0, 0.0, 0.0));
    assert!(
        (moved.x - 5.0).abs() < 1e-9 && moved.y.abs() < 1e-9 && moved.z.abs() < 1e-9,
        "{moved:?}"
    );
    let internal = tangent_delta(first, second, true).expect("coincident internal delta");
    let moved_internal = apply_point(&internal, p(0.0, 0.0, 0.0));
    assert!(
        (moved_internal.x - 1.0).abs() < 1e-9
            && moved_internal.y.abs() < 1e-9
            && moved_internal.z.abs() < 1e-9,
        "{moved_internal:?}"
    );
}

#[test]
fn two_equal_radius_spheres_have_no_internal_tangent_and_bad_radii_refuse() {
    let first = center(p(0.0, 0.0, 0.0), 3.0);
    let second = center(p(10.0, 0.0, 0.0), 3.0);
    assert!(tangent_delta(first, second, false).is_some());
    assert!(tangent_delta(first, second, true).is_none());
    assert!(tangent_delta(first, center(p(10.0, 0.0, 0.0), 0.0), false).is_none());
    assert!(tangent_delta(first, center(p(10.0, 0.0, 0.0), f64::NAN), false).is_none());
    assert!(tangent_delta(center(p(0.0, 0.0, 0.0), f64::INFINITY), second, false).is_none());
    assert!(tangent_delta(first, center(p(f64::NAN, 0.0, 0.0), 2.0), false).is_none());
}

#[test]
fn sphere_axis_tangent_moves_to_the_radius_sum_on_the_current_side() {
    let sphere = center(p(10.0, 0.0, 5.0), 2.0);
    let cylinder = axis_with_radius(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 3.0);

    // Sphere first: the cylinder axis moves to x = 5 (distance 5, +X side).
    let moved_axis = tangent_delta(sphere, cylinder, false).expect("sphere/axis delta");
    assert!(is_pure_translation(&moved_axis));
    let moved = apply_point(&moved_axis, p(0.0, 0.0, 0.0));
    assert!(
        (moved.x - 5.0).abs() < 1e-9 && moved.y.abs() < 1e-9 && moved.z.abs() < 1e-9,
        "{moved:?}"
    );
    // Re-solving is a no-op and the axial slide stays free.
    let settled = axis_with_radius(moved, p(0.0, 0.0, 1.0), 3.0);
    assert!(is_identity(
        &tangent_delta(sphere, settled, false).expect("settled delta")
    ));
    let slid = axis_with_radius(p(5.0, 0.0, 12.0), p(0.0, 0.0, 1.0), 3.0);
    assert!(is_identity(
        &tangent_delta(sphere, slid, false).expect("slide delta")
    ));

    // Axis first: the sphere centre moves to x = 5 at the same z.
    let moved_center = tangent_delta(cylinder, sphere, false).expect("axis/sphere delta");
    assert!(is_pure_translation(&moved_center));
    let moved = apply_point(&moved_center, p(10.0, 0.0, 5.0));
    assert!(
        (moved.x - 5.0).abs() < 1e-9 && moved.y.abs() < 1e-9 && (moved.z - 5.0).abs() < 1e-9,
        "{moved:?}"
    );

    // A centre on the axis uses perpendicular_to(+Z) = +Y deterministically.
    let on_axis = center(p(0.0, 0.0, 5.0), 2.0);
    let moved_axis = tangent_delta(on_axis, cylinder, false).expect("degenerate delta");
    let moved = apply_point(&moved_axis, p(0.0, 0.0, 0.0));
    assert!(
        moved.x.abs() < 1e-9 && (moved.y + 5.0).abs() < 1e-9 && moved.z.abs() < 1e-9,
        "{moved:?}"
    );
    let moved_center =
        tangent_delta(cylinder, on_axis, false).expect("degenerate reverse delta");
    let moved = apply_point(&moved_center, p(0.0, 0.0, 5.0));
    assert!(
        moved.x.abs() < 1e-9 && (moved.y - 5.0).abs() < 1e-9 && (moved.z - 5.0).abs() < 1e-9,
        "{moved:?}"
    );
}
