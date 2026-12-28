//! Tangent mate placement delta for two conical B-rep faces (either selection
//! order), with two common tangent-plane families selected by `flipped`.
//!
//! Fix the first cone `C1` with apex `A1`, unit axis `d1` and half angle
//! `theta1` in `(0, 90 degrees)`. For `s = -1` when `flipped` and `s = +1`
//! otherwise, let `w1` be the deterministic unit direction perpendicular to
//! `d1` and set
//!
//! * `n = s sin(theta1) d1 + cos(theta1) w1` (unit,
//!   `dot(n, d1) = s sin(theta1)`), the normal of the common tangent plane
//!   `P: n . (x - A1) = 0`;
//! * `r1 = normalize(d1 - dot(d1, n) n)`, the contact ruling of `C1` in `P`
//!   (`dot(n, r1) = 0`, `dot(d1, r1) = cos(theta1) > 0`, so it points along the
//!   positive nappe);
//! * `d2' = -s sin(theta2) n + cos(theta2) r1` (unit, `dot(n, d2') = -s
//!   sin(theta2)`), the target axis of `C2`; its own contact ruling in `P` is
//!   `r1` again;
//! * `t = dot(A2 - A1, r1)` when `t > 1e-9`, otherwise `t = 1.0`, and
//!   `A2' = A1 + t r1`, the target apex of `C2` on the contact ruling of `C1`.
//!
//! `P` is tangent to `C1` along the ruling `A1 + lambda r1` (the cone lies on
//! the side where `dot(n, x - A1)` has the sign of `s`) and to `C2` along the
//! ruling `A2' + lambda r1`, whose cone lies on the opposite side because
//! `dot(n, d2') = -s sin(theta2)` has the other sign. Both rulings are the
//! same line and `t > 0` puts `A2'` on the positive nappe of `C1`, so the two
//! cone surfaces touch along the ray from `A2'` forward. `A2'` is the closest
//! point of that ruling to the current `A2` when the projection is positive,
//! else one unit down the ruling; re-solving the settled pair with the same
//! `flipped` keeps the same `t` and is the identity.
//!
//! The delta moves the **second** reference's component: rotate `d2` to `d2'`
//! about `A2` (`rotated_about`), then translate `A2` to `A2'`, i.e.
//! `translation(A2' - A2) * rotated_about(A2, rotation_between(d2, d2'))`.
//! `flipped` switches `s` and therefore selects the mirror tangent-plane
//! family; both families are steady state (a second solve with the same
//! `flipped` is the identity), so `MATEFLIP` toggles the flag and the solver
//! settles the pair on the other family.
//!
//! Both references must be `MateRef::Axis` cones: `radius: None`, a finite
//! half angle in `(0, 90 degrees)` with `cos(theta) > 1e-12` (a right-angle
//! cone is refused for this pair only), a finite apex and a normalizable
//! direction; anything else is refused (`Some(None)`). Pairs that are not two
//! conical axes (including the unknown-axis `half_angle: None` form and every
//! non-axis reference) are not handled here (`None`) and fall through to the
//! other tangent branches.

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

/// A validated cone for a cone/cone pair: world apex, unit axis and the halves
/// of the half angle. Only half angles strictly below 90 degrees are accepted
/// here (`cos > 1e-12`), because the contact ruling `r1` degenerates as
/// `theta -> 90 degrees`.
struct PairCone {
    apex: Point3,
    axis: Point3,
    sin: f64,
    cos: f64,
}

fn validate_cone(direction: Point3, half_angle: f64, apex: Option<Point3>) -> Option<PairCone> {
    if !half_angle.is_finite() || half_angle <= 0.0 {
        return None;
    }
    if half_angle >= std::f64::consts::FRAC_PI_2 {
        return None;
    }
    let (sin, cos) = half_angle.sin_cos();
    if !sin.is_finite() || !cos.is_finite() || sin <= 0.0 || cos <= 1e-12 {
        return None;
    }
    let apex = apex?;
    if !apex.x.is_finite() || !apex.y.is_finite() || !apex.z.is_finite() {
        return None;
    }
    let axis = normalized(direction)?;
    Some(PairCone {
        apex,
        axis,
        sin,
        cos,
    })
}

