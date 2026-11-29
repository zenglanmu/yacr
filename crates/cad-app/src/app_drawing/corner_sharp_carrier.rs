#![allow(unused_imports, unused_macros)]
use super::*;

/// The finite carrier geometry a conic participant is intersected as.
pub(crate) fn carrier(curve: &Curve) -> Result<SemanticGeometry, String> {
    match curve {
        Curve::Line { start, end } => Ok(SemanticGeometry::Line {
            start: *start,
            end: *end,
        }),
        Curve::Circle { center, radius } => Ok(SemanticGeometry::Circle {
            center: *center,
            normal: pt(0.0, 0.0, 1.0),
            radius: *radius,
        }),
        Curve::Arc {
            center,
            radius,
            start,
            sweep,
        } => Ok(SemanticGeometry::Arc {
            center: *center,
            normal: pt(0.0, 0.0, 1.0),
            radius: *radius,
            start: *start,
            sweep: *sweep,
        }),
        Curve::Ellipse(_) | Curve::Spline(_) => Err(format!(
            "FILLET.unsupported_pair: the conic sharp-corner path needs LINE/CIRCLE/ARC, got {}",
            curve.label()
        )),
    }
}
pub(crate) fn conic_z_extent(curve: &Curve) -> (f64, f64) {
    match curve {
        Curve::Line { start, end } => (start.z.min(end.z), start.z.max(end.z)),
        Curve::Circle { center, .. } | Curve::Arc { center, .. } => (center.z, center.z),
        Curve::Ellipse(ellipse) => (ellipse.center.z, ellipse.center.z),
        Curve::Spline(spline) => (spline.z(), spline.z()),
    }
}
/// Trim one conic participant at the corner (a CIRCLE is never trimmed).
pub(crate) fn conic_trim(
    curve: &Curve,
    corner: Point3,
    pick: Point3,
    tol: f64,
) -> Result<Option<GeometryUpdate>, String> {
    match curve {
        Curve::Line { start, end } => {
            retarget_pick_side((*start, *end), pick, corner, tol, "FILLET").map(Some)
        }
        Curve::Arc {
            center,
            start,
            sweep,
            ..
        } => trim_arc_to(*center, *start, *sweep, corner, pick, tol).map(Some),
        Curve::Circle { .. } => Ok(None),
        Curve::Ellipse(_) | Curve::Spline(_) => Err(format!(
            "FILLET.unsupported_pair: the conic sharp-corner path cannot trim {}",
            curve.label()
        )),
    }
}
/// A segment on the line's own infinite line, long enough to contain `other`.
///
/// The reach rule is `trim_cuts::line_probe`'s (every crossing with `other` lies
/// inside its bounding box, and `(|box_center − mid| + diag + len)·1.5 + 1.0` covers
/// that with a world unit to spare); it is restated here because FILLET has one
/// other object instead of a TRIM/EXTEND boundary set. Overshooting is harmless:
/// only a real crossing of the other object survives the intersection call.
pub(crate) fn line_probe(
    start: Point3,
    end: Point3,
    other: &SemanticGeometry,
    tol: f64,
) -> Result<SemanticGeometry, String> {
    let direction = sub(end, start);
    let len = length(direction);
    if !len.is_finite() || len <= tol {
        return Err("FILLET.degenerate_line: the picked LINE has no direction".into());
    }
    let unit = scale(direction, 1.0 / len);
    let mut bounds = cad_geometry::BoundsAccumulator::new();
    bounds.add_geometry(other);
    let bounds = bounds.finish().ok_or_else(|| {
        "FILLET.no_corner_intersection: the other picked object has no finite extent".to_string()
    })?;
    let box_center = scale(add(bounds.min, bounds.max), 0.5);
    let diagonal = length(sub(bounds.max, bounds.min));
    let midpoint = scale(add(start, end), 0.5);
    let reach = (length(sub(box_center, midpoint)) + diagonal + len) * 1.5 + 1.0;
    Ok(SemanticGeometry::Line {
        start: sub(start, scale(unit, reach)),
        end: add(end, scale(unit, reach)),
    })
}
/// The parameter candidates of a spline↔spline corner: local minima of the
/// point-to-curve distance, refined by golden section.
pub(crate) fn distance_corner_minima(
    profile: &Profile,
    other: &Other,
    low: f64,
    high: f64,
) -> Vec<f64> {
    if !low.is_finite() || !high.is_finite() || high <= low {
        return Vec::new();
    }
    let distance_at = |parameter: f64| {
        let point = profile.point(parameter);
        other
            .closest(point)
            .map(|closest| closest.distance)
            .unwrap_or(f64::INFINITY)
    };
    let span = high - low;
    let values: Vec<f64> = (0..=SAMPLES)
        .map(|index| distance_at(low + span * (index as f64) / (SAMPLES as f64)))
        .collect();
    let mut minima = Vec::new();
    for index in 1..values.len().saturating_sub(1) {
        let (previous, middle, next) = (values[index - 1], values[index], values[index + 1]);
        if !middle.is_finite() || middle > previous || middle > next {
            continue;
        }
        let bracket_low = low + span * ((index - 1) as f64) / (SAMPLES as f64);
        let bracket_high = low + span * ((index + 1) as f64) / (SAMPLES as f64);
        minima.push(minimise_scalar(
            &distance_at,
            bracket_low,
            bracket_high,
            CORNER_ITERATIONS,
        ));
    }
    minima
}
/// World acceptance of a numeric corner, relative to the point's own scale.
pub(crate) fn numeric_acceptance(point: Point3, tol: f64) -> f64 {
    (NUMERIC_RELATIVE * (1.0 + point.x.abs() + point.y.abs() + point.z.abs())).max(tol)
}
/// Order two corners by their picks score, keeping the first on an exact tie.
pub(crate) fn score_order(a: &Corner, b: &Corner) -> std::cmp::Ordering {
    a.score
        .partial_cmp(&b.score)
        .unwrap_or(std::cmp::Ordering::Equal)
}
/// Keep a corner unless the same point was already recorded within `accept`.
pub(crate) fn push_corner(corners: &mut Vec<Corner>, corner: Corner, accept: f64) {
    if corners
        .iter()
        .any(|existing| distance(existing.point, corner.point) <= accept.max(1e-12))
    {
        return;
    }
    corners.push(corner);
}
