//! Tangent mate placement delta for a conical B-rep face against a planar,
//! spherical or cylindrical B-rep face (either selection order).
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
//!
//! A sphere of radius `r_s` centred at `C` is tangent to the cone's lateral
//! surface when its signed distance to that surface,
//! `f = rho_c cos(theta) - u_c sin(theta)` (positive outside), equals
//! `side * r_s` with `side = +1` outside the cone and `side = -1` inside it;
//! the sign of the current `f` picks the family (`f >= -1e-12` picks `+1`)
//! and `flipped` mirrors it. With `e` the unit radial direction from the axis
//! to the centre and `d` the unit axis, the unit gradient
//! `g = cos(theta) e - sin(theta) d` changes `f` by `t` under a centre move
//! `t g`, so the sphere moves by `(side r_s - f) g` and the cone by
//! `(f - side r_s) g`. The tangency point `T = C - side r_s g` must lie on
//! the positive nappe: `u_T = dot(T - A, d) = u_c + side r_s sin(theta)` using
//! the final geometry must be non-negative, else the pair is refused. On the
//! axis (`rho_c <= 1e-12`) a deterministic perpendicular is used for `e`;
//! when the gradient move would cross the axis (the inside family), the
//! centre is moved onto the axis at the target axial station instead, keeping
//! the solve one-shot and idempotent.
//!
//! Cone/cylinder pairs are solved in `mate_tangent_cone_cylinder.rs`: the
//! unflipped external family translates the cylinder (cone first) or rotates
//! the cone about its apex and translates it onto the common tangent plane
//! (cylinder first); `flipped` is supported only for cylinder first (a fixed
//! perpendicular to the cylinder axis, idempotent), while cone first refuses
//! it because its two `v` sign choices are the same two unoriented planes.
//!
//! Cone/cone pairs are solved in `mate_tangent_cone_pair.rs`: the first cone
//! fixes the common tangent plane and contact ruling, and the second cone
//! rotates about its apex onto the plane's other side and moves its apex onto
//! that ruling. `flipped` selects the mirror tangent-plane family (`s = -1`);
//! both families are steady state and idempotent. Both half angles must be
//! strictly inside `(0, 90 degrees)` with `cos(theta) > 1e-12`; the plane/cone
//! and sphere/cone rules above keep accepting `theta = 90 degrees`.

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

/// Sphere–cone tangency geometry: the signed distance `f` from the cone
/// lateral surface to the sphere centre (positive outside), the unit radial
/// direction `e` from the axis to the centre, and the centre's axial and
/// radial coordinates relative to the apex.
struct SphereCone {
    f: f64,
    e: Point3,
    u: f64,
    rho: f64,
}

fn sphere_cone_geometry(center: Point3, direction: Point3, cone: &Cone) -> Option<SphereCone> {
    let separation = sub(center, cone.apex);
    let u = dot(separation, direction);
    let radial = sub(separation, scale(direction, u));
    let rho = radial.x.hypot(radial.y).hypot(radial.z);
    if !u.is_finite() || !rho.is_finite() {
        return None;
    }
    let e = if rho > 1e-12 {
        scale(radial, 1.0 / rho)
    } else {
        perpendicular_to(direction)?
    };
    let f = rho * cone.cos - u * cone.sin;
    if !f.is_finite() {
        return None;
    }
    Some(SphereCone { f, e, u, rho })
}

