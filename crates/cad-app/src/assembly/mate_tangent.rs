//! Tangent mate placement delta for a cylindrical, conical or spherical B-rep
//! face and a planar B-rep face (in either selection order), two cylindrical
//! faces, two spherical faces, or a spherical and a cylindrical face (either
//! order). Two cylinders and two spheres use external tangency when not flipped
//! and internal tangency when flipped; a sphere and a cylinder are always
//! externally tangent (`r_sphere + r_cylinder`) with no other side, so a flipped
//! row returns `None`. A conical face is tangent to a plane along a ruling
//! through its apex (`mate_tangent_cone.rs`); cone/cone, cone/cylinder,
//! cone/sphere and cone/edge remain refused, like other unsupported pairs.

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

/// Whether a tangent reference pair is a plane and an axis (cylinder or cone)
/// or a sphere centre (in either order): the pairs whose `flipped` spelling
/// selects the other side of the plane. The steady-state solver keeps the
/// current side (the flip command performs the one-shot move), because the
/// opposite-current rule has no fixed point on its own; a plane/cone pair also
/// picks its tangent family from the current `dot(normal, axis)` sign. Two
/// cylinders and two spheres are **not** one-shot pairs: their external/
/// internal choice is a steady pure function of `mate.flipped` (and two sphere
/// centres are deliberate here, not an accidental plane/sphere match). A
/// sphere centre and a cylinder axis are not one-shot either: only the current
/// radial side exists and a flipped row returns `None`.
pub(crate) fn tangent_is_plane_cylinder(first: MateRef, second: MateRef) -> bool {
    matches!(
        (first, second),
        (MateRef::Face { .. }, MateRef::Axis { .. })
            | (MateRef::Axis { .. }, MateRef::Face { .. })
            | (MateRef::Face { .. }, MateRef::Center { .. })
            | (MateRef::Center { .. }, MateRef::Face { .. })
    )
}

/// Whether a resolved tangent reference pair is accepted by `MATE TANGENT`:
/// two cylinder axes, a cylinder axis and a plane, a conical axis with a known
/// half angle and apex and a plane, a sphere centre and a plane, another sphere
/// centre or a cylinder axis, in either order. An unknown/degenerate cone half
/// angle, a cone against a non-plane, two planes, edges and whole bodies are
/// refused.
pub(crate) fn tangent_pair_supported(first: Option<MateRef>, second: Option<MateRef>) -> bool {
    if super::mate_tangent_cone::tangent_pair_supported_cone(first, second) {
        return true;
    }
    matches!(
        (first, second),
        (
            Some(MateRef::Face { .. }),
            Some(MateRef::Axis {
                radius: Some(_),
                ..
            })
        ) | (
            Some(MateRef::Axis {
                radius: Some(_),
                ..
            }),
            Some(MateRef::Face { .. })
        ) | (
            Some(MateRef::Axis {
                radius: Some(_),
                ..
            }),
            Some(MateRef::Axis {
                radius: Some(_),
                ..
            })
        ) | (Some(MateRef::Face { .. }), Some(MateRef::Center { .. }))
            | (Some(MateRef::Center { .. }), Some(MateRef::Face { .. }))
            | (Some(MateRef::Center { .. }), Some(MateRef::Center { .. }))
            | (
                Some(MateRef::Center { .. }),
                Some(MateRef::Axis {
                    radius: Some(_),
                    ..
                })
            )
            | (
                Some(MateRef::Axis {
                    radius: Some(_),
                    ..
                }),
                Some(MateRef::Center { .. })
            )
    )
}

