//! Tangent mate placement delta for a conical B-rep face and a planar B-rep
//! face (either selection order).
//!
//! A plane is tangent to a cone along one ruling exactly when the plane passes
//! through the cone apex `A` and its unit normal `n` satisfies
//! `dot(n, d) = side * sin(theta)` with the unit cone axis `d`, the half angle
//! `theta` in `(0, 90 degrees]` and `side in {+1, -1}` choosing one of the two
//! mirror-image tangent families. The sign of the current `dot(n, d)` picks the
//! family (a zero or numerically tiny value picks `+1`); `flipped` mirrors it.
//!
//! * Plane first (a moving cone): rotate the axis about the apex so it matches
//!   `side * sin * n + cos * u` (`u` the axis component perpendicular to the
//!   plane), then translate the apex along `n` onto the plane.
//! * Cone first (a moving plane): rotate the plane normal about its anchor to
//!   `side * sin * d + cos * u` (`u` the normal component perpendicular to the
//!   axis), then translate the plane along the new normal so it passes through
//!   the apex.
//!
//! Both moves keep the apex (plane first) or the plane anchor (cone first)
//! fixed while rotating, use `Transform3`'s `translation * rotated_about`
//! convention and are idempotent at the solved state. The cone must carry
//! `radius: None`, a valid finite half angle and a finite world apex; anything
//! else is refused.

use super::assembly_mate::{dot, normalized, rotated_about, rotation_between, MateRef};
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
    normalized(super::assembly_mate::cross(reference, helper))
}

fn side_target(target: f64, flipped: bool) -> f64 {
    if flipped {
        -target
    } else {
        target
    }
}

/// The validated conical axis: apex and the halves of the half angle.
struct Cone {
    apex: Point3,
    sin: f64,
    cos: f64,
}

/// Validate a conical `Axis` reference (`radius: None`, finite half angle in
/// `(0, 90 degrees]` with `sin > 0` and `cos >= 0`, finite world apex).
fn cone_axis(radius: Option<f64>, half_angle: Option<f64>, apex: Option<Point3>) -> Option<Cone> {
    if radius.is_some() {
        return None;
    }
    let angle = half_angle.filter(|angle| angle.is_finite())?;
    if angle <= 0.0 {
        return None;
    }
    if angle > std::f64::consts::FRAC_PI_2 {
        return None;
    }
    let (sin, cos) = angle.sin_cos();
    if !sin.is_finite() || !cos.is_finite() || sin <= 0.0 || cos < 0.0 {
        return None;
    }
    let apex = apex?;
    if !apex.x.is_finite() || !apex.y.is_finite() || !apex.z.is_finite() {
        return None;
    }
    Some(Cone { apex, sin, cos })
}

/// The tangent family for the current geometry: `+1` when the axis points to
/// the positive side of the plane normal (a zero or tiny dot counts as `+1`),
/// `-1` otherwise; `flipped` mirrors to the other family.
fn cone_side(normal: Point3, axis: Point3, flipped: bool) -> f64 {
    let base = if dot(normal, axis) >= -1e-12 {
        1.0
    } else {
        -1.0
    };
    side_target(base, flipped)
}

/// Plane first, a moving cone: rotate the axis about the apex, then put the
/// apex on the plane.
#[allow(clippy::too_many_arguments)]
fn plane_cone_delta(
    plane_anchor: Point3,
    plane_normal: Point3,
    direction: Point3,
    radius: Option<f64>,
    half_angle: Option<f64>,
    apex: Option<Point3>,
    flipped: bool,
) -> Option<Transform3> {
    let normal = normalized(plane_normal)?;
    let direction = normalized(direction)?;
    let cone = cone_axis(radius, half_angle, apex)?;
    let side = cone_side(normal, direction, flipped);
    let along = dot(normal, direction);
    let perpendicular = sub(direction, scale(normal, along));
    let u = normalized(perpendicular).or_else(|| perpendicular_to(normal))?;
    let target = normalized(Point3 {
        x: normal.x * side * cone.sin + u.x * cone.cos,
        y: normal.y * side * cone.sin + u.y * cone.cos,
        z: normal.z * side * cone.sin + u.z * cone.cos,
    })?;
    let rotation = rotation_between(direction, target)?;
    let rotated = rotated_about(cone.apex, &rotation);
    let signed = dot(sub(cone.apex, plane_anchor), normal);
    let translation = Transform3::translation(scale(normal, -signed));
    Some(translation.matrix_mul(&rotated))
}

