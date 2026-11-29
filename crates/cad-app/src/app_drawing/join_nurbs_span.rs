#![allow(unused_imports, unused_macros)]
use super::*;

/// One rational Bezier span: `points.len() == weights.len()`, degree `len - 1`.
#[derive(Debug, Clone)]
pub(crate) struct Span {
    pub(crate) points: Vec<Point3>,
    pub(crate) weights: Vec<f64>,
}
impl Span {
    pub(crate) fn degree(&self) -> usize {
        self.points.len() - 1
    }

    pub(crate) fn head(&self) -> Point3 {
        self.points[0]
    }

    pub(crate) fn tail(&self) -> Point3 {
        *self.points.last().expect("a span has points")
    }

    pub(crate) fn reversed(self) -> Self {
        let mut points = self.points;
        points.reverse();
        let mut weights = self.weights;
        weights.reverse();
        Span { points, weights }
    }

    /// Exact rational Bezier degree elevation to `degree` (which must be at
    /// least this span's own degree).
    pub(crate) fn elevated(&self, degree: usize) -> Span {
        let mut hom = homogeneous(&self.points, &self.weights);
        while hom.len() - 1 < degree {
            hom = elevate_once(&hom);
        }
        dehomogenize(&hom)
    }
}
/// The homogeneous control points `wᵢ·(x, y, z, 1)` of one rational span.
pub(crate) fn homogeneous(points: &[Point3], weights: &[f64]) -> Vec<[f64; 4]> {
    points
        .iter()
        .zip(weights)
        .map(|(point, weight)| {
            [
                point.x * weight,
                point.y * weight,
                point.z * weight,
                *weight,
            ]
        })
        .collect()
}
/// Divide homogeneous control points back into Euclidean points + weights.
pub(crate) fn dehomogenize(hom: &[[f64; 4]]) -> Span {
    let mut points = Vec::with_capacity(hom.len());
    let mut weights = Vec::with_capacity(hom.len());
    for entry in hom {
        let weight = entry[3];
        if weight.abs() <= 1e-300 {
            points.push(Point3 {
                x: entry[0],
                y: entry[1],
                z: entry[2],
            });
            weights.push(1.0);
        } else {
            points.push(Point3 {
                x: entry[0] / weight,
                y: entry[1] / weight,
                z: entry[2] / weight,
            });
            weights.push(weight);
        }
    }
    Span { points, weights }
}
/// One exact rational Bezier degree-elevation step (homogeneous form).
pub(crate) fn elevate_once(hom: &[[f64; 4]]) -> Vec<[f64; 4]> {
    let degree = hom.len() - 1;
    let mut elevated = Vec::with_capacity(hom.len() + 1);
    for index in 0..=degree + 1 {
        let alpha = index as f64 / (degree + 1) as f64;
        let mut entry = [0.0_f64; 4];
        if index > 0 {
            for (slot, value) in entry.iter_mut().zip(hom[index - 1]) {
                *slot += alpha * value;
            }
        }
        if index <= degree {
            for (slot, value) in entry.iter_mut().zip(hom[index]) {
                *slot += (1.0 - alpha) * value;
            }
        }
        elevated.push(entry);
    }
    elevated
}
/// One LINE as a degree-1 span.
pub(crate) fn line_span(start: Point3, end: Point3) -> CadResult<Span> {
    if !is_finite_point(start) || !is_finite_point(end) {
        return Err(invalid(
            "join.degenerate",
            "a LINE has a non-finite endpoint",
        ));
    }
    if distance(start, end) <= join_tolerance() {
        return Err(invalid("join.degenerate", "a LINE has no length to join"));
    }
    Ok(Span {
        points: vec![start, end],
        weights: vec![1.0, 1.0],
    })
}
/// One ARC as exact rational quadratic spans (each at most a quarter turn).
pub(crate) fn arc_spans(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
) -> CadResult<Vec<Span>> {
    let radius = radius.abs();
    if !is_finite_point(center) || !is_finite_point(normal) {
        return Err(invalid("join.degenerate", "an ARC is not finite"));
    }
    if !radius.is_finite() || radius <= join_tolerance() {
        return Err(invalid("join.degenerate", "an ARC has no radius"));
    }
    if !sweep.is_finite() || sweep.abs() <= angle_tolerance(radius) {
        return Err(invalid("join.degenerate", "an ARC has no sweep"));
    }
    if sweep.abs() > std::f64::consts::TAU + angle_tolerance(radius) {
        return Err(unsupported(
            "join.sweep_overflow",
            "an ARC of more than one full turn has no single exact rational span chain",
        ));
    }
    let (ax, ay, _) = arbitrary_axis(normal);
    let parts = (sweep.abs() / std::f64::consts::FRAC_PI_2).ceil() as usize;
    let parts = parts.clamp(1, 4);
    let step = sweep / parts as f64;
    let point = |angle: f64| {
        add(
            center,
            add(
                scale(ax, radius * angle.cos()),
                scale(ay, radius * angle.sin()),
            ),
        )
    };
    let mut spans = Vec::with_capacity(parts);
    for index in 0..parts {
        let first = start + step * index as f64;
        let middle = first + step * 0.5;
        let weight = (step * 0.5).cos();
        if weight <= 1e-12 {
            return Err(invalid(
                "join.degenerate",
                "an ARC span has no finite rational weight",
            ));
        }
        // The middle control point is the intersection of the end tangents,
        // `r / cos(Δ/2)` from the centre along the mid-angle.
        let apex = add(
            center,
            add(
                scale(ax, radius / weight * middle.cos()),
                scale(ay, radius / weight * middle.sin()),
            ),
        );
        spans.push(Span {
            points: vec![point(first), apex, point(first + step)],
            weights: vec![1.0, weight, 1.0],
        });
    }
    Ok(spans)
}
/// One ELLIPSE (elliptical arc) as exact rational quadratic spans.
///
/// The ellipse is the affine image `P(a) = c + M·cos a + N·sin a` of the unit
/// circle (`M` = the stored major-radius vector, `N = cross(normal, M)·ratio`).
/// Affine maps commute with the rational Bezier construction, so the circular
/// spans map directly: the same weights `[1, cos(Δ/2), 1]` and the middle
/// control point `c + (M·cos(mid) + N·sin(mid)) / cos(Δ/2)`. The result is the
/// stored ellipse to the last bit — no sampling, no refit.
pub(crate) fn ellipse_spans(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> CadResult<Vec<Span>> {
    if !is_finite_point(center) || !is_finite_point(normal) || !is_finite_point(major_axis) {
        return Err(invalid("join.degenerate", "an ELLIPSE is not finite"));
    }
    let major_length = length(major_axis);
    if !major_length.is_finite() || major_length <= join_tolerance() {
        return Err(invalid("join.degenerate", "an ELLIPSE has no major axis"));
    }
    // No stored ellipse uses a negative ratio (`join_plan` and the representation
    // both reject it); a non-positive ratio has no second axis to span.
    if !ratio.is_finite() || ratio <= 0.0 {
        return Err(invalid(
            "join.degenerate",
            "an ELLIPSE has no valid minor/major ratio",
        ));
    }
    let normal = normalize(normal);
    if length(cross(normal, major_axis)) <= join_tolerance() {
        return Err(invalid(
            "join.degenerate",
            "an ELLIPSE has no second axis (its normal is parallel to the major axis)",
        ));
    }
    if !start.is_finite() {
        return Err(invalid(
            "join.degenerate",
            "an ELLIPSE has a non-finite start angle",
        ));
    }
    let angle_tol = angle_tolerance(major_length);
    if !sweep.is_finite() || sweep.abs() <= angle_tol {
        return Err(invalid("join.degenerate", "an ELLIPSE has no sweep"));
    }
    if sweep.abs() > std::f64::consts::TAU + angle_tol {
        return Err(unsupported(
            "join.sweep_overflow",
            "an ELLIPSE arc of more than one full turn has no single exact rational span chain",
        ));
    }
    let minor_axis = scale(cross(normal, major_axis), ratio);
    let parts = (sweep.abs() / std::f64::consts::FRAC_PI_2).ceil() as usize;
    let parts = parts.clamp(1, 4);
    let step = sweep / parts as f64;
    let point = |angle: f64| {
        add(
            center,
            add(
                scale(major_axis, angle.cos()),
                scale(minor_axis, angle.sin()),
            ),
        )
    };
    let mut spans = Vec::with_capacity(parts);
    for index in 0..parts {
        let first = start + step * index as f64;
        let middle = first + step * 0.5;
        let weight = (step * 0.5).cos();
        if weight <= 1e-12 {
            return Err(invalid(
                "join.degenerate",
                "an ELLIPSE span has no finite rational weight",
            ));
        }
        // The middle control point is the affine image of the circular tangent
        // intersection: the axes' mid-angle vector scaled by `1 / cos(Δ/2)`.
        let apex = add(
            center,
            scale(
                add(
                    scale(major_axis, middle.cos()),
                    scale(minor_axis, middle.sin()),
                ),
                1.0 / weight,
            ),
        );
        spans.push(Span {
            points: vec![point(first), apex, point(first + step)],
            weights: vec![1.0, weight, 1.0],
        });
    }
    Ok(spans)
}
/// An open POLYLINE as straight degree-1 spans and exact rational arc spans.
pub(crate) fn polyline_spans(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
) -> CadResult<Vec<Span>> {
    if closed {
        return Err(invalid(
            "join.closed_object",
            "a closed polyline cannot be joined into another polyline",
        ));
    }
    if points.len() < 2 {
        return Err(invalid(
            "join.degenerate",
            "a polyline needs at least two vertices",
        ));
    }
    if !points.iter().all(|point| is_finite_point(*point)) {
        return Err(invalid(
            "join.degenerate",
            "a polyline has a non-finite vertex",
        ));
    }
    let segments = points.len() - 1;
    if bulges.len() < segments.saturating_sub(1) {
        return Err(unsupported(
            "join.unsupported",
            format!(
                "a polyline with {} vertices and {} bulges is not addressable",
                points.len(),
                bulges.len()
            ),
        ));
    }
    let bulge_at = |index: usize| bulges.get(index).copied().unwrap_or(0.0);
    if (0..segments).any(|index| bulge_at(index).abs() > 1e-12) && !is_xy_parallel(points) {
        return Err(unsupported(
            "join.noncoplanar",
            "a bulged polyline must lie in the +Z plane; its arcs have no plane otherwise",
        ));
    }
    let plane_normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let mut spans = Vec::with_capacity(segments);
    for index in 0..segments {
        let (start, end) = (points[index], points[index + 1]);
        let bulge = bulge_at(index);
        if !bulge.is_finite() {
            return Err(invalid(
                "join.degenerate",
                format!("polyline segment {index} has a non-finite bulge"),
            ));
        }
        if bulge.abs() <= 1e-12 {
            spans.push(line_span(start, end)?);
            continue;
        }
        let Some(SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start: angle,
            sweep,
        }) = bulge_arc_geometry(start, end, bulge, plane_normal)
        else {
            return Err(invalid(
                "join.degenerate",
                format!("polyline segment {index} has a bulge with no arc"),
            ));
        };
        spans.extend(arc_spans(center, normal, radius, angle, sweep)?);
    }
    Ok(spans)
}
