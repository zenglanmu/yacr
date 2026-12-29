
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
