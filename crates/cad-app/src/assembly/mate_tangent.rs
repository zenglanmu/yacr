//! Tangent mate placement delta for a cylindrical B-rep face and a planar
//! B-rep face in either selection order, or for two cylindrical B-rep faces
//! (external tangency, or internal tangency when the row is flipped). A
//! conical face's axis carries no radius and is refused (`None`), like every
//! other non-cylindrical reference.

use super::assembly_mate::{cross, dot, normalized, rotated_about, rotation_between, MateRef};
use cad_domain::{Point3, Transform3};

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}

/// A deterministic unit direction perpendicular to `reference`: `cross(reference,
/// X)` unless `reference` is nearly parallel to X, then `cross(reference, Y)`.
fn perpendicular_to(reference: Point3) -> Option<Point3> {
    let helper = if reference.x.abs() < 0.9 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    };
    normalized(cross(reference, helper))
}

/// `direction` projected perpendicular to `reference`, with a deterministic
/// fallback when the two are (nearly) parallel.
fn projected_perpendicular(direction: Point3, reference: Point3) -> Option<Point3> {
    let along = dot(direction, reference);
    if along.abs() >= 1.0 - 1e-12 {
        return perpendicular_to(reference);
    }
    let projected = sub(direction, scale(reference, along));
    normalized(projected).or_else(|| perpendicular_to(reference))
}

fn side_distance(axis_anchor: Point3, plane_anchor: Point3, plane_normal: Point3) -> f64 {
    dot(sub(axis_anchor, plane_anchor), plane_normal)
}

fn target_distance(signed: f64, radius: f64) -> f64 {
    if signed < -1e-12 {
        -radius
    } else {
        radius
    }
}

fn side_target(target: f64, flipped: bool) -> f64 {
    if flipped {
        -target
    } else {
        target
    }
}

/// Whether a tangent reference pair is a plane and a cylinder (in either
/// order): the pair whose `flipped` spelling selects the other side of the
/// plane. The steady-state solver keeps the current side for this pair (the
/// flip command performs the one-shot move to the opposite side), because the
/// opposite-current rule has no fixed point on its own.
pub(crate) fn tangent_is_plane_cylinder(first: MateRef, second: MateRef) -> bool {
    matches!(
        (first, second),
        (MateRef::Face { .. }, MateRef::Axis { .. })
            | (MateRef::Axis { .. }, MateRef::Face { .. })
    )
}

/// The placement delta for a `Tangent` mate. It accepts one planar face and one
/// cylindrical face (either order) or two cylindrical faces. The **second**
/// reference's component moves.
///
/// * A plane/cylinder pair keeps the current side when `flipped` is false and
///   targets the opposite side when `flipped` is true (`-target` of the
///   current-side target).
/// * Two cylinders use the external distance `r1 + r2` when `flipped` is false
///   and the internal distance `|r1 - r2|` when `flipped` is true. Equal
///   radii make internal tangency degenerate (coaxial), so `flipped` returns
///   `None` for `|r1 - r2| <= 1e-12`.
pub(crate) fn tangent_delta(first: MateRef, second: MateRef, flipped: bool) -> Option<Transform3> {
    match (first, second) {
        (
            MateRef::Face {
                anchor: plane_anchor,
                normal: plane_normal,
            },
            MateRef::Axis {
                anchor: axis_anchor,
                direction: axis_direction,
                radius,
            },
        ) => {
            let normal = normalized(plane_normal)?;
            let direction = normalized(axis_direction)?;
            let radius = radius?.abs();
            let target = projected_perpendicular(direction, normal)?;
            let rotation = rotation_between(direction, target)?;
            let rotated = rotated_about(axis_anchor, &rotation);
            let signed = side_distance(axis_anchor, plane_anchor, normal);
            let wanted = side_target(target_distance(signed, radius), flipped);
            let translation = Transform3::translation(scale(normal, wanted - signed));
            Some(translation.matrix_mul(&rotated))
        }
        (
            MateRef::Axis {
                anchor: axis_anchor,
                direction: axis_direction,
                radius,
            },
            MateRef::Face {
                anchor: plane_anchor,
                normal: plane_normal,
            },
        ) => {
            let normal = normalized(plane_normal)?;
            let direction = normalized(axis_direction)?;
            let radius = radius?.abs();
            let target = projected_perpendicular(normal, direction)?;
            let rotation = rotation_between(normal, target)?;
            let rotated = rotated_about(plane_anchor, &rotation);
            let signed = side_distance(axis_anchor, plane_anchor, target);
            let wanted = side_target(target_distance(signed, radius), flipped);
            // The plane is the moved component here: moving its anchor by
            // `-normal * (wanted - signed)` changes the signed axis-to-plane
            // distance from `signed` to `wanted`.
            let translation = Transform3::translation(scale(target, signed - wanted));
            Some(translation.matrix_mul(&rotated))
        }
        (
            MateRef::Axis {
                anchor: first_anchor,
                direction: first_direction,
                radius: first_radius,
            },
            MateRef::Axis {
                anchor: second_anchor,
                direction: second_direction,
                radius: second_radius,
            },
        ) => {
            let first_radius = first_radius?;
            let second_radius = second_radius?;
            let first_direction = normalized(first_direction)?;
            let rotation = rotation_between(second_direction, first_direction)?;
            // Rotating about the second anchor keeps it fixed, so the
            // translation below works on the unrotated anchor.
            let rotated = rotated_about(second_anchor, &rotation);
            let separation = sub(second_anchor, first_anchor);
            let along = dot(separation, first_direction);
            let perpendicular = sub(separation, scale(first_direction, along));
            let perpendicular_length = perpendicular
                .x
                .hypot(perpendicular.y)
                .hypot(perpendicular.z);
            let radial = if perpendicular_length < 1e-9 {
                // Coaxial or coincident axes: pick a deterministic perpendicular.
                perpendicular_to(first_direction)?
            } else {
                normalized(perpendicular)?
            };
            let distance = if flipped {
                let difference = (first_radius.abs() - second_radius.abs()).abs();
                if difference <= 1e-12 {
                    return None;
                }
                difference
            } else {
                first_radius.abs() + second_radius.abs()
            };
            let wanted = scale(radial, distance);
            let translation = Transform3::translation(sub(wanted, perpendicular));
            Some(translation.matrix_mul(&rotated))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::MateKind;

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

    fn axis(anchor: Point3, direction: Point3) -> MateRef {
        MateRef::Axis {
            anchor,
            direction,
            radius: Some(3.0),
        }
    }

    fn axis_with_radius(anchor: Point3, direction: Point3, radius: f64) -> MateRef {
        MateRef::Axis {
            anchor,
            direction,
            radius: Some(radius),
        }
    }

    /// A conical face's axis: same axis information, but no single radius.
    fn cone_axis(anchor: Point3, direction: Point3) -> MateRef {
        MateRef::Axis {
            anchor,
            direction,
            radius: None,
        }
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
        assert!(tangent_delta(face_ref, face_ref, false).is_none());
        assert!(tangent_delta(edge_ref, edge_ref, false).is_none());
        assert!(tangent_delta(face_ref, edge_ref, false).is_none());
        assert!(tangent_delta(edge_ref, axis_ref, false).is_none());
        assert!(tangent_delta(axis_ref, edge_ref, false).is_none());
        // A cone has no radius, so tangent never accepts it: cone/plane,
        // plane/cone, cone/cone and cone/cylinder (either order) are all None,
        // flipped or not.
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
}
