#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve the kept piece(s) of an **open** LWPOLYLINE.
pub(crate) fn open_polyline_pieces(
    curve: &PolylineCurve,
    u_a: f64,
    u_b: f64,
    param_tol: f64,
) -> CadResult<Vec<SemanticGeometry>> {
    let n = curve.segment_count() as f64;
    if !u_a.is_finite() || u_a < -param_tol || u_a > n + param_tol {
        return Err(refusal(
            "break.pick_outside_span",
            format!(
                "the first BREAK pick projects outside the target polyline (parameter {u_a:.9}, \
                 the target spans [0, {n}])"
            ),
        ));
    }
    if !u_b.is_finite() {
        return Err(refusal(
            "break.projection_failed",
            "the second BREAK pick projected to a non-finite polyline parameter",
        ));
    }
    // The second pick may be off the polyline: it is projected to the nearest
    // point and clamped onto the polyline's own span.
    let u1 = u_a.clamp(0.0, n).min(u_b.clamp(0.0, n));
    let u2 = u_a.clamp(0.0, n).max(u_b.clamp(0.0, n));
    if u2 - u1 <= param_tol {
        return Err(refusal(
            "break.zero_span",
            "the two BREAK picks project to the same point; there is no span to remove",
        ));
    }
    if u1 <= param_tol && u2 >= n - param_tol {
        return Err(refusal(
            "break.whole_curve",
            "the two BREAK picks span the whole polyline; BREAK does not delete the object \
             (use ERASE)",
        ));
    }
    let mut pieces = Vec::with_capacity(2);
    if u1 > param_tol {
        pieces.push(curve.sub_curve(0.0, u1)?);
    }
    if u2 < n - param_tol {
        pieces.push(curve.sub_curve(u2, n)?);
    }
    Ok(pieces)
}
/// Resolve the kept complement of a **closed** LWPOLYLINE.
///
/// The removed span is the forward span from the first pick to the second; the
/// kept piece is the forward span from the second pick back to the first,
/// wrapping through the seam. The result is one **open** polyline whose first
/// vertex is the second break point.
pub(crate) fn closed_polyline_pieces(
    curve: &PolylineCurve,
    u_a: f64,
    u_b: f64,
    param_tol: f64,
) -> CadResult<Vec<SemanticGeometry>> {
    let n = curve.segment_count() as f64;
    if !u_a.is_finite() || !u_b.is_finite() {
        return Err(refusal(
            "break.projection_failed",
            "a BREAK pick projected to a non-finite polyline parameter",
        ));
    }
    let first = u_a.rem_euclid(n);
    let second = u_b.rem_euclid(n);
    let removed = (second - first).rem_euclid(n);
    if removed <= param_tol {
        return Err(refusal(
            "break.zero_span",
            "the two BREAK picks project to the same point; there is no span to remove",
        ));
    }
    if n - removed <= param_tol {
        return Err(refusal(
            "break.whole_curve",
            "the two BREAK picks span the whole polyline; BREAK does not delete the object \
             (use ERASE)",
        ));
    }
    let kept_end = if first > second { first } else { first + n };
    Ok(vec![curve.sub_curve(second, kept_end)?])
}
/// Resolve the kept piece(s) of an ELLIPSE or an elliptical arc.
///
/// AutoCAD's BREAK removes the forward (sweep-direction) span from the first
/// pick to the second and keeps the complement:
///
/// * a **full** ELLIPSE has no ends, so the complement is one elliptical arc in
///   the original entity (type key `AcDbEllipse`, `start = start + sweep·u₂`,
///   `sweep = sweep·(1 − (u₂ − u₁))`);
/// * a **partial ELLIPSE** (an elliptical arc) is an open target: the kept
///   pieces are `[0, u₁]` and `[u₂, 1]` along its own sweep, exactly the ARC
///   rule. The first pick must project inside the arc's own span; the second is
///   projected/clamped onto it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ellipse_pieces(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
    first: Point3,
    second: Point3,
    tol: f64,
) -> CadResult<Vec<SemanticGeometry>> {
    let (major, minor) = ellipse_axes(center, normal, major_axis, ratio, tol)?;
    if !sweep.is_finite() || sweep.abs() <= tol {
        return Err(refusal(
            "break.projection_failed",
            "the BREAK target ELLIPSE is degenerate (zero sweep)",
        ));
    }
    if sweep.abs() > TAU + 1e-9 {
        return Err(refusal(
            "break.projection_failed",
            format!(
                "the BREAK target ELLIPSE sweeps more than one full turn ({sweep}); its \
                 parameter has no single period"
            ),
        ));
    }
    // The angular pick tolerance is expressed in the target's own `u` units, so
    // it is the world tolerance over one unit of parameter (the arc length of the
    // full sweep at the major radius).
    let param_tol = (tol / (sweep.abs() * cad_geometry::length(major).max(tol))).max(1e-12);
    let angle_a = ellipse_pick_param(center, major, minor, first, tol).ok_or_else(|| {
        refusal(
            "break.projection_failed",
            "the first BREAK pick has no projection onto the ellipse",
        )
    })?;
    let angle_b = ellipse_pick_param(center, major, minor, second, tol).ok_or_else(|| {
        refusal(
            "break.projection_failed",
            "the second BREAK pick has no projection onto the ellipse",
        )
    })?;
    // Fold each raw eccentric angle onto the ellipse's own parameter period in
    // its sweep direction (the stored `start` and sweep sign matter).
    let normalised = |angle: f64| {
        let delta = if sweep >= 0.0 {
            norm_tau(angle - start)
        } else {
            norm_tau(start - angle)
        };
        delta / sweep.abs()
    };
    let u_a = normalised(angle_a);
    let u_b = normalised(angle_b);
    if sweep.abs() < TAU - 1e-9 {
        // A partial ELLIPSE is an open elliptical arc: the first pick must lie on
        // the arc's own sweep, the second is projected/clamped onto it.
        if !u_a.is_finite() || u_a < -param_tol || u_a > 1.0 + param_tol {
            return Err(refusal(
                "break.pick_outside_span",
                format!(
                    "the first BREAK pick projects outside the elliptical arc (parameter \
                     {u_a:.9}, the target spans [0, 1])"
                ),
            ));
        }
        if !u_b.is_finite() {
            return Err(refusal(
                "break.projection_failed",
                "the second BREAK pick projected to a non-finite parameter",
            ));
        }
        let u1 = u_a.clamp(0.0, 1.0).min(u_b.clamp(0.0, 1.0));
        let u2 = u_a.clamp(0.0, 1.0).max(u_b.clamp(0.0, 1.0));
        if u2 - u1 <= param_tol {
            return Err(refusal(
                "break.zero_span",
                "the two BREAK picks project to the same point; there is no span to remove",
            ));
        }
        if u1 <= param_tol && u2 >= 1.0 - param_tol {
            return Err(refusal(
                "break.whole_curve",
                "the two BREAK picks span the whole target; BREAK does not delete the object \
                 (use ERASE)",
            ));
        }
        let mut pieces = Vec::with_capacity(2);
        if u1 > param_tol {
            pieces.push(SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep: sweep * u1,
            });
        }
        if u2 < 1.0 - param_tol {
            pieces.push(SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start: start + sweep * u2,
                sweep: sweep * (1.0 - u2),
            });
        }
        return Ok(pieces);
    }
    // A full ELLIPSE is periodic: both parameters wrap into one period and the
    // kept piece is the complement wrapping through the seam.
    let u_a = u_a.rem_euclid(1.0);
    let u_b = u_b.rem_euclid(1.0);
    let (u1, u2) = if u_a <= u_b { (u_a, u_b) } else { (u_b, u_a) };
    let removed = u2 - u1;
    if removed <= param_tol {
        return Err(refusal(
            "break.zero_span",
            "the two BREAK picks project to the same point; there is no span to remove",
        ));
    }
    if 1.0 - removed <= param_tol {
        return Err(refusal(
            "break.whole_curve",
            "the two BREAK picks span the whole target; BREAK does not delete the object \
             (use ERASE)",
        ));
    }
    Ok(vec![SemanticGeometry::Ellipse {
        center,
        normal,
        major_axis,
        ratio,
        start: start + sweep * u2,
        sweep: sweep * (1.0 - removed),
    }])
}
/// The ellipse's major-axis and minor-axis vectors.
pub(crate) fn ellipse_axes(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    tol: f64,
) -> CadResult<(Point3, Point3)> {
    let major_len = cad_geometry::length(major_axis);
    let normal_len = cad_geometry::length(normal);
    let ratio = ratio.abs();
    if !major_len.is_finite()
        || major_len <= tol
        || !normal_len.is_finite()
        || normal_len <= tol
        || !ratio.is_finite()
        || ratio <= tol
        || !is_finite_point(center)
    {
        return Err(refusal(
            "break.projection_failed",
            "the BREAK target ELLIPSE is degenerate",
        ));
    }
    let unit_major = cad_geometry::scale(major_axis, 1.0 / major_len);
    let cross = cad_geometry::cross(normal, unit_major);
    let cross_len = cad_geometry::length(cross);
    if !cross_len.is_finite() || cross_len <= tol {
        return Err(refusal(
            "break.projection_failed",
            "the BREAK target ELLIPSE has a degenerate minor axis",
        ));
    }
    let unit_minor = cad_geometry::scale(cross, 1.0 / cross_len);
    let minor = cad_geometry::scale(unit_minor, major_len * ratio);
    Ok((major_axis, minor))
}
/// The ellipse parameter (raw eccentric angle) nearest the picked point.
pub(crate) fn ellipse_pick_param(
    center: Point3,
    major: Point3,
    minor: Point3,
    pick: Point3,
    tol: f64,
) -> Option<f64> {
    let offset = cad_geometry::sub(pick, center);
    let major_len = cad_geometry::length(major);
    let minor_len = cad_geometry::length(minor);
    if major_len <= tol || minor_len <= tol {
        return None;
    }
    let qx = cad_geometry::dot(offset, major) / (major_len * major_len);
    let qy = cad_geometry::dot(offset, minor) / (minor_len * minor_len);
    if qx.hypot(qy) <= 1e-12 {
        return None;
    }
    Some(qy.atan2(qx))
}
