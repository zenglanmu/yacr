#![allow(unused_imports, unused_macros)]
use super::*;

/// Equal arc-length marks on a sampled curve, each with its local tangent angle.
pub(crate) fn sampled_marks(
    point_at: impl Fn(f64) -> Point3,
    closed: bool,
    segments: usize,
) -> CadResult<(Vec<(Point3, f64)>, bool)> {
    let table = ArcLengthTable::sample(&point_at);
    let total = table.total();
    let eps = cut_tolerance();
    if !total.is_finite() || total <= eps {
        return Err(refusal(
            "divide.degenerate",
            "the DIVIDE target has no measurable length",
        ));
    }
    let count = if closed { segments } else { segments - 1 };
    let first = if closed { 0 } else { 1 };
    let h = 1e-6;
    let marks = (first..first + count)
        .map(|k| {
            let u = table.parameter_at(total * k as f64 / segments as f64);
            (
                point_at(u),
                direction_angle(point_at(u + h), point_at(u - h)).unwrap_or(0.0),
            )
        })
        .collect();
    Ok((marks, closed))
}
/// The tangent direction angle (radians) from `from` to `to` in the XY plane,
/// or `None` when the direction has no in-plane component (a purely vertical
/// segment) or is non-finite.
pub(crate) fn direction_angle(to: Point3, from: Point3) -> Option<f64> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if !dx.is_finite() || !dy.is_finite() || dx.hypot(dy) <= 1e-12 {
        None
    } else {
        Some(dy.atan2(dx))
    }
}
/// The tangent angle of a LINE/ARC/CIRCLE/SPLINE target at parameter `u`.
pub(crate) fn curve_tangent_angle(curve: &TargetCurve, u: f64) -> Option<f64> {
    let h = 1e-6;
    direction_angle(curve.point_at(u + h), curve.point_at(u - h))
}
