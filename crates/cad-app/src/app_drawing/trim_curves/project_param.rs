#![allow(unused_imports, unused_macros)]
use super::*;

impl TargetCurve {
    /// The parameter of the **projection** of `pick` onto the target curve.
    ///
    /// The host resolves the target with its own pickbox and passes the raw click
    /// (snap-resolved only when object snap is on), so a click a few pixels away
    /// from the curve is still a pick *of* this entity by construction. The pick
    /// is therefore projected onto the curve instead of being required to lie on
    /// it:
    ///
    /// * LINE: the perpendicular projection onto the segment's own infinite line;
    /// * ARC/CIRCLE: the radial projection `center + radius * normalize(pick −
    ///   center)` in the target's own plane, i.e. the angle of the in-plane part of
    ///   `pick − center` (its normal component changes the distance, never the
    ///   direction);
    /// * ELLIPSE: the same in-plane direction read in the ellipse's own
    ///   `(major, minor)` frame (`atan2` of the two normalised components), which
    ///   is exactly the eccentric angle the ellipse is parameterised by;
    /// * SPLINE: the nearest point of the curve (the only projection it has). No
    ///   distance bound applies, for the same reason it applies to neither of the
    ///   other two: the pick was already resolved onto this entity by the host.
    ///
    /// The result is **not** clamped or range filtered; [`target_frame`] checks it
    /// against the target's own span. `None` is the one case with no projection at
    /// all: a degenerate target, or an ARC/CIRCLE/ELLIPSE pick with a **zero**
    /// in-plane direction (it lies on the target's axis / centre).
    pub(crate) fn project_param(&self, pick: Point3, tol: f64) -> Option<f64> {
        match self {
            Self::Line { start, end } => {
                let d = sub(*end, *start);
                let len2 = dot(d, d);
                if !len2.is_finite() || len2 <= 0.0 {
                    return None;
                }
                Some(dot(sub(pick, *start), d) / len2)
            }
            Self::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                if !radius.is_finite() || *radius <= tol || sweep.abs() <= 1e-12 {
                    return None;
                }
                let (ax, ay, _) = cad_geometry::arbitrary_axis(*normal);
                let v = sub(pick, *center);
                let (radial_x, radial_y) = (dot(v, ax), dot(v, ay));
                // On the target's axis there is no radial direction to project
                // along: refuse rather than invent an angle from noise.
                if radial_x.hypot(radial_y) <= tol {
                    return None;
                }
                let angle = radial_y.atan2(radial_x);
                let raw = if *sweep >= 0.0 {
                    norm_tau(angle - start)
                } else {
                    -norm_tau(start - angle)
                };
                Some(raw / sweep)
            }
            Self::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                if sweep.abs() <= 1e-12 {
                    return None;
                }
                let (major_len, minor_unit, minor_len) =
                    ellipse_frame(*normal, *major_axis, *ratio)?;
                let major_unit = scale(*major_axis, 1.0 / major_len);
                let v = sub(pick, *center);
                let (major_component, minor_component) = (
                    dot(v, major_unit) / major_len,
                    dot(v, minor_unit) / minor_len,
                );
                // At the centre there is no in-plane direction to project along:
                // refuse rather than invent an angle from noise.
                if major_component.hypot(minor_component) <= tol {
                    return None;
                }
                let angle = minor_component.atan2(major_component);
                let raw = if *sweep >= 0.0 {
                    norm_tau(angle - start)
                } else {
                    -norm_tau(start - angle)
                };
                Some(raw / sweep)
            }
            Self::Spline(spline) => spline.project_param(pick, tol),
        }
    }

    /// The parameter distance of one full turn (the periodic residue), **always
    /// positive**: a point one turn away from `u` is at `u - period` for either
    /// sweep sign, because [`Self::param_of`] measures `u` along the sweep and so
    /// is never negative for a point "behind" the start. `None` for a line and for
    /// a spline (neither has a periodic parameter space here).
    pub(super) fn period(&self) -> Option<f64> {
        match self {
            Self::Line { .. } | Self::Spline(_) => None,
            Self::Arc { sweep, .. } | Self::Ellipse { sweep, .. } => Some(TAU / sweep.abs()),
        }
    }

    /// Rebuild the target as the piece `[u0, u0 + fraction]` of its own span.
    ///
    /// An arc or an ellipse reuses the target's centre/normal/axes and recomputes
    /// `start`/`sweep`, so the sweep sign is preserved. A spline becomes the exact
    /// sub-curve of the source on that span (same degree, same weights, both ends
    /// clamped); a span that cannot keep `degree + 1` control points is refused by
    /// name instead of yielding a degenerate curve.
    pub(crate) fn with_span(&self, u0: f64, fraction: f64) -> Result<SemanticGeometry, String> {
        match self {
            Self::Line { .. } => Ok(SemanticGeometry::Line {
                start: self.point_at(u0),
                end: self.point_at(u0 + fraction),
            }),
            Self::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => Ok(SemanticGeometry::Arc {
                center: *center,
                normal: *normal,
                radius: *radius,
                start: normalize_signed(start + sweep * u0),
                sweep: sweep * fraction,
            }),
            Self::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => Ok(SemanticGeometry::Ellipse {
                center: *center,
                normal: *normal,
                major_axis: *major_axis,
                ratio: *ratio,
                start: normalize_signed(start + sweep * u0),
                sweep: sweep * fraction,
            }),
            Self::Spline(spline) => spline.with_span(u0, fraction),
        }
    }
}
/// Resolve the trim cuts for a LINE/ARC/CIRCLE/ELLIPSE/SPLINE target.
///
/// The cuts are ordered in the target's own parameter; the piece containing the
/// **projection** of `pick` is kept. A target with no cut that lies wholly inside
/// a closed boundary is deleted — including a CIRCLE/ELLIPSE, which has no ends
/// whose parameter range could stand in for the rule.
///
/// A SPLINE boundary only ever contributes sampled cuts; it is deliberately
/// absent from the containment test (an open sampled curve with no boundary
/// plane — TRIM does not turn the closed flag into a region model), so a
/// no-cut target with a SPLINE in the boundary set is refused as
/// [`PlanRefusal::Unsupported`] instead of being deleted or silently treated as
/// "not inside".
///
/// `Err(reason)` covers the documented degenerate/no-cut/outside-the-span cases so
/// the caller can refuse without touching the database.
pub(crate) fn plan_trim(
    curve: &TargetCurve,
    pick: Point3,
    boundaries: &BoundarySet,
    policy: &TolerancePolicy,
    tol: f64,
) -> Result<TrimResolution, PlanRefusal> {
    let label = curve.label();
    let (span_len, param_tol, u_pick) = target_frame("TRIM", curve, pick, tol)?;

    let mut notes = Vec::new();
    let cuts = collect_cuts(
        curve, boundaries, policy, tol, param_tol, "TRIM", &mut notes,
    )?;

    // No cut at all is the *containment* question for every target kind, so it is
    // answered before the periodic branch: a CIRCLE fully inside a closed
    // boundary must be deleted, not refused for having too few cuts.
    if cuts.is_empty() {
        if boundaries.contains(curve.point_at(0.5), tol) {
            return Ok(TrimResolution {
                plan: TrimPlan::Delete,
                notes,
            });
        }
        if boundaries.has_spline_boundary() {
            return Err(PlanRefusal::Unsupported(
                "TRIM found no intersection between the target and the boundary, and the \
                 closed-SPLINE delete rule is not supported: a SPLINE boundary carries no \
                 closed flag and no boundary plane, so a target wholly inside a closed spline \
                 cannot be tested for containment; it is refused rather than deleted"
                    .into(),
            ));
        }
        return Err("TRIM found no intersection between the target and the boundary".into());
    }

    let (u0, fraction) = if curve.is_periodic() {
        if cuts.len() < 2 {
            return Err(format!(
                "TRIM of a {label} needs at least two boundary intersections to leave an arc; \
                 found {}",
                cuts.len()
            )
            .into());
        }
        periodic_piece(&cuts, u_pick)
    } else {
        let mut breaks = Vec::with_capacity(cuts.len() + 2);
        breaks.push(0.0);
        breaks.extend(cuts.iter().copied());
        breaks.push(1.0);
        let mut kept = None;
        for window in breaks.windows(2) {
            if u_pick + param_tol >= window[0] && u_pick - param_tol <= window[1] {
                kept = Some((window[0], window[1]));
                break;
            }
        }
        let Some((start, end)) = kept else {
            return Err("TRIM could not determine the retained segment".into());
        };
        (start, end - start)
    };

    let kept_len = fraction * span_len;
    if !kept_len.is_finite() || kept_len <= tol {
        return match curve {
            TargetCurve::Line { .. } => Ok(TrimResolution {
                plan: TrimPlan::Delete,
                notes,
            }),
            _ => Err(format!(
                "TRIM would reduce the target {label} to nothing: the kept span is below the \
                 parameter tolerance"
            )
            .into()),
        };
    }
    let geometry = curve.with_span(u0, fraction)?;
    // The target-side honesty note: a SPLINE is replaced by an exact sub-curve whose
    // *cut parameters* came from the sampled intersection. It is reported next to
    // the per-pair approximation notes, not instead of them.
    if let TargetCurve::Spline(spline) = curve {
        spline.note_exact_sub_curve_on_sampled_cuts(&mut notes);
    }
    Ok(TrimResolution {
        plan: TrimPlan::Replace(Box::new(geometry)),
        notes,
    })
}
