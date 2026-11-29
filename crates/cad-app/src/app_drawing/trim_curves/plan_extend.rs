#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve where to extend a LINE/ARC/ELLIPSE target to the nearest boundary
/// crossing beyond the picked end.
///
/// The **projection** of the pick onto the target selects the nearer end (in the
/// target's own parameter), so "which end did I click" is answered by where the
/// click lands on the curve rather than by its distance to the curve; the target
/// only ever grows: a boundary that touches or crosses the current span is an
/// explicit refusal, as is "nothing lies ahead". An ARC or an ELLIPSE is bounded
/// to **less than one full turn** of travel: the target runs along its own
/// circle/ellipse, so a crossing is reachable from the picked end only within one
/// turn, and a result that reached a whole turn would be the closed curve, which
/// has no ends (it is refused by name instead of silently closing the target).
/// `Err(reason)` carries those cases to the caller before any mutation.
pub(crate) fn plan_extend(
    curve: &TargetCurve,
    pick: Point3,
    boundaries: &BoundarySet,
    policy: &TolerancePolicy,
    tol: f64,
) -> Result<ExtendResolution, String> {
    let (_, param_tol, u_pick) = target_frame("EXTEND", curve, pick, tol)?;
    let grow_end = u_pick > 0.5;

    let engine = DefaultGeometryEngine;
    // A line extends along its own infinite line: the probe is a segment long
    // enough to contain every boundary. An arc extends along its own circle, so
    // the probe is that full circle. A spline has no probe in this parameter
    // model: EXTEND plans it in `super::super::extend_spline` (end-tangent ray) and the
    // command never reaches this planner with one.
    let probe = match curve {
        TargetCurve::Line { .. } => line_probe(curve, boundaries, tol)?,
        TargetCurve::Arc {
            center,
            normal,
            radius,
            ..
        } => SemanticGeometry::Circle {
            center: *center,
            normal: *normal,
            radius: *radius,
        },
        // An elliptical target extends along its own ellipse: the probe is the
        // closed ellipse (the same stored frame, one full turn).
        TargetCurve::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            ..
        } => SemanticGeometry::Ellipse {
            center: *center,
            normal: *normal,
            major_axis: *major_axis,
            ratio: *ratio,
            start: 0.0,
            sweep: TAU,
        },
        TargetCurve::Spline(_) => return Err(SPLINE_EXTEND_IS_PLANNED_ELSEWHERE.into()),
    };

    let period = curve.period();
    let mut notes = Vec::new();
    let mut touches = false;
    let mut crosses = false;
    let mut beyond_start: Option<f64> = None;
    let mut beyond_end: Option<f64> = None;
    for primitive in boundaries.primitives() {
        if pair_has_no_unique_crossing(curve, primitive, tol) {
            continue;
        }
        let hits = engine
            .intersect_local(&probe, primitive, policy)
            .map_err(|error| {
                format!("EXTEND could not resolve a boundary intersection: {error}")
            })?;
        let mut used = false;
        for hit in hits {
            let Some(u) = curve.param_of(hit, tol) else {
                continue;
            };
            used = true;
            // `period` is always positive, so the two representations of one
            // physical crossing are `u` and `u - period`, and each end of a
            // negative-sweep arc still gets its own candidate.
            for candidate in std::iter::once(u).chain(period.map(|shift| u - shift)) {
                if candidate.abs() <= param_tol || (candidate - 1.0).abs() <= param_tol {
                    touches = true;
                } else if candidate > param_tol && candidate < 1.0 - param_tol {
                    crosses = true;
                } else if candidate < 0.0 {
                    beyond_start =
                        Some(beyond_start.map_or(candidate, |seen: f64| seen.max(candidate)));
                } else if candidate > 1.0 {
                    beyond_end =
                        Some(beyond_end.map_or(candidate, |seen: f64| seen.min(candidate)));
                }
            }
        }
        // Only a pair that contributed a crossing is reported as approximate.
        if used {
            note_approximation(&probe, primitive, policy, "EXTEND", &mut notes);
        }
    }
    // A target that already meets the boundary is not extendable: refuse rather
    // than push it through an edge it already touches or crosses.
    if touches {
        return Err("EXTEND target already touches the boundary".into());
    }
    if crosses {
        return Err("EXTEND target already reaches the boundary".into());
    }
    let chosen = if grow_end { beyond_end } else { beyond_start };
    let Some(u) = chosen else {
        return Err("EXTEND found no intersection between the target and the boundary".into());
    };
    // An arc/ellipse only turns one way; cap the travel at one full turn so the
    // result can never close on itself (a closed curve has no ends; see the doc
    // above). Beyond one turn the same crossing is reached by wrapping, so the
    // cap is exactly the parameter period.
    if let TargetCurve::Arc { sweep, .. } | TargetCurve::Ellipse { sweep, .. } = curve {
        let travel = if grow_end {
            (u - 1.0) * sweep.abs()
        } else {
            -u * sweep.abs()
        };
        if !travel.is_finite() || travel >= TAU - 1e-9 {
            return Err(format!(
                "EXTEND refused: the nearest boundary ahead is {travel:.4} rad away, which is a \
                 full turn or more on the target's own curve (the result would be the closed \
                 curve, which has no ends)"
            ));
        }
    }
    let geometry = match curve {
        TargetCurve::Line { .. } => {
            if grow_end {
                SemanticGeometry::Line {
                    start: curve.point_at(0.0),
                    end: curve.point_at(u),
                }
            } else {
                SemanticGeometry::Line {
                    start: curve.point_at(u),
                    end: curve.point_at(1.0),
                }
            }
        }
        // Same-sign sweep extension: the far end moves by `u` (a fraction of the
        // target's own sweep), the near end by `1 - u`; `u` is outside `[0, 1]`
        // on the grow side, so the arc/ellipse only ever gets longer.
        TargetCurve::Arc { .. } | TargetCurve::Ellipse { .. } => {
            if grow_end {
                curve.with_span(0.0, u)?
            } else {
                curve.with_span(u, 1.0 - u)?
            }
        }
        TargetCurve::Spline(_) => return Err(SPLINE_EXTEND_IS_PLANNED_ELSEWHERE.into()),
    };
    Ok(ExtendResolution { geometry, notes })
}
/// The ellipse's **minor** semi-axis vector: `cross(normal_unit, major_unit) ·
/// |major_axis| · |ratio|`, exactly the domain's own rule (`minor =
/// cross(normal, major_axis)`), so the parameterisation here is the one the
/// tessellator and the object-snap code use.
///
/// A degenerate frame (a non-finite/zero major axis, a non-positive ratio, or a
/// normal parallel to the major axis) yields the zero vector; every caller runs
/// [`ellipse_frame`] first, which refuses that case.
pub(crate) fn ellipse_minor(normal: Point3, major_axis: Point3, ratio: f64) -> Point3 {
    match ellipse_frame(normal, major_axis, ratio) {
        Some((_, minor_unit, minor_len)) => scale(minor_unit, minor_len),
        None => Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    }
}
/// The ellipse frame as `(major length, minor unit vector, minor length)`, or
/// `None` when the stored definition has no parameterisation.
///
/// The checks are the ones a real ellipse needs: a positive finite major axis, a
/// positive finite ratio, a finite normal that is not parallel to the major axis
/// (`cross` must not vanish) and a finite minor length. Nothing is clamped and no
/// axis is invented.
pub(crate) fn ellipse_frame(
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
) -> Option<(f64, Point3, f64)> {
    let major_len = length(major_axis);
    if !major_len.is_finite() || major_len <= 1e-12 || !ratio.is_finite() || ratio <= 0.0 {
        return None;
    }
    let normal_unit = normalize(normal);
    if !normal_unit.x.is_finite() || !normal_unit.y.is_finite() || !normal_unit.z.is_finite() {
        return None;
    }
    let major_unit = scale(major_axis, 1.0 / major_len);
    let minor = cross(normal_unit, major_unit);
    let minor_unit_len = length(minor);
    if !minor_unit_len.is_finite() || minor_unit_len <= 1e-9 {
        return None;
    }
    let minor_len = major_len * ratio;
    if !minor_len.is_finite() || minor_len <= 0.0 {
        return None;
    }
    Some((major_len, scale(minor, 1.0 / minor_unit_len), minor_len))
}