/// The current outward radial direction from a cylinder axis to a sphere centre,
/// the current centre-to-axis distance, and the external tangency target
/// `r_sphere + r_cylinder`. `None` for a conical axis (no radius), a
/// non-finite or non-positive radius, or a degenerate axis direction. When the
/// sphere centre lies on the axis, a deterministic perpendicular is used as
/// the radial direction.
fn sphere_axis_geometry(
    sphere_anchor: Point3,
    sphere_radius: f64,
    axis_anchor: Point3,
    axis_direction: Point3,
    cylinder_radius: Option<f64>,
) -> Option<(Point3, f64, f64)> {
    let sphere_radius = sphere_radius.abs();
    let cylinder_radius = cylinder_radius?.abs();
    if !sphere_radius.is_finite()
        || !cylinder_radius.is_finite()
        || sphere_radius <= 0.0
        || cylinder_radius <= 0.0
    {
        return None;
    }
    let direction = normalized(axis_direction)?;
    let separation = sub(sphere_anchor, axis_anchor);
    let along = dot(separation, direction);
    let radial_vector = sub(separation, scale(direction, along));
    let distance = radial_vector
        .x
        .hypot(radial_vector.y)
        .hypot(radial_vector.z);
    if !distance.is_finite() {
        return None;
    }
    let radial = if distance > 1e-12 {
        scale(radial_vector, 1.0 / distance)
    } else {
        // The sphere centre lies on the axis: start on a deterministic
        // perpendicular so the first tangency is solvable; every later solve
        // keeps the side the moved component now has.
        perpendicular_to(direction)?
    };
    Some((radial, distance, sphere_radius + cylinder_radius))
}

