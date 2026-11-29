#![allow(unused_imports, unused_macros)]
use super::*;

/// Parameter samples of the profile corner scan (the `R > 0` forms' budget).
pub(crate) const SAMPLES: usize = 720;
/// Golden-section iterations of the spline↔spline corner search.
pub(crate) const CORNER_ITERATIONS: usize = 200;
/// Relative acceptance of a numeric spline↔spline corner (declared, not exact).
pub(crate) const NUMERIC_RELATIVE: f64 = 1e-7;
/// Plan the `R = 0` sharp corner of two picked objects.
///
/// Returns the two pick-side trims and **no** inserted entity; each refusal is
/// named and leaves the drawing untouched.
pub(crate) fn plan_zero_radius(
    first: Curve,
    pick_first: Point3,
    second: Curve,
    pick_second: Point3,
    trim: bool,
    tol: f64,
) -> Result<TwoLinePlan, String> {
    if !trim {
        return Err(
            "FILLET.trim_off_no_arc: with trim off the R=0 sharp corner creates nothing".into(),
        );
    }
    // A profiled participant drives the residual scan (spline first, so a
    // spline↔ellipse pair is driven by the spline exactly like `R > 0`).
    match (first, second) {
        (Curve::Spline(spline), other) => profile_corner(
            Profile::Spline(spline),
            pick_first,
            other,
            pick_second,
            tol,
            true,
        ),
        (other, Curve::Spline(spline)) => profile_corner(
            Profile::Spline(spline),
            pick_second,
            other,
            pick_first,
            tol,
            false,
        ),
        (Curve::Ellipse(ellipse), other) => profile_corner(
            Profile::Ellipse(ellipse),
            pick_first,
            other,
            pick_second,
            tol,
            true,
        ),
        (other, Curve::Ellipse(ellipse)) => profile_corner(
            Profile::Ellipse(ellipse),
            pick_second,
            other,
            pick_first,
            tol,
            false,
        ),
        (first, second) => conic_corner(first, pick_first, second, pick_second, tol),
    }
}
/// The profiled driver of the corner scan.
pub(crate) enum Profile {
    Ellipse(EllipseCurve),
    Spline(SplineCurve),
}
impl Profile {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Ellipse(_) => "ELLIPSE",
            Self::Spline(_) => "SPLINE",
        }
    }

    pub(crate) fn point(&self, parameter: f64) -> Point3 {
        match self {
            Self::Ellipse(ellipse) => ellipse.point(parameter),
            Self::Spline(spline) => spline.point(parameter),
        }
    }

    fn z(&self) -> f64 {
        match self {
            Self::Ellipse(ellipse) => ellipse.center.z,
            Self::Spline(spline) => spline.z(),
        }
    }

    /// The driver's own parameter interval, low → high (an ellipse may store a
    /// negative sweep, so the interval is ordered before the scan).
    fn parameter_range(&self) -> (f64, f64) {
        match self {
            Self::Ellipse(ellipse) => {
                let (start, end) = (ellipse.start, ellipse.start + ellipse.sweep);
                if start <= end {
                    (start, end)
                } else {
                    (end, start)
                }
            }
            Self::Spline(spline) => {
                let (t_min, t_max) = spline.domain();
                (t_min, t_max)
            }
        }
    }

    /// The doc comment of a refusal names the driver kind.
    pub(crate) fn trim(
        &self,
        parameter: f64,
        point: Point3,
        pick: Point3,
        tol: f64,
    ) -> Result<Option<GeometryUpdate>, String> {
        match self {
            Self::Ellipse(ellipse) => trim_ellipse(*ellipse, point, pick, tol).map(Some),
            Self::Spline(spline) => spline.trim_keep_pick(parameter, pick, tol),
        }
    }
}
/// One resolved corner of the sharp-corner search.
pub(crate) struct Corner {
    profile_parameter: f64,
    other_parameter: f64,
    pub(crate) point: Point3,
    pub(crate) score: f64,
}
/// Plan `R = 0` for a pair with an ELLIPSE or SPLINE participant.
pub(crate) fn profile_corner(
    profile: Profile,
    pick_profile: Point3,
    other_curve: Curve,
    pick_other: Point3,
    tol: f64,
    profile_is_first: bool,
) -> Result<TwoLinePlan, String> {
    let other = Other::from_curve(other_curve);
    other.validate(tol)?;
    let (other_low, other_high) = other.z_extent();
    let z_tol = 1e-9 * (1.0 + profile.z().abs() + other_low.abs() + other_high.abs());
    if (profile.z() - other_low).abs() > z_tol || (profile.z() - other_high).abs() > z_tol {
        return Err(format!(
            "FILLET.not_coplanar: the {} and the {} are not coplanar (+Z)",
            profile.label(),
            other.label()
        ));
    }
    let (low, high) = profile.parameter_range();
    let score = |point: Point3| distance(point, pick_profile) + distance(point, pick_other);
    let mut corners: Vec<Corner> = Vec::new();
    if matches!(other, Other::Spline(_)) {
        // Neither side has a signed carrier: a crossing is a zero of the
        // (non-negative) point-to-curve distance, i.e. a local minimum that touches
        // zero. Sample, then refine the bracket by golden section.
        for parameter in distance_corner_minima(&profile, &other, low, high) {
            let point = profile.point(parameter);
            let Some(closest) = other.closest(point) else {
                continue;
            };
            let accept = numeric_acceptance(point, tol);
            if !closest.distance.is_finite() || closest.distance > accept {
                continue;
            }
            push_corner(
                &mut corners,
                Corner {
                    profile_parameter: parameter,
                    other_parameter: closest.parameter,
                    point,
                    score: score(point),
                },
                accept,
            );
        }
    } else {
        let residual = |parameter: f64| other.signed(profile.point(parameter));
        for parameter in scan_roots(&residual, low, high, SAMPLES) {
            let point = profile.point(parameter);
            // An ARC/ELLIPSE must be met inside its stored span; a LINE may be
            // extended to the corner, and a CIRCLE/SPLINE is its whole carrier.
            if !other.on_carrier_span(point, tol) {
                continue;
            }
            let lead = residual(parameter).map(f64::abs).unwrap_or(f64::INFINITY);
            if !lead.is_finite() || lead > numeric_acceptance(point, tol) {
                continue;
            }
            let Some(closest) = other.closest(point) else {
                continue;
            };
            push_corner(
                &mut corners,
                Corner {
                    profile_parameter: parameter,
                    other_parameter: closest.parameter,
                    point,
                    score: score(point),
                },
                numeric_acceptance(point, tol),
            );
        }
    }
    let Some(chosen) = corners.into_iter().min_by(score_order) else {
        return Err(format!(
            "FILLET.no_corner_intersection: the R=0 sharp corner needs the picked objects to \
             intersect, and the {} and the {} do not (FILLET trims or extends a LINE only; an \
             arc, ellipse or spline is never extended past its stored span)",
            profile.label(),
            other.label()
        ));
    };
    let profile_update = profile.trim(chosen.profile_parameter, chosen.point, pick_profile, tol)?;
    let other_update = other.trim(chosen.point, chosen.other_parameter, pick_other, tol)?;
    if profile_update.is_none() && other_update.is_none() {
        return Err(format!(
            "FILLET.no_trim_at_zero_radius: the R=0 corner meets the {} at its own end and the {} \
             is never trimmed, so nothing would be written",
            profile.label(),
            other.label()
        ));
    }
    let (first, second) = if profile_is_first {
        (profile_update, other_update)
    } else {
        (other_update, profile_update)
    };
    Ok(TwoLinePlan {
        first,
        second,
        inserted: None,
    })
}
/// Plan `R = 0` for a LINE/CIRCLE/ARC pair through the shared geometry engine.
pub(crate) fn conic_corner(
    first: Curve,
    pick_first: Point3,
    second: Curve,
    pick_second: Point3,
    tol: f64,
) -> Result<TwoLinePlan, String> {
    let first_geometry = carrier(&first)?;
    let second_geometry = carrier(&second)?;
    let (first_low, first_high) = conic_z_extent(&first);
    let (second_low, second_high) = conic_z_extent(&second);
    let z_tol = 1e-9 * (1.0 + first_low.abs() + first_high.abs() + second_low.abs());
    if (first_low - second_low).abs() > z_tol || (first_high - second_high).abs() > z_tol {
        return Err(format!(
            "FILLET.not_coplanar: the {} and the {} are not coplanar (+Z)",
            first.label(),
            second.label()
        ));
    }
    // The LINE side is probed on its own infinite line so the corner may be
    // reached by an extension, exactly like the line/line form.
    let first_probe = match &first {
        Curve::Line { start, end } => line_probe(*start, *end, &second_geometry, tol)?,
        _ => first_geometry.clone(),
    };
    let second_probe = match &second {
        Curve::Line { start, end } => line_probe(*start, *end, &first_geometry, tol)?,
        _ => second_geometry,
    };
    let engine = DefaultGeometryEngine;
    let policy = TolerancePolicy::default();
    let hits = engine
        .intersect_local(&first_probe, &second_probe, &policy)
        .map_err(|error| {
            format!(
                "FILLET.intersection_failed: the picked objects could not be intersected: {error}"
            )
        })?;
    // Two CIRCLEs are the one pair whose *neither* object has a single-cut trim
    // form: a closed curve cut once is still the whole curve. They do have **two**
    // crossings, and the pick-side piece between them is the two-cut arc TRIM
    // already leaves on a CIRCLE target, so that path is reused below.
    if matches!(first, Curve::Circle { .. }) && matches!(second, Curve::Circle { .. }) {
        let finite = hits.iter().filter(|hit| is_finite_point(**hit)).count();
        return circle_pair_corner(&first, pick_first, &second, pick_second, finite);
    }
    let score = |point: Point3| distance(point, pick_first) + distance(point, pick_second);
    let Some(point) = hits
        .into_iter()
        .filter(|hit| is_finite_point(*hit))
        .min_by(|a, b| {
            score(*a)
                .partial_cmp(&score(*b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    else {
        return Err(format!(
            "FILLET.no_corner_intersection: the R=0 sharp corner needs the picked objects to \
             intersect, and the {} and the {} do not (FILLET trims or extends a LINE only; an \
             arc, ellipse or spline is never extended past its stored span)",
            first.label(),
            second.label()
        ));
    };
    let first_update = conic_trim(&first, point, pick_first, tol)?;
    let second_update = conic_trim(&second, point, pick_second, tol)?;
    if first_update.is_none() && second_update.is_none() {
        return Err(
            "FILLET.no_trim_at_zero_radius: the R=0 sharp corner would rewrite neither picked \
             object, so nothing would be written"
                .into(),
        );
    }
    Ok(TwoLinePlan {
        first: first_update,
        second: second_update,
        inserted: None,
    })
}
/// Plan the `R = 0` corner of two CIRCLEs.
///
/// Both are closed curves, so one cut point is the identity — but two intersecting
/// circles give **two** crossing points, and the piece between them that contains
/// the pick is a genuine arc. That is exactly the two-cut case TRIM resolves for a
/// CIRCLE target, so the conversion is **not** re-implemented here: each circle is
/// handed to [`TargetCurve::new_trim_extend`] (which stores a CIRCLE as its
/// full-turn ARC target), the other circle becomes the `BoundarySet`, and
/// [`plan_trim`] — with its `periodic_piece` pick-side rule and `with_span`
/// CIRCLE→ARC rewrite — returns the arc. Only the start/sweep it produces are
/// carried back, as [`GeometryUpdate::CircleToArc`]; the entity keeps its own
/// centre/normal/radius, id, layer, space, draw order and source `type_key`.
///
/// `crossings` is the engine's intersection count, so the two refusal cases are
/// named before any planning: nothing (`FILLET.no_corner_intersection`) and a
/// single tangency (`FILLET.tangent_circles`, where one cut point would leave both
/// circles whole).
pub(crate) fn circle_pair_corner(
    first: &Curve,
    pick_first: Point3,
    second: &Curve,
    pick_second: Point3,
    crossings: usize,
) -> Result<TwoLinePlan, String> {
    let (first_geometry, second_geometry) = (carrier(first)?, carrier(second)?);
    if crossings == 0 {
        return Err(
            "FILLET.no_corner_intersection: the R=0 sharp corner needs the two picked circles to \
             intersect, and these circles are disjoint"
                .into(),
        );
    }
    if crossings == 1 {
        return Err(
            "FILLET.tangent_circles: the two picked circles are tangent (a single intersection \
             point); one cut point leaves a closed circle whole, so R=0 has no corner to write \
             (a non-zero radius inserts a tangent arc instead)"
                .into(),
        );
    }
    let first_update = cut_circle(&first_geometry, pick_first, &second_geometry)?;
    let second_update = cut_circle(&second_geometry, pick_second, &first_geometry)?;
    Ok(TwoLinePlan {
        first: Some(first_update),
        second: Some(second_update),
        inserted: None,
    })
}
/// Cut one CIRCLE at its two crossings with `boundary`, keeping the pick side.
///
/// This is TRIM's own plan, unmodified: `plan_trim` projects the crossings onto the
/// circle's parameter, keeps the periodic piece containing the pick's projection
/// and rewrites the entity geometry with `with_span`. The result must be an ARC —
/// anything else is reported instead of being written.
pub(crate) fn cut_circle(
    target: &SemanticGeometry,
    pick: Point3,
    boundary: &SemanticGeometry,
) -> Result<GeometryUpdate, String> {
    let policy = TolerancePolicy::default();
    let curve = TargetCurve::new_trim_extend(target, "FILLET", "a CIRCLE")
        .map_err(|error| format!("FILLET.circle_arc_conversion: {error}"))?;
    let mut boundaries = BoundarySet::default();
    collect_boundaries(boundary, &mut boundaries, &policy, "FILLET")
        .map_err(|error| format!("FILLET.circle_arc_conversion: {error}"))?;
    if boundaries.is_empty() {
        return Err(
            "FILLET.no_corner_intersection: the R=0 corner needs two crossings, and the other \
             picked object carried no boundary geometry to cut against"
                .into(),
        );
    }
    let resolution = plan_trim(&curve, pick, &boundaries, &policy, cut_tolerance())
        .map_err(|reason| format!("FILLET.circle_arc_conversion: {}", reason.into_cad_error()))?;
    match resolution.plan {
        TrimPlan::Replace(geometry) => match *geometry {
            SemanticGeometry::Arc { start, sweep, .. } => {
                Ok(GeometryUpdate::CircleToArc { start, sweep })
            }
            other => Err(format!(
                "FILLET.circle_arc_conversion: the two-cut CIRCLE target came back as {}",
                class_name(&other)
            )),
        },
        TrimPlan::Delete => Err(
            "FILLET.no_corner_intersection: the R=0 corner needs two crossings, and this picked \
             CIRCLE would be reduced to nothing"
                .into(),
        ),
    }
}
