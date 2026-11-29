#![allow(unused_imports, unused_macros)]
use super::*;

/// Newton polish of the closest-point parameter.
///
/// Minimising the distance itself is quadratic near the minimum, so comparing
/// distances only locates θ to ~√ε. The orthogonality condition
/// `⟨P(θ) − from, P′(θ)⟩ = 0` is **transverse** at the minimum, so its Newton
/// step recovers θ to machine precision.
pub(crate) fn refine_closest_parameter(
    ellipse: EllipseCurve,
    from: Point3,
    mut theta: f64,
) -> Option<f64> {
    for _ in 0..12 {
        let point = ellipse.point(theta);
        let (sin, cos) = theta.sin_cos();
        let tangent = add(
            scale(ellipse.major, -ellipse.a * sin),
            scale(ellipse.minor, ellipse.b * cos),
        );
        let curvature = add(
            scale(ellipse.major, -ellipse.a * cos),
            scale(ellipse.minor, -ellipse.b * sin),
        );
        let offset = sub(point, from);
        let value = dot(offset, tangent);
        let derivative = dot(tangent, tangent) + dot(offset, curvature);
        if !derivative.is_finite() || derivative.abs() <= 1e-18 {
            break;
        }
        let step = value / derivative;
        if !step.is_finite() {
            break;
        }
        theta -= step;
        if step.abs() <= 1e-15 * (1.0 + theta.abs()) {
            break;
        }
    }
    theta.is_finite().then_some(theta)
}
/// The signed residual of a candidate fillet centre at ellipse parameter
/// `theta`: `distance-to-other − R` (`None` where the normal is undefined).
pub(crate) fn ellipse_residual(
    ellipse: EllipseCurve,
    other: Participant,
    theta: f64,
    sign: f64,
    radius: f64,
) -> Option<f64> {
    let point = ellipse.point(theta);
    let normal = ellipse.normal(theta)?;
    let centre = add(point, scale(normal, sign * radius));
    let closest = other.closest(centre)?;
    let residual = closest.distance - radius;
    residual.is_finite().then_some(residual)
}
/// Run a FILLET whose picked pair contains at least one ELLIPSE.
///
/// The fillet centre is the one-parameter family `P(θ) + s·R·n(θ)`; a root of
/// `distance(centre, other) − R` is a circle of radius `R` tangent to both
/// participants. Roots are bracketed on a dense parameter scan (sign changes
/// and tangential minima) and bisected/refined, so the constructions are
/// numeric but deterministic; the candidate nearest the two picks wins, exactly
/// like the analytic curve↔curve form.
#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_fillet_with_ellipse(
    first: Curve,
    pick_first: Point3,
    second: Curve,
    pick_second: Point3,
    radius: f64,
    trim: bool,
    tol: f64,
) -> Result<TwoLinePlan, String> {
    // `R = 0` is the sharp corner and is planned by [`super::super::corner_sharp`] before
    // this numeric form is reached; a zero radius here is a caller bug.
    if !radius.is_finite() || radius <= 0.0 {
        return Err(
            "FILLET.radius_zero: the ellipse tangency form needs a positive radius (R=0 is \
             planned by the sharp-corner form, corner_sharp)"
                .into(),
        );
    }
    let (driver, pick_driver, other_curve, pick_other, driver_is_first) = match (first, second) {
        (Curve::Ellipse(ellipse), other) => (ellipse, pick_first, other, pick_second, true),
        (other, Curve::Ellipse(ellipse)) => (ellipse, pick_second, other, pick_first, false),
        _ => {
            return Err("FILLET.unsupported_pair: no ELLIPSE participant".into());
        }
    };
    let driver_participant = Participant::Ellipse(driver);
    let Some(other) = Participant::from_curve(other_curve) else {
        return Err(
            "FILLET.unsupported_pair: the ELLIPSE numeric form does not take a SPLINE \
             participant (a pair with a SPLINE is planned by the spline form)"
                .into(),
        );
    };
    driver_participant.validate(tol)?;
    other.validate(tol)?;
    let (driver_low, driver_high) = driver_participant.z_range();
    let (other_low, other_high) = other.z_range();
    let z_tol = 1e-9 * (1.0 + driver_low.abs() + driver_high.abs() + other_low.abs());
    if (driver_low - other_low).abs() > z_tol
        || (driver_high - other_high).abs() > z_tol
        || (driver_low - driver_high).abs() > z_tol
        || (other_low - other_high).abs() > z_tol
    {
        return Err(format!(
            "FILLET.not_coplanar: the {} and the {} are not coplanar (+Z)",
            driver_participant.label(),
            other.label()
        ));
    }
    let mut best: Option<EllipseCandidate> = None;
    let mut considered = false;
    const SAMPLES: usize = 720;
    for sign in [1.0f64, -1.0] {
        let residual = |theta: f64| ellipse_residual(driver, other, theta, sign, radius);
        for theta in scan_roots(
            &residual,
            driver.start,
            driver.start + driver.sweep,
            SAMPLES,
        ) {
            if let Some(candidate) = ellipse_candidate(
                driver,
                other,
                theta,
                sign,
                radius,
                tol,
                pick_driver,
                pick_other,
            ) {
                considered = true;
                if best
                    .as_ref()
                    .is_none_or(|current| candidate.outranks(current))
                {
                    best = Some(candidate);
                }
            }
        }
    }
    let Some(chosen) = best else {
        return Err(if considered {
            "FILLET.tangent_outside_arc: the chosen fillet touches a picked curve outside its \
             span (or the pick is off it); nothing is written"
                .into()
        } else {
            "FILLET.no_tangent_arc: no arc of this radius is tangent to both objects".into()
        });
    };
    if !chosen.feasible {
        return Err(
            "FILLET.tangent_outside_arc: the chosen fillet touches a picked curve outside its \
             span (or the pick is off it); nothing is written"
                .into(),
        );
    }
    let first_update = if trim {
        match driver_is_first {
            true => driver_participant.trim(chosen.first_tangent, pick_driver, tol)?,
            false => other.trim(chosen.second_tangent, pick_other, tol)?,
        }
    } else {
        None
    };
    let second_update = if trim {
        match driver_is_first {
            true => other.trim(chosen.second_tangent, pick_other, tol)?,
            false => driver_participant.trim(chosen.first_tangent, pick_driver, tol)?,
        }
    } else {
        None
    };
    let (first_tangent, second_tangent) = match driver_is_first {
        true => (chosen.first_tangent, chosen.second_tangent),
        false => (chosen.second_tangent, chosen.first_tangent),
    };
    let start = (first_tangent.y - chosen.centre.y).atan2(first_tangent.x - chosen.centre.x);
    let end = (second_tangent.y - chosen.centre.y).atan2(second_tangent.x - chosen.centre.x);
    let sweep = normalize_signed(end - start);
    if !sweep.is_finite() || sweep.abs() <= 1e-12 {
        return Err("FILLET.degenerate_arc: the tangent arc has no sweep".into());
    }
    Ok(TwoLinePlan {
        first: first_update,
        second: second_update,
        inserted: Some(arc(chosen.centre, radius, start, sweep)),
    })
}
/// Build a candidate from one ellipse parameter, or `None` when the other curve
/// is not exactly `R` away (the numeric acceptance tolerance).
#[allow(clippy::too_many_arguments)]
pub(crate) fn ellipse_candidate(
    driver: EllipseCurve,
    other: Participant,
    theta: f64,
    sign: f64,
    radius: f64,
    tol: f64,
    pick_driver: Point3,
    pick_other: Point3,
) -> Option<EllipseCandidate> {
    let mut point = driver.point(theta);
    let normal = driver.normal(theta)?;
    let mut centre = add(point, scale(normal, sign * radius));
    let mut closest = other.closest(centre)?;
    let accept = 1e-7 * (1.0 + centre.x.abs() + centre.y.abs() + radius);
    if (closest.distance - radius).abs() > accept {
        return None;
    }
    // Alternating projection polish: pull the centre onto the exact `R`-offset of
    // the other curve, then onto the ellipse's own signed `R`-offset. Near a
    // tangency this converges to machine precision, unlike refining the (there
    // quadratic) residual itself, whose root position is limited to ~√ε.
    for _ in 0..24 {
        let direction = sub(centre, closest.point);
        let separation = length(direction);
        if !separation.is_finite() || separation <= 1e-12 {
            break;
        }
        centre = add(closest.point, scale(direction, radius / separation));
        let nearest = closest_on_ellipse(driver, centre)?;
        let normal = driver.normal(nearest.parameter)?;
        let projected = add(nearest.point, scale(normal, sign * radius));
        let moved = distance(projected, centre);
        point = nearest.point;
        centre = projected;
        closest = other.closest(centre)?;
        if moved <= 1e-14 * (1.0 + length(centre)) {
            break;
        }
    }
    if (closest.distance - radius).abs() > 1e-9 * (1.0 + radius) {
        return None;
    }
    // A zero-sweep candidate is degenerate; the final plan recomputes the
    // initial/final tangent angles in first/second pick order.
    let start = (point.y - centre.y).atan2(point.x - centre.x);
    let end = (closest.point.y - centre.y).atan2(closest.point.x - centre.x);
    let sweep = normalize_signed(end - start);
    if !sweep.is_finite() || sweep.abs() <= 1e-12 {
        return None;
    }
    let feasible = ellipse_accepts(driver, point, pick_driver, tol)
        && other.accepts(closest.point, pick_other, tol);
    Some(EllipseCandidate {
        score: distance(point, pick_driver) + distance(closest.point, pick_other),
        feasible,
        centre,
        first_tangent: point,
        second_tangent: closest.point,
    })
}
