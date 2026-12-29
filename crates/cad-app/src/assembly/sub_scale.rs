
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