/// Placement delta for a sphere/conical-face tangent pair. `move_sphere` is
/// true when the sphere is the second (moved) reference; otherwise the cone
/// moves. `flipped` selects the other tangent family (outside <-> inside).
fn sphere_cone_delta(
    sphere_anchor: Point3,
    sphere_radius: f64,
    direction: Point3,
    half_angle: Option<f64>,
    apex: Option<Point3>,
    flipped: bool,
    move_sphere: bool,
) -> Option<Transform3> {
    let radius = sphere_radius.abs();
    if !radius.is_finite() || radius <= 0.0 {
        return None;
    }
    let axis = normalized(direction)?;
    let cone = cone_axis(None, half_angle, apex)?;
    let geometry = sphere_cone_geometry(sphere_anchor, axis, &cone)?;
    let side = if geometry.f >= -1e-12 { 1.0 } else { -1.0 };
    let side = side_target(side, flipped);
    let target = side * radius;
    let t = target - geometry.f;
    // The gradient move shifts the centre radially by `t cos(theta)`. When
    // that would cross the axis the signed radial coordinate becomes
    // negative and the radial direction flips, so the linear `f + t` formula
    // no longer holds: the closest feasible tangent centre is on the axis.
    let radial_after = geometry.rho + t * cone.cos;
    let (radial_shift, axial_shift) = if radial_after >= -1e-12 {
        (t * cone.cos, -t * cone.sin)
    } else if side < 0.0 {
        (-geometry.rho, radius / cone.sin - geometry.u)
    } else {
        return None;
    };
    let u_final = geometry.u + axial_shift;
    let u_tangent = u_final + side * radius * cone.sin;
    if !u_tangent.is_finite()
        || u_tangent < -1e-12
        || !radial_shift.is_finite()
        || !axial_shift.is_finite()
    {
        return None;
    }
    let relative = Point3 {
        x: radial_shift * geometry.e.x + axial_shift * axis.x,
        y: radial_shift * geometry.e.y + axial_shift * axis.y,
        z: radial_shift * geometry.e.z + axial_shift * axis.z,
    };
    // Moving the cone by `-relative` changes `C - A` by `relative`.
    let sign = if move_sphere { 1.0 } else { -1.0 };
    let shift = scale(relative, sign);
    Some(Transform3::translation(shift))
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

/// Whether a resolved tangent reference pair is a plane/cone, sphere/cone,
/// cone/cylinder or cone/cone pair (either selection order) with a valid
/// conical axis and, for a sphere, a valid positive radius and a tangency
/// point on the positive nappe. Cone/cylinder and cone/cone validity and
/// solvability (common tangent plane) are checked in
/// `mate_tangent_cone_cylinder.rs` and `mate_tangent_cone_pair.rs`. A conical
/// axis with no half angle/apex is refused; cone/edge and other pairs are not
/// handled here.
fn valid_cone_ref(half_angle: f64, apex: Point3) -> bool {
    half_angle.is_finite()
        && half_angle > 0.0
        && half_angle <= std::f64::consts::FRAC_PI_2
        && apex.x.is_finite()
        && apex.y.is_finite()
        && apex.z.is_finite()
}

pub(crate) fn tangent_pair_supported_cone(first: Option<MateRef>, second: Option<MateRef>) -> bool {
    if super::mate_tangent_cone_cylinder::tangent_pair_supported_cone_cylinder(first, second) {
        return true;
    }
    if super::mate_tangent_cone_pair::tangent_pair_supported_cone_pair(first, second) {
        return true;
    }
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
        (
            Some(MateRef::Center { anchor, radius }),
            Some(MateRef::Axis {
                direction,
                radius: None,
                half_angle: Some(half_angle),
                apex,
                ..
            }),
        ) => sphere_cone_delta(
            anchor,
            radius,
            direction,
            Some(half_angle),
            apex,
            false,
            false,
        )
        .is_some(),
        (
            Some(MateRef::Axis {
                direction,
                radius: None,
                half_angle: Some(half_angle),
                apex,
                ..
            }),
            Some(MateRef::Center { anchor, radius }),
        ) => sphere_cone_delta(
            anchor,
            radius,
            direction,
            Some(half_angle),
            apex,
            false,
            true,
        )
        .is_some(),
        _ => false,
    }
}

/// The placement delta for a plane/cone, sphere/cone, cone/cylinder or
/// cone/cone tangent pair. Returns `None` when the pair is neither; `Some(None)`
/// when the cone/sphere is degenerate (missing/invalid half angle,
/// missing/non-finite apex, a cylinder-style radius, a non-positive/non-finite
/// sphere radius, or a tangency point below the apex), when a cone/cylinder
/// pair is invalid or unsolvable (`h <= 1e-12` or `h < sin(theta)`), or
/// cone-first with `flipped`, when a cone/cone pair has a reference invalid
/// for that pair (a right-angle or larger cone half angle, a radius-bearing
/// axis, non-finite apex or non-normalizable direction), and `Some(Some(delta))`
/// otherwise. For plane/cone and sphere/cone, `flipped` selects the opposite
/// tangent family; for cone/cylinder, `flipped` is solved only with the
/// cylinder first (cone first refuses it); for cone/cone both families are
/// solved.
pub(crate) fn tangent_delta_cone(
    first: MateRef,
    second: MateRef,
    flipped: bool,
) -> Option<Option<Transform3>> {
    if let Some(result) =
        super::mate_tangent_cone_cylinder::tangent_delta_cone_cylinder(first, second, flipped)
    {
        return Some(result);
    }
    if let Some(result) =
        super::mate_tangent_cone_pair::tangent_delta_cone_pair(first, second, flipped)
    {
        return Some(result);
    }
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
        (
            MateRef::Center {
                anchor: sphere_anchor,
                radius: sphere_radius,
            },
            MateRef::Axis {
                direction,
                radius: None,
                half_angle: Some(half_angle),
                apex,
                ..
            },
        ) => Some(sphere_cone_delta(
            sphere_anchor,
            sphere_radius,
            direction,
            Some(half_angle),
            apex,
            flipped,
            false,
        )),
        (
            MateRef::Axis {
                direction,
                radius: None,
                half_angle: Some(half_angle),
                apex,
                ..
            },
            MateRef::Center {
                anchor: sphere_anchor,
                radius: sphere_radius,
            },
        ) => Some(sphere_cone_delta(
            sphere_anchor,
            sphere_radius,
            direction,
            Some(half_angle),
            apex,
            flipped,
            true,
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