/// The placement delta for a `Tangent` mate. It accepts one planar face and one
/// cylindrical face, one planar face and one conical face, one planar face and
/// one spherical face (all three in either order), one spherical face and one
/// cylindrical face (either order), or two cylindrical or two spherical faces.
/// The **second** reference's component moves.
///
/// * A plane/cylinder, plane/cone or plane/sphere pair keeps the current side when
///   `flipped` is false and targets the opposite side when `flipped` is true
///   (`-target` of the current-side target).
/// * A plane/cone pair is solved by `mate_tangent_cone.rs` (see that module).
/// * A sphere has no direction: a plane/sphere pair is a pure translation of
///   the second component (the sphere centre or the plane anchor) along the
///   plane normal so the signed centre-to-plane distance is the sphere radius,
///   with no rotation.
/// * Two cylinders use the external distance `r1 + r2` when `flipped` is false
///   and the internal distance `|r1 - r2|` when `flipped` is true. Equal
///   radii make internal tangency degenerate (coaxial), so `flipped` returns
///   `None` for `|r1 - r2| <= 1e-12`.
/// * Two spheres also use `r1 + r2` (external) when `flipped` is false and
///   `|r1 - r2|` (internal) when `flipped` is true, with equal radii refused
///   for internal tangency for the same reason. The centre-to-centre direction
///   is kept; when the centres coincide (no direction yet) a deterministic
///   `+X` direction is used. A non-finite or non-positive radius (after taking
///   the absolute value) returns `None`.
/// * A sphere and a cylinder are externally tangent at the centre-to-axis
///   distance `r_sphere + r_cylinder`: the second component moves along the
///   radial direction from the axis to the sphere centre, keeping that radial
///   side, the axis direction and the axial position free, with no rotation.
///   When the centre lies on the axis, a deterministic perpendicular is used.
///   There is no other side, so `flipped` returns `None`. A non-finite or
///   non-positive radius, or an unknown/invalid conical half angle, returns `None`.
pub(crate) fn tangent_delta(first: MateRef, second: MateRef, flipped: bool) -> Option<Transform3> {
    if let Some(cone) = super::mate_tangent_cone::tangent_delta_cone(first, second, flipped) {
        return cone;
    }
    match (first, second) {
        (
            MateRef::Face {
                anchor: plane_anchor,
                normal: plane_normal,
            },
            MateRef::Center {
                anchor: center_anchor,
                radius,
            },
        ) => {
            let normal = normalized(plane_normal)?;
            let radius = radius.abs();
            let signed = side_distance(center_anchor, plane_anchor, normal);
            let wanted = side_target(target_distance(signed, radius), flipped);
            // The sphere is the moved component: translating its centre along
            // the plane normal by `wanted - signed` puts the signed
            // centre-to-plane distance at the radius on the wanted side.
            Some(Transform3::translation(scale(normal, wanted - signed)))
        }
        (
            MateRef::Center {
                anchor: center_anchor,
                radius,
            },
            MateRef::Face {
                anchor: plane_anchor,
                normal: plane_normal,
            },
        ) => {
            let normal = normalized(plane_normal)?;
            let radius = radius.abs();
            let signed = side_distance(center_anchor, plane_anchor, normal);
            let wanted = side_target(target_distance(signed, radius), flipped);
            // The plane is the moved component: moving its anchor by
            // `normal * (signed - wanted)` changes the signed
            // centre-to-plane distance from `signed` to `wanted`.
            Some(Transform3::translation(scale(normal, signed - wanted)))
        }
        (
            MateRef::Center {
                anchor: first_anchor,
                radius: first_radius,
            },
            MateRef::Center {
                anchor: second_anchor,
                radius: second_radius,
            },
        ) => {
            let first_radius = first_radius.abs();
            let second_radius = second_radius.abs();
            if !first_radius.is_finite()
                || !second_radius.is_finite()
                || first_radius <= 0.0
                || second_radius <= 0.0
            {
                return None;
            }
            let target = if flipped {
                let difference = (first_radius - second_radius).abs();
                if difference <= 1e-12 {
                    return None;
                }
                difference
            } else {
                first_radius + second_radius
            };
            let separation = sub(second_anchor, first_anchor);
            let distance = separation.x.hypot(separation.y).hypot(separation.z);
            if !distance.is_finite() {
                return None;
            }
            // Coincident centres have no direction yet. Use +X deterministically
            // so the first external tangency is solvable; every later solve
            // keeps the direction the moved centres now have.
            let direction = if distance <= 1e-12 {
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                }
            } else {
                Point3 {
                    x: separation.x / distance,
                    y: separation.y / distance,
                    z: separation.z / distance,
                }
            };
            Some(Transform3::translation(scale(direction, target - distance)))
        }
        (
            MateRef::Center {
                anchor: center_anchor,
                radius: sphere_radius,
            },
            MateRef::Axis {
                anchor: axis_anchor,
                direction: axis_direction,
                radius: cylinder_radius,
                ..
            },
        ) => {
            if flipped {
                return None;
            }
            let (radial, distance, target) = sphere_axis_geometry(
                center_anchor,
                sphere_radius,
                axis_anchor,
                axis_direction,
                cylinder_radius,
            )?;
            // The second reference (the cylinder axis) moves: translating its
            // anchor by `radial * (distance - target)` changes the centre-to-
            // axis distance from `distance` to `target` on the same side.
            Some(Transform3::translation(scale(radial, distance - target)))
        }
        (
            MateRef::Axis {
                anchor: axis_anchor,
                direction: axis_direction,
                radius: cylinder_radius,
                ..
            },
            MateRef::Center {
                anchor: center_anchor,
                radius: sphere_radius,
            },
        ) => {
            if flipped {
                return None;
            }
            let (radial, distance, target) = sphere_axis_geometry(
                center_anchor,
                sphere_radius,
                axis_anchor,
                axis_direction,
                cylinder_radius,
            )?;
            // The second reference (the sphere centre) moves: translating it
            // by `radial * (target - distance)` puts it at distance `target`
            // from the unmoved axis on the same radial side.
            Some(Transform3::translation(scale(radial, target - distance)))
        }
        (
            MateRef::Face {
                anchor: plane_anchor,
                normal: plane_normal,
            },
            MateRef::Axis {
                anchor: axis_anchor,
                direction: axis_direction,
                radius,
                ..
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
                ..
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
                ..
            },
            MateRef::Axis {
                anchor: second_anchor,
                direction: second_direction,
                radius: second_radius,
                ..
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
}
