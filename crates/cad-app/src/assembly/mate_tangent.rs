//! Tangent mate placement delta for cylindrical, conical and spherical B-rep
//! faces against planes, spheres and cylinders (either order): two cylinders
//! or spheres flip between external/internal tangency; a sphere/cylinder has
//! one external side; a cone is tangent to a plane along a ruling and to a
//! sphere on its lateral surface (`mate_tangent_cone.rs`), or to a cylinder (`mate_tangent_cone_cylinder.rs`) or another cone (`mate_tangent_cone_pair.rs`); other pairs refuse.

use super::assembly_mate::{cross, dot, normalized, rotated_about, rotation_between, MateRef};
use cad_domain::{Point3, Transform3};

pub(super) fn sub(a: Point3, b: Point3) -> Point3 {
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

/// Whether a tangent reference pair is one whose `flipped` spelling selects
/// the other side/family one-shot (the steady-state solver keeps the current
/// side and `MATEFLIP` performs the move): a plane with an axis (cylinder or
/// cone) or a sphere, or a cone with a sphere, in either order (the pairs
/// whose tangent family is derived from the current geometry); a plane/cone
/// pair also picks its family from the current `dot(normal, axis)` sign. Two
/// cylinders and two spheres keep the flag as a steady external/internal
/// choice; a sphere with a cylinder axis has only the current radial side and
/// a flipped row returns `None`.
pub(crate) fn tangent_is_plane_cylinder(first: MateRef, second: MateRef) -> bool {
    matches!(
        (first, second),
        (MateRef::Face { .. }, MateRef::Axis { .. })
            | (MateRef::Axis { .. }, MateRef::Face { .. })
            | (MateRef::Face { .. }, MateRef::Center { .. })
            | (MateRef::Center { .. }, MateRef::Face { .. })
            | (
                MateRef::Center { .. },
                MateRef::Axis {
                    radius: None,
                    half_angle: Some(_),
                    ..
                }
            )
            | (
                MateRef::Axis {
                    radius: None,
                    half_angle: Some(_),
                    ..
                },
                MateRef::Center { .. }
            )
    )
}

/// Whether a resolved tangent reference pair is accepted by `MATE TANGENT`:
/// two cylinder axes, a cylinder axis and a plane, a conical axis with a known
/// half angle and apex against a plane, a sphere, a cylinder or another cone,
/// a sphere centre and a plane, another sphere centre or a cylinder axis, in
/// either order. An unknown/degenerate cone half angle, a degenerate sphere or
/// a tangency point below the apex, a cone against an unsupported shape, two
/// planes, edges and whole bodies are refused.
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

/// The placement delta for a `Tangent` mate: a plane with a cylinder, cone or
/// sphere; a cone with a sphere or another cone; a sphere with a cylinder; or
/// two cylinders or two spheres (the first four work in either order). The **second** reference's component moves.
///
/// * A plane/cylinder, plane/cone, plane/sphere or cone/sphere pair keeps the
///   current side/family when `flipped` is false and targets the opposite one
///   when `flipped` is true; cone/cone pairs solve both families (`s = -1` for
///   `flipped`, `+1` otherwise) in `mate_tangent_cone_pair.rs`. Plane/cone and
///   cone/sphere are solved by `mate_tangent_cone.rs` (the cone/sphere pair
///   moves the sphere by `(side r_s - f) g` or the cone by `(f - side r_s) g`;
///   the tangency point must lie on the positive nappe).
/// * A plane/sphere pair is a pure translation of the second component along
///   the plane normal so the signed centre-to-plane distance is the radius.
/// * Two cylinders use `r1 + r2` when not flipped and `|r1 - r2|` when flipped
///   (equal radii refuse internal tangency as degenerate/coaxial); two spheres
///   likewise, keeping the centre line (`+X` when the centres coincide). A
///   non-finite or non-positive radius (after `abs`) returns `None`.
/// * A sphere and a cylinder are externally tangent at `r_sphere + r_cylinder`
///   along the radial direction from the axis to the centre (deterministic
///   perpendicular on the axis), keeping the radial side and axial position
///   free, with no rotation. There is no other side, so `flipped` returns
///   `None`; invalid radii or an unknown/invalid conical half angle return None.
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
