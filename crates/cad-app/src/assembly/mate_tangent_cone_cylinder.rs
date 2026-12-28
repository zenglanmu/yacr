//! Tangent mate placement delta for a conical B-rep face against a cylindrical
//! B-rep face (either selection order).
//!
//! A plane `P` through the cone apex `A` with unit normal `n` is tangent to the
//! cone along one ruling exactly when `dot(n, d) = s sin(theta)` with the unit
//! cone axis `d`, half angle `theta` in `(0, 90 degrees]` and `s in {+1, -1}`;
//! the cone lies on the side of `P` where `dot(n, x - A)` has the sign of `s`.
//! The cylinder (axis anchor `C`, unit direction `e`, radius `R > 0`) is tangent
//! to `P` when `dot(n, e) = 0` and its axis is at signed distance `-s R` from
//! `P`, which puts the cylinder on the side opposite the cone: the tangency is
//! external (the two surfaces touch without crossing `P`).
//!
//! * Cone first (the cylinder moves): `h = |d - dot(d, e) e|`. A unit normal in
//!   the plane perpendicular to `e` with `dot(n, d) = s sin(theta)` exists when
//!   `h > 0` and `h >= sin(theta)`; with
//!   `u = normalize(d - dot(d, e) e)` and `v = normalize(cross(e, u))`,
//!   `n(s) = (s sin(theta) / h) u + (sqrt(h^2 - sin^2(theta)) / h) v`.
//!   Unflipped picks the family whose current signed axis-to-plane distance
//!   `dot(n(s), C - A)` is closer to its target `-s R` (a tie picks `+1`), so a
//!   settled pair in either family re-solves to the identity. The cylinder
//!   translates by `n * (-s R - dot(n, C - A))`; `e` stays fixed.
//! * Cylinder first (the cone moves): `n` is the unit radial direction from the
//!   cylinder axis to the apex (`(A - C) - dot(A - C, e) e`, normalized), or a
//!   deterministic perpendicular to `e` when the apex lies on the axis. The
//!   plane is `dot(n, x - C) = R` (`s = +1`). The cone axis rotates about the
//!   apex to `d' = sin(theta) n + cos(theta) u`, with `u` the unit component of
//!   the old axis perpendicular to `n` (a deterministic perpendicular to `n`
//!   when the axis is parallel to it), then the apex translates onto the plane
//!   at `dot(n, A - C) = R`. The combined delta is
//!   `translation * rotated_about(apex)`, and re-solving the settled pair is
//!   the identity (`n` and `u` are unchanged).
//!
//! `flipped` is supported only for the cylinder-first order:
//!
//! * Cylinder first, `flipped`: the plane normal is the deterministic
//!   `perpendicular_to(e)` (independent of the apex, so it does not move when
//!   the cone is placed), the plane stays `dot(n, x - C) = R`, the cone rotates
//!   to `d' = sin(theta) n + cos(theta) u` as above, and the apex translates
//!   onto the plane at `dot(n, A' - C) = R`. Because `n` is fixed, re-solving
//!   is the identity and the repeated solve is bitwise identical. When the
//!   apex lies on the cylinder axis the unflipped fallback already uses
//!   `perpendicular_to(e)`, so both spellings coincide there.
//! * Cone first, `flipped` is refused (`Some(None)`): reversing `v` gives
//!   `n'(s) = -n(-s)`, the same two unoriented tangent planes with the opposite
//!   normal orientation, so there is no independent flipped solution (a
//!   `MATEFLIP` would be a no-op or merely a tie-break artifact). Only the
//!   unflipped cone-first family above is solved.
//!
//! Invalid references are refused before any geometry is used: a cone needs
//! `radius: None`, a finite half angle in `(0, 90 degrees]`, a finite apex and a
//! normalizable axis direction; a cylinder needs `radius: Some(R)` with finite
//! `R > 0`, no half angle or apex, a finite anchor and a normalizable axis
//! direction. `Some(None)` marks a handled pair that cannot be solved (an
//! invalid reference, `h <= 1e-12`, or `h < sin(theta)`) and `None` marks a
//! pair that is not a cone/cylinder reference pair at all.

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

fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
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

/// A validated conical axis: apex, unit axis, and the halves of the half angle.
struct Cone {
    apex: Point3,
    axis: Point3,
    sin: f64,
    cos: f64,
}

/// A validated cylindrical axis: anchor, unit axis, and positive radius.
struct Cylinder {
    anchor: Point3,
    axis: Point3,
    radius: f64,
}

fn validate_cone(half_angle: Option<f64>, apex: Option<Point3>, direction: Point3) -> Option<Cone> {
    let angle = half_angle.filter(|angle| angle.is_finite())?;
    if angle <= 0.0 || angle > std::f64::consts::FRAC_PI_2 {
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
    let axis = normalized(direction)?;
    Some(Cone {
        apex,
        axis,
        sin,
        cos,
    })
}

fn validate_cylinder(
    anchor: Point3,
    direction: Point3,
    radius: f64,
    half_angle: Option<f64>,
    apex: Option<Point3>,
) -> Option<Cylinder> {
    if half_angle.is_some() || apex.is_some() {
        return None;
    }
    if !radius.is_finite() || radius <= 0.0 {
        return None;
    }
    if !anchor.x.is_finite() || !anchor.y.is_finite() || !anchor.z.is_finite() {
        return None;
    }
    let axis = normalized(direction)?;
    Some(Cylinder {
        anchor,
        axis,
        radius,
    })
}

/// The unit plane normal `side * sine * u + cosine * v`, where `u` and `v` are
/// orthonormal directions perpendicular to the cylinder axis.
fn plane_normal(u: Point3, v: Point3, sine: f64, cosine: f64, side: f64) -> Point3 {
    Point3 {
        x: side * sine * u.x + cosine * v.x,
        y: side * sine * u.y + cosine * v.y,
        z: side * sine * u.z + cosine * v.z,
    }
}

/// The common tangent plane for a cone-first pair (the cylinder moves): the
/// unit normal `n` and the cone side `s` (`dot(n, d) = s sin(theta)`, cone on
/// side `s`, cylinder on the opposite side). `None` when the cone axis has too
/// small a component perpendicular to the cylinder axis (`h <= 1e-12` or
/// `h < sin(theta)`).
fn cone_cylinder_plane(cone: &Cone, cylinder: &Cylinder) -> Option<(Point3, f64)> {
    let along = dot(cone.axis, cylinder.axis);
    let projected = sub(cone.axis, scale(cylinder.axis, along));
    let h = length(projected);
    if !h.is_finite() || h <= 1e-12 {
        return None;
    }
    if cone.sin > h + 1e-12 {
        return None;
    }
    let sine = (cone.sin / h).min(1.0);
    let cosine = (1.0 - sine * sine).max(0.0).sqrt();
    let u = scale(projected, 1.0 / h);
    let v = normalized(cross(cylinder.axis, u))?;
    let plus = plane_normal(u, v, sine, cosine, 1.0);
    let minus = plane_normal(u, v, sine, cosine, -1.0);
    let relative = sub(cylinder.anchor, cone.apex);
    let plus_error = (dot(plus, relative) + cylinder.radius).abs();
    let minus_error = (dot(minus, relative) - cylinder.radius).abs();
    let side = if plus_error <= minus_error { 1.0 } else { -1.0 };
    let normal = if side > 0.0 { plus } else { minus };
    Some((normal, side))
}

/// The placement delta for a cone-first pair: translate the second (cylinder)
/// component so its axis is at signed distance `-s R` from the tangent plane.
fn cone_then_cylinder_delta(cone: &Cone, cylinder: &Cylinder) -> Option<Transform3> {
    let (normal, side) = cone_cylinder_plane(cone, cylinder)?;
    let current = dot(normal, sub(cylinder.anchor, cone.apex));
    let target = -side * cylinder.radius;
    if !current.is_finite() || !target.is_finite() {
        return None;
    }
    Some(Transform3::translation(scale(normal, target - current)))
}

/// The common tangent plane for a cylinder-first pair (the cone moves): the
/// radial direction from the cylinder axis to the apex (a deterministic
/// perpendicular to the axis when the apex lies on it) and the plane side
/// `s = +1` (`dot(n, x - C) = R`, cylinder on the negative side, cone on the
/// positive side). `flipped` uses a fixed `perpendicular_to(e)` instead of the
/// radial direction, so the normal does not change when the apex moves.
fn cylinder_cone_plane(cylinder: &Cylinder, cone: &Cone, flipped: bool) -> Option<(Point3, f64)> {
    let separation = sub(cone.apex, cylinder.anchor);
    let along = dot(separation, cylinder.axis);
    let radial = sub(separation, scale(cylinder.axis, along));
    let rho = length(radial);
    if !rho.is_finite() {
        return None;
    }
    let normal = if flipped {
        perpendicular_to(cylinder.axis)?
    } else if rho > 1e-12 {
        scale(radial, 1.0 / rho)
    } else {
        perpendicular_to(cylinder.axis)?
    };
    Some((normal, 1.0))
}

/// The placement delta for a cylinder-first pair: rotate the second (cone)
/// component about its apex so `dot(n, d') = sin(theta)`, then translate the
/// apex onto the plane `dot(n, x - C) = R`.
fn cylinder_then_cone_delta(cylinder: &Cylinder, cone: &Cone, flipped: bool) -> Option<Transform3> {
    let (normal, side) = cylinder_cone_plane(cylinder, cone, flipped)?;
    let along = dot(cone.axis, normal);
    let perpendicular = sub(cone.axis, scale(normal, along));
    let u = normalized(perpendicular).or_else(|| perpendicular_to(normal))?;
    let target = normalized(Point3 {
        x: normal.x * side * cone.sin + u.x * cone.cos,
        y: normal.y * side * cone.sin + u.y * cone.cos,
        z: normal.z * side * cone.sin + u.z * cone.cos,
    })?;
    let rotation = rotation_between(cone.axis, target)?;
    let rotated = rotated_about(cone.apex, &rotation);
    let signed = dot(sub(cone.apex, cylinder.anchor), normal);
    if !signed.is_finite() {
        return None;
    }
    let translation = Transform3::translation(scale(normal, side * cylinder.radius - signed));
    Some(translation.matrix_mul(&rotated))
}

/// The placement delta for a cone axis/cylinder axis tangent pair in either
/// selection order. The **second** reference's component moves. Returns `None`
/// when the two references are not a cone axis and a cylinder axis; returns
/// `Some(None)` for a handled pair that is invalid, unsolvable, or cone-first
/// with `flipped` (the cone-first plane families are the same pair of
/// unoriented planes); `Some(Some(delta))` otherwise, including the
/// cylinder-first `flipped` plane.
pub(super) fn tangent_delta_cone_cylinder(
    first: MateRef,
    second: MateRef,
    flipped: bool,
) -> Option<Option<Transform3>> {
    match (first, second) {
        (
            MateRef::Axis {
                direction,
                radius: None,
                half_angle,
                apex,
                ..
            },
            MateRef::Axis {
                anchor,
                direction: cylinder_direction,
                radius: Some(radius),
                half_angle: cylinder_half_angle,
                apex: cylinder_apex,
                ..
            },
        ) => Some(if flipped {
            None
        } else {
            let cone = validate_cone(half_angle, apex, direction);
            let cylinder = validate_cylinder(
                anchor,
                cylinder_direction,
                radius,
                cylinder_half_angle,
                cylinder_apex,
            );
            match (cone, cylinder) {
                (Some(cone), Some(cylinder)) => cone_then_cylinder_delta(&cone, &cylinder),
                _ => None,
            }
        }),
        (
            MateRef::Axis {
                anchor,
                direction,
                radius: Some(radius),
                half_angle,
                apex,
                ..
            },
            MateRef::Axis {
                direction: cone_direction,
                radius: None,
                half_angle: cone_half_angle,
                apex: cone_apex,
                ..
            },
        ) => {
            let cylinder = validate_cylinder(anchor, direction, radius, half_angle, apex);
            let cone = validate_cone(cone_half_angle, cone_apex, cone_direction);
            Some(match (cylinder, cone) {
                (Some(cylinder), Some(cone)) => cylinder_then_cone_delta(&cylinder, &cone, flipped),
                _ => None,
            })
        }
        _ => None,
    }
}

/// Whether `first`/`second` is a cone/cylinder reference pair whose unflipped
/// tangent placement is solvable (valid cone and cylinder references, and for
/// cone-first a normalizable common tangent plane: `h > 1e-12` and
/// `h >= sin(theta)`). The cylinder-first flipped spelling accepts the same
/// valid references; cone-first flipped is always refused.
pub(super) fn tangent_pair_supported_cone_cylinder(
    first: Option<MateRef>,
    second: Option<MateRef>,
) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return false;
    };
    matches!(
        tangent_delta_cone_cylinder(first, second, false),
        Some(Some(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::mate_tangent::{
        tangent_delta, tangent_is_plane_cylinder, tangent_pair_supported,
    };
    use crate::assembly::mate_tangent_cone::{tangent_delta_cone, tangent_pair_supported_cone};

    const THIRTY_DEGREES: f64 = std::f64::consts::FRAC_PI_6;

    fn p(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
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

    fn cone(apex: Point3, direction: Point3, half_angle: f64) -> MateRef {
        MateRef::Axis {
            anchor: apex,
            direction,
            radius: None,
            half_angle: Some(half_angle),
            apex: Some(apex),
        }
    }

    fn cylinder(anchor: Point3, direction: Point3, radius: f64) -> MateRef {
        MateRef::Axis {
            anchor,
            direction,
            radius: Some(radius),
            half_angle: None,
            apex: None,
        }
    }

    #[test]
    fn cone_first_cylinder_translates_to_the_unflipped_tangent_plane() {
        let apex = p(0.0, 0.0, 0.0);
        let direction = p(0.0, 0.0, 1.0);
        let cylinder_anchor = p(0.0, 0.0, 5.0);
        let cylinder_direction = p(1.0, 0.0, 0.0);
        let radius = 1.0;
        let cone_ref = cone(apex, direction, THIRTY_DEGREES);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cone_ref, cylinder_ref, false).expect("cone/cylinder delta");
        assert!(is_pure_translation(&delta), "{:?}", delta.matrix);
        assert!(!is_identity(&delta), "the initial pair is not solved");

        let cone_geometry =
            validate_cone(Some(THIRTY_DEGREES), Some(apex), direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cone_cylinder_plane(&cone_geometry, &cylinder_geometry).expect("plane");
        assert!(near(length(normal), 1.0), "{normal:?}");
        assert!(near(dot(normal, direction), side * THIRTY_DEGREES.sin()));
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(near(side, 1.0), "the tie picks the +1 family: {side}");

        let moved_anchor = apply_point(&delta, cylinder_anchor);
        assert!(
            near(dot(normal, sub(moved_anchor, apex)), -side * radius),
            "the axis is at the opposite-side tangent distance: {moved_anchor:?}"
        );
        let cone_side = if dot(normal, direction) > 0.0 {
            1.0
        } else {
            -1.0
        };
        assert!(near(cone_side, side), "the cone lies on side s");
        assert!(
            dot(normal, sub(moved_anchor, apex)) < 0.0,
            "the cylinder lies on the opposite side"
        );

        // Re-solving the settled pair is the identity.
        let settled = cylinder(moved_anchor, cylinder_direction, radius);
        let again = tangent_delta(cone_ref, settled, false).expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The same inputs produce the same deterministic delta.
        let repeat = tangent_delta(cone_ref, cylinder_ref, false).expect("repeat delta");
        assert_eq!(repeat.matrix, delta.matrix);
    }

    #[test]
    fn cone_first_cylinder_flipped_is_refused() {
        let cone_ref = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        let cylinder_ref = cylinder(p(0.0, 0.0, 5.0), p(1.0, 0.0, 0.0), 1.0);
        assert!(tangent_delta_cone(cone_ref, cylinder_ref, true)
            .expect("handled pair")
            .is_none());
        assert!(tangent_delta(cone_ref, cylinder_ref, true).is_none());
        assert!(tangent_delta(cone_ref, cylinder_ref, false).is_some());
        assert!(tangent_pair_supported_cone(
            Some(cone_ref),
            Some(cylinder_ref)
        ));
        assert!(!tangent_is_plane_cylinder(cone_ref, cylinder_ref));
    }

    #[test]
    fn cylinder_first_cone_rotates_about_its_apex_onto_the_plane() {
        let cylinder_anchor = p(0.0, 0.0, 0.0);
        let cylinder_direction = p(0.0, 0.0, 1.0);
        let radius = 1.0;
        let apex = p(2.0, 0.0, 0.0);
        let cone_direction = p(0.0, 1.0, 0.0);
        let half_angle = 20.0f64.to_radians();
        let cone_ref = cone(apex, cone_direction, half_angle);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cylinder_ref, cone_ref, false).expect("cylinder/cone delta");
        assert!(!is_pure_translation(&delta), "{:?}", delta.matrix);

        let cone_geometry =
            validate_cone(Some(half_angle), Some(apex), cone_direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cylinder_cone_plane(&cylinder_geometry, &cone_geometry, false).expect("plane");
        assert!(near(length(normal), 1.0), "{normal:?}");
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(near(side, 1.0));
        assert!(near(normal.x, 1.0) && near(normal.y, 0.0) && near(normal.z, 0.0));

        let moved_apex = apply_point(&delta, apex);
        let moved_direction = apply_direction(&delta, cone_direction);
        assert!(near(moved_apex.x, radius), "{moved_apex:?}");
        assert!(near(moved_apex.y, 0.0) && near(moved_apex.z, 0.0));
        assert!(near(dot(normal, sub(moved_apex, cylinder_anchor)), radius));
        assert!(near(dot(normal, moved_direction), side * half_angle.sin()));
        assert!(near(length(moved_direction), 1.0));
        assert!(
            near(moved_direction.x, half_angle.sin()),
            "{moved_direction:?}"
        );
        assert!(
            near(moved_direction.y, half_angle.cos()),
            "{moved_direction:?}"
        );
        assert!(near(dot(normal, cone_direction), 0.0));
        assert!(
            !near(moved_direction.y, cone_direction.y),
            "the axis rotated"
        );

        // Re-solving the settled pair is the identity.
        let settled = cone(moved_apex, moved_direction, half_angle);
        let again = tangent_delta(cylinder_ref, settled, false).expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The delta is deterministic for the same inputs.
        let repeat = tangent_delta(cylinder_ref, cone_ref, false).expect("repeat delta");
        assert_eq!(repeat.matrix, delta.matrix);
    }

    #[test]
    fn cylinder_first_cone_flipped_uses_the_fixed_perpendicular_normal() {
        let cylinder_anchor = p(0.0, 0.0, 0.0);
        let cylinder_direction = p(0.0, 0.0, 1.0);
        let radius = 1.0;
        let apex = p(2.0, 0.0, 0.0);
        let cone_direction = p(0.0, 1.0, 0.0);
        let half_angle = 20.0f64.to_radians();
        let cone_ref = cone(apex, cone_direction, half_angle);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cylinder_ref, cone_ref, true).expect("flipped delta");
        assert!(!is_pure_translation(&delta), "{:?}", delta.matrix);
        assert!(!is_identity(&delta), "the initial pair is not solved");
        assert!(tangent_delta_cone(cylinder_ref, cone_ref, true)
            .expect("handled pair")
            .is_some());
        assert!(!tangent_is_plane_cylinder(cylinder_ref, cone_ref));

        let cone_geometry =
            validate_cone(Some(half_angle), Some(apex), cone_direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cylinder_cone_plane(&cylinder_geometry, &cone_geometry, true).expect("plane");
        assert!(near(length(normal), 1.0), "{normal:?}");
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(near(side, 1.0));
        assert!(
            near(normal.x, 0.0) && near(normal.y, 1.0) && near(normal.z, 0.0),
            "the fixed perpendicular to the cylinder axis: {normal:?}"
        );

        let moved_apex = apply_point(&delta, apex);
        let moved_direction = apply_direction(&delta, cone_direction);
        assert!(near(dot(normal, sub(moved_apex, cylinder_anchor)), radius));
        assert!(near(dot(normal, moved_direction), side * half_angle.sin()));
        assert!(near(length(moved_direction), 1.0));
        assert!(
            near(moved_apex.x, 2.0) && near(moved_apex.y, 1.0) && near(moved_apex.z, 0.0),
            "{moved_apex:?}"
        );
        assert!(
            near(moved_direction.x, 0.0)
                && near(moved_direction.y, half_angle.sin())
                && near(moved_direction.z, -half_angle.cos()),
            "{moved_direction:?}"
        );
        assert!(
            dot(normal, moved_direction) > 0.0
                && dot(normal, sub(cylinder_anchor, moved_apex)) < 0.0,
            "the cone and the cylinder stay on opposite sides"
        );

        // Re-solving the settled pair is the identity.
        let settled = cone(moved_apex, moved_direction, half_angle);
        let again = tangent_delta(cylinder_ref, settled, true).expect("settled flipped delta");
        assert!(is_identity(&again), "{again:?}");

        // The delta is deterministic for the same inputs.
        let repeat = tangent_delta(cylinder_ref, cone_ref, true).expect("repeat flipped delta");
        assert_eq!(repeat.matrix, delta.matrix);

        // The unflipped radial family and the flipped fixed-perpendicular
        // family differ for this off-axis apex.
        let unflipped = tangent_delta(cylinder_ref, cone_ref, false).expect("unflipped delta");
        assert_ne!(unflipped.matrix, delta.matrix);
        let (radial, radial_side) =
            cylinder_cone_plane(&cylinder_geometry, &cone_geometry, false).expect("plane");
        assert!(near(radial_side, 1.0));
        assert!(
            near(radial.x, 1.0) && near(radial.y, 0.0) && near(radial.z, 0.0),
            "{radial:?}"
        );

        // When the apex lies on the cylinder axis the unflipped fallback already
        // uses perpendicular_to(e), so both spellings coincide (degenerate).
        let on_axis = cone(p(0.0, 0.0, 2.0), cone_direction, half_angle);
        let unflipped_on_axis =
            tangent_delta(cylinder_ref, on_axis, false).expect("on-axis unflipped delta");
        let flipped_on_axis =
            tangent_delta(cylinder_ref, on_axis, true).expect("on-axis flipped delta");
        assert_eq!(unflipped_on_axis.matrix, flipped_on_axis.matrix);
    }

    #[test]
    fn cone_first_with_h_equal_to_sin_theta_uses_the_single_normal() {
        let half_angle = THIRTY_DEGREES;
        let direction = p(0.5, 0.0, 0.75f64.sqrt());
        let apex = p(0.0, 0.0, 0.0);
        let cylinder_anchor = p(3.0, 4.0, 5.0);
        let cylinder_direction = p(0.0, 0.0, 1.0);
        let radius = 1.0;
        let cone_ref = cone(apex, direction, half_angle);
        let cylinder_ref = cylinder(cylinder_anchor, cylinder_direction, radius);

        let delta = tangent_delta(cone_ref, cylinder_ref, false).expect("boundary delta");
        assert!(is_pure_translation(&delta));
        let cone_geometry = validate_cone(Some(half_angle), Some(apex), direction).expect("cone");
        let cylinder_geometry =
            validate_cylinder(cylinder_anchor, cylinder_direction, radius, None, None)
                .expect("cylinder");
        let (normal, side) =
            cone_cylinder_plane(&cone_geometry, &cylinder_geometry).expect("plane");
        assert!(near(length(normal), 1.0));
        assert!(near(dot(normal, direction), side * half_angle.sin()));
        assert!(near(dot(normal, cylinder_direction), 0.0));
        assert!(
            near(normal.x.abs(), 1.0),
            "the normal is the single u: {normal:?}"
        );
        let moved_anchor = apply_point(&delta, cylinder_anchor);
        assert!(near(dot(normal, sub(moved_anchor, apex)), -side * radius));
        let settled = cylinder(moved_anchor, cylinder_direction, radius);
        let again = tangent_delta(cone_ref, settled, false).expect("settled delta");
        assert!(is_identity(&again), "{again:?}");
    }

    #[test]
    fn cone_first_with_h_below_sin_theta_or_zero_is_refused() {
        let cylinder_ref = cylinder(p(3.0, 0.0, 5.0), p(0.0, 0.0, 1.0), 1.0);
        let shallow = p(0.1, 0.0, 0.99f64.sqrt());
        let cone_ref = cone(p(0.0, 0.0, 0.0), shallow, THIRTY_DEGREES);
        assert!(tangent_delta_cone(cone_ref, cylinder_ref, false)
            .expect("handled pair")
            .is_none());
        assert!(tangent_delta(cone_ref, cylinder_ref, false).is_none());
        assert!(!tangent_pair_supported_cone(
            Some(cone_ref),
            Some(cylinder_ref)
        ));
        assert!(!tangent_pair_supported(Some(cone_ref), Some(cylinder_ref)));
        // The reverse selection order still has a tangent placement.
        assert!(tangent_delta(cylinder_ref, cone_ref, false).is_some());
        assert!(tangent_pair_supported(Some(cylinder_ref), Some(cone_ref)));

        // The cone axis parallel to the cylinder axis has h = 0.
        let parallel_cone = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        assert!(tangent_delta(parallel_cone, cylinder_ref, false).is_none());
        assert!(!tangent_pair_supported_cone(
            Some(parallel_cone),
            Some(cylinder_ref)
        ));
    }

    #[test]
    fn invalid_cone_and_cylinder_refs_are_refused() {
        let good_cone = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        let good_cylinder = cylinder(p(0.0, 0.0, 5.0), p(1.0, 0.0, 0.0), 1.0);
        assert!(tangent_pair_supported(Some(good_cone), Some(good_cylinder)));
        assert!(tangent_pair_supported(Some(good_cylinder), Some(good_cone)));

        for half_angle in [0.0, -0.25, f64::NAN, 2.0] {
            let bad_cone = cone(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), half_angle);
            assert!(
                tangent_delta_cone(bad_cone, good_cylinder, false)
                    .expect("handled pair")
                    .is_none(),
                "{half_angle}"
            );
            assert!(tangent_delta_cone(good_cylinder, bad_cone, false)
                .expect("handled pair")
                .is_none());
            assert!(!tangent_pair_supported_cone(
                Some(bad_cone),
                Some(good_cylinder)
            ));
            assert!(!tangent_pair_supported_cone(
                Some(good_cylinder),
                Some(bad_cone)
            ));
            assert!(!tangent_pair_supported(Some(bad_cone), Some(good_cylinder)));
            assert!(!tangent_pair_supported(Some(good_cylinder), Some(bad_cone)));
        }
        let no_apex = MateRef::Axis {
            anchor: p(0.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 1.0),
            radius: None,
            half_angle: Some(THIRTY_DEGREES),
            apex: None,
        };
        assert!(tangent_delta_cone(no_apex, good_cylinder, false)
            .expect("handled pair")
            .is_none());
        assert!(tangent_delta_cone(good_cylinder, no_apex, false)
            .expect("handled pair")
            .is_none());
        let zero_direction_cone = MateRef::Axis {
            anchor: p(0.0, 0.0, 0.0),
            direction: p(0.0, 0.0, 0.0),
            radius: None,
            half_angle: Some(THIRTY_DEGREES),
            apex: Some(p(0.0, 0.0, 0.0)),
        };
        assert!(
            tangent_delta_cone(zero_direction_cone, good_cylinder, false)
                .expect("handled pair")
                .is_none()
        );
        for radius in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let bad_cylinder = cylinder(p(0.0, 0.0, 5.0), p(1.0, 0.0, 0.0), radius);
            assert!(
                tangent_delta_cone(good_cone, bad_cylinder, false)
                    .expect("handled pair")
                    .is_none(),
                "{radius}"
            );
            assert!(tangent_delta_cone(bad_cylinder, good_cone, false)
                .expect("handled pair")
                .is_none());
            assert!(!tangent_pair_supported_cone(
                Some(good_cone),
                Some(bad_cylinder)
            ));
            assert!(!tangent_pair_supported_cone(
                Some(bad_cylinder),
                Some(good_cone)
            ));
        }
        let zero_direction_cylinder = MateRef::Axis {
            anchor: p(0.0, 0.0, 5.0),
            direction: p(0.0, 0.0, 0.0),
            radius: Some(1.0),
            half_angle: None,
            apex: None,
        };
        assert!(
            tangent_delta_cone(good_cone, zero_direction_cylinder, false)
                .expect("handled pair")
                .is_none()
        );
        let non_finite_anchor = MateRef::Axis {
            anchor: p(f64::NAN, 0.0, 5.0),
            direction: p(1.0, 0.0, 0.0),
            radius: Some(1.0),
            half_angle: None,
            apex: None,
        };
        assert!(tangent_delta_cone(good_cone, non_finite_anchor, false)
            .expect("handled pair")
            .is_none());
        // A radius-bearing axis with a half angle/apex is not a valid cylinder.
        let mixed_cylinder = MateRef::Axis {
            anchor: p(0.0, 0.0, 5.0),
            direction: p(1.0, 0.0, 0.0),
            radius: Some(1.0),
            half_angle: Some(THIRTY_DEGREES),
            apex: Some(p(0.0, 0.0, 0.0)),
        };
        assert!(tangent_delta_cone(good_cone, mixed_cylinder, false)
            .expect("handled pair")
            .is_none());
        assert!(!tangent_pair_supported_cone(
            Some(good_cone),
            Some(mixed_cylinder)
        ));
    }

    #[test]
    fn old_plane_cone_and_sphere_cylinder_pairs_are_unchanged() {
        // Plane/cone: the old example still tilts the axis to dot(n, d) = 0.5
        // and its flipped family mirrors it.
        let plane = MateRef::Face {
            anchor: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
        };
        let apex = p(2.0, 3.0, 4.0);
        let cone_ref = cone(apex, p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        let plane_cone = tangent_delta(plane, cone_ref, false).expect("plane/cone delta");
        let direction = apply_direction(&plane_cone, p(0.0, 0.0, 1.0));
        assert!(near(dot(p(0.0, 0.0, 1.0), direction), 0.5), "{direction:?}");
        assert!(near(apply_point(&plane_cone, apex).z, 0.0));
        let flipped = tangent_delta(plane, cone_ref, true).expect("flipped plane/cone delta");
        let flipped_direction = apply_direction(&flipped, p(0.0, 0.0, 1.0));
        assert!(near(dot(p(0.0, 0.0, 1.0), flipped_direction), -0.5));
        assert!(tangent_delta_cone(plane, cone_ref, false).is_some());
        assert!(tangent_delta_cone_cylinder(plane, cone_ref, false).is_none());

        // Sphere/cylinder: external radial tangency, no flipped side, and the
        // new module does not handle those references.
        let sphere = MateRef::Center {
            anchor: p(5.0, 0.0, 0.0),
            radius: 2.0,
        };
        let cylinder_ref = cylinder(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 1.0);
        let sphere_cylinder = tangent_delta(cylinder_ref, sphere, false).expect("sphere/cylinder");
        assert!(is_pure_translation(&sphere_cylinder));
        let moved_center = apply_point(&sphere_cylinder, p(5.0, 0.0, 0.0));
        assert!(near(moved_center.x, 3.0), "{moved_center:?}");
        assert!(near(moved_center.y, 0.0) && near(moved_center.z, 0.0));
        assert!(tangent_delta(cylinder_ref, sphere, true).is_none());
        assert!(tangent_delta_cone_cylinder(cylinder_ref, sphere, false).is_none());
        assert!(tangent_delta_cone_cylinder(sphere, cylinder_ref, false).is_none());

        // Cone/cone is still not a cone-first/cylinder-second pair, but the
        // cone/cone module now solves it.
        let other_cone = cone(p(5.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        assert!(tangent_delta_cone_cylinder(cone_ref, other_cone, false).is_none());
        assert!(tangent_delta_cone(cone_ref, other_cone, false)
            .expect("handled cone/cone pair")
            .is_some());
        assert!(tangent_pair_supported(Some(cone_ref), Some(other_cone)));
    }
}