/// Cone first, a moving plane: rotate the plane normal about the plane anchor,
/// then move the plane along the new normal until it passes through the apex.
#[allow(clippy::too_many_arguments)]
fn cone_plane_delta(
    plane_anchor: Point3,
    plane_normal: Point3,
    direction: Point3,
    radius: Option<f64>,
    half_angle: Option<f64>,
    apex: Option<Point3>,
    flipped: bool,
) -> Option<Transform3> {
    let normal = normalized(plane_normal)?;
    let direction = normalized(direction)?;
    let cone = cone_axis(radius, half_angle, apex)?;
    let side = cone_side(normal, direction, flipped);
    let along = dot(normal, direction);
    let perpendicular = sub(normal, scale(direction, along));
    let u = normalized(perpendicular).or_else(|| perpendicular_to(direction))?;
    let target = normalized(Point3 {
        x: direction.x * side * cone.sin + u.x * cone.cos,
        y: direction.y * side * cone.sin + u.y * cone.cos,
        z: direction.z * side * cone.sin + u.z * cone.cos,
    })?;
    let rotation = rotation_between(normal, target)?;
    let rotated = rotated_about(plane_anchor, &rotation);
    let signed = dot(target, sub(cone.apex, plane_anchor));
    let translation = Transform3::translation(scale(target, signed));
    Some(translation.matrix_mul(&rotated))
}

/// Whether a resolved tangent reference pair is a planar face and a conical
/// axis with a known half angle and apex (either selection order). A conical
/// axis with no half angle/apex is refused; cone/cone, cone/cylinder,
/// cone/sphere and cone/edge are not handled here.
fn valid_cone_ref(half_angle: f64, apex: Point3) -> bool {
    half_angle.is_finite()
        && half_angle > 0.0
        && half_angle <= std::f64::consts::FRAC_PI_2
        && apex.x.is_finite()
        && apex.y.is_finite()
        && apex.z.is_finite()
}

pub(crate) fn tangent_pair_supported_cone(first: Option<MateRef>, second: Option<MateRef>) -> bool {
    match (first, second) {
        (
            Some(MateRef::Face { .. }),
            Some(MateRef::Axis {
                radius: None,
                half_angle: Some(half_angle),
                apex: Some(apex),
                ..
            }),
        )
        | (
            Some(MateRef::Axis {
                radius: None,
                half_angle: Some(half_angle),
                apex: Some(apex),
                ..
            }),
            Some(MateRef::Face { .. }),
        ) => valid_cone_ref(half_angle, apex),
        _ => false,
    }
}

/// The placement delta for a plane/cone tangent pair. Returns `None` when the
/// pair is not a planar face and a conical axis; `Some(None)` when the cone is
/// degenerate (missing/invalid half angle, missing/non-finite apex, or a
/// cylinder-style radius) and `Some(Some(delta))` otherwise. `flipped` selects
/// the opposite tangent family.
pub(crate) fn tangent_delta_cone(
    first: MateRef,
    second: MateRef,
    flipped: bool,
) -> Option<Option<Transform3>> {
    match (first, second) {
        (
            MateRef::Face {
                anchor: plane_anchor,
                normal: plane_normal,
            },
            MateRef::Axis {
                direction,
                radius,
                half_angle: Some(half_angle),
                apex,
                ..
            },
        ) => Some(plane_cone_delta(
            plane_anchor,
            plane_normal,
            direction,
            radius,
            Some(half_angle),
            apex,
            flipped,
        )),
        (
            MateRef::Axis {
                direction,
                radius,
                half_angle: Some(half_angle),
                apex,
                ..
            },
            MateRef::Face {
                anchor: plane_anchor,
                normal: plane_normal,
            },
        ) => Some(cone_plane_delta(
            plane_anchor,
            plane_normal,
            direction,
            radius,
            Some(half_angle),
            apex,
            flipped,
        )),
        _ => None,
    }
}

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

        // A valid cone/plane pair is supported in either order; other shapes
        // are not handled here.
        let cone = cone_axis_ref(apex, p(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_6);
        assert!(tangent_pair_supported_cone(Some(plane), Some(cone)));
        assert!(tangent_pair_supported_cone(Some(cone), Some(plane)));
        let other_plane = face(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        assert!(tangent_delta_cone(plane, other_plane, false).is_none());
        assert!(tangent_delta_cone(cone, cone, false).is_none());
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
}