/// The placement delta for a cone/cone tangent pair: the first cone is fixed
/// and the **second** cone rotates about its apex onto `d2'`, then its apex
/// moves onto the common contact ruling at `A2'`.
fn cone_cone_delta(first: &PairCone, second: &PairCone, flipped: bool) -> Option<Transform3> {
    let side = if flipped { -1.0 } else { 1.0 };
    let w1 = perpendicular_to(first.axis)?;
    let normal = normalized(Point3 {
        x: side * first.sin * first.axis.x + first.cos * w1.x,
        y: side * first.sin * first.axis.y + first.cos * w1.y,
        z: side * first.sin * first.axis.z + first.cos * w1.z,
    })?;
    let along = dot(first.axis, normal);
    let ruling = normalized(sub(first.axis, scale(normal, along)))?;
    let target_axis = normalized(Point3 {
        x: -side * second.sin * normal.x + second.cos * ruling.x,
        y: -side * second.sin * normal.y + second.cos * ruling.y,
        z: -side * second.sin * normal.z + second.cos * ruling.z,
    })?;
    let separation = sub(second.apex, first.apex);
    let along_ruling = dot(separation, ruling);
    if !along_ruling.is_finite() {
        return None;
    }
    let t = if along_ruling > 1e-9 {
        along_ruling
    } else {
        1.0
    };
    let target_apex = Point3 {
        x: first.apex.x + t * ruling.x,
        y: first.apex.y + t * ruling.y,
        z: first.apex.z + t * ruling.z,
    };
    if !target_apex.x.is_finite() || !target_apex.y.is_finite() || !target_apex.z.is_finite() {
        return None;
    }
    let rotation = rotation_between(second.axis, target_axis)?;
    let rotated = rotated_about(second.apex, &rotation);
    let translation = Transform3::translation(sub(target_apex, second.apex));
    Some(translation.matrix_mul(&rotated))
}

/// The placement delta for a cone/cone tangent pair in either selection order
/// (the **second** reference's component moves), with two common tangent-plane
/// families selected by `flipped`. Returns `None` when the pair is not two
/// conical axes (either side missing a half angle, or a non-axis reference);
/// returns `Some(None)` for a handled pair with an invalid reference
/// (radius-bearing axis, half angle outside `(0, 90 degrees)` or near
/// `90 degrees` with `cos <= 1e-12`, missing/non-finite apex, non-normalizable
/// direction); `Some(Some(delta))` otherwise.
pub(super) fn tangent_delta_cone_pair(
    first: MateRef,
    second: MateRef,
    flipped: bool,
) -> Option<Option<Transform3>> {
    match (first, second) {
        (
            MateRef::Axis {
                direction: first_direction,
                radius: first_radius,
                half_angle: Some(first_half_angle),
                apex: first_apex,
                ..
            },
            MateRef::Axis {
                direction: second_direction,
                radius: second_radius,
                half_angle: Some(second_half_angle),
                apex: second_apex,
                ..
            },
        ) => Some(if first_radius.is_some() || second_radius.is_some() {
            None
        } else {
            match (
                validate_cone(first_direction, first_half_angle, first_apex),
                validate_cone(second_direction, second_half_angle, second_apex),
            ) {
                (Some(first), Some(second)) => cone_cone_delta(&first, &second, flipped),
                _ => None,
            }
        }),
        _ => None,
    }
}

/// Whether `first`/`second` is a cone/cone reference pair whose unflipped
/// tangent placement is solvable (both references valid and strictly below a
/// 90-degree half angle).
pub(super) fn tangent_pair_supported_cone_pair(
    first: Option<MateRef>,
    second: Option<MateRef>,
) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return false;
    };
    matches!(tangent_delta_cone_pair(first, second, false), Some(Some(_)))
}
