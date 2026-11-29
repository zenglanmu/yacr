#![allow(unused_imports, unused_macros)]
use super::*;

/// The exact point-to-segment distance.
pub(crate) fn distance_to_segment(point: Point3, start: Point3, end: Point3) -> f64 {
    let chord = sub(end, start);
    let length_squared = dot(chord, chord);
    if length_squared <= f64::MIN_POSITIVE {
        return distance(point, start);
    }
    let t = (dot(sub(point, start), chord) / length_squared).clamp(0.0, 1.0);
    distance(
        point,
        Point3 {
            x: start.x + chord.x * t,
            y: start.y + chord.y * t,
            z: start.z + chord.z * t,
        },
    )
}
/// The point-to-bulge-arc distance: the radius gap inside the sweep, otherwise the
/// nearer endpoint.
pub(crate) fn distance_to_arc(
    point: Point3,
    center: Point3,
    normal: Point3,
    start: Point3,
    end: Point3,
) -> f64 {
    let radius = distance(center, start);
    let Some(axis) = unit(normal) else {
        return distance(point, start).min(distance(point, end));
    };
    let (axis_x, axis_y) = {
        let (x, y, _) = cad_geometry::arbitrary_axis(axis);
        (x, y)
    };
    let angle_of = |p: Point3| -> f64 {
        let offset = sub(p, center);
        dot(offset, axis_y).atan2(dot(offset, axis_x))
    };
    let mut sweep = angle_of(end) - angle_of(start);
    while sweep > std::f64::consts::PI {
        sweep -= std::f64::consts::TAU;
    }
    while sweep <= -std::f64::consts::PI {
        sweep += std::f64::consts::TAU;
    }
    let mut offset = angle_of(point) - angle_of(start);
    while offset > std::f64::consts::PI {
        offset -= std::f64::consts::TAU;
    }
    while offset <= -std::f64::consts::PI {
        offset += std::f64::consts::TAU;
    }
    let inside = if sweep >= 0.0 {
        offset >= 0.0 && offset <= sweep
    } else {
        offset <= 0.0 && offset >= sweep
    };
    if inside {
        (distance(point, center) - radius).abs()
    } else {
        distance(point, start).min(distance(point, end))
    }
}
/// The endpoint set of an open curve (a `LINE` uses its vertices, the rest their
/// tessellation ends).
pub(crate) fn curve_endpoints(
    engine: &DefaultGeometryEngine,
    geometry: &SemanticGeometry,
    policy: &TolerancePolicy,
) -> CadResult<Vec<Point3>> {
    match geometry {
        SemanticGeometry::Line { start, end } => Ok(vec![*start, *end]),
        SemanticGeometry::Arc { .. }
        | SemanticGeometry::Polyline { .. }
        | SemanticGeometry::Spline { .. } => {
            let points = engine.tessellate_curve(geometry, policy)?;
            let mut endpoints = Vec::new();
            if let Some(first) = points.first() {
                endpoints.push(*first);
            }
            if let Some(last) = points.last() {
                if endpoints.first() != Some(last) {
                    endpoints.push(*last);
                }
            }
            Ok(endpoints)
        }
        _ => Ok(Vec::new()),
    }
}
/// Whether two contact-point lists share a contact within `tolerance`.
pub(crate) fn shares_contact(left: &[Point3], right: &[Point3], tolerance: f64) -> bool {
    left.iter()
        .any(|p| right.iter().any(|q| distance(*p, *q) <= tolerance))
}
/// The contact tolerance: the engine's world computation tolerance.
pub(crate) fn contact_tolerance(policy: &TolerancePolicy) -> f64 {
    policy.computation_world.max(1e-9)
}
/// `normalize` without the zero-length passthrough: `None` for a zero vector.
pub(crate) fn unit(vector: Point3) -> Option<Point3> {
    let magnitude = length(vector);
    (magnitude.is_finite() && magnitude > 0.0).then(|| normalize(vector))
}
/// A command refusal carrying its stable reason code.
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
