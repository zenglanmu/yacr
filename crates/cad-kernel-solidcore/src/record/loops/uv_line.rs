#![allow(unused_imports, unused_macros)]
use super::*;

/// A line segment in the face's `(u, v)`, as the exact degree-1 spline the
/// record asks for.
///
/// This is not a placeholder: the modeler measures area/centroid/inertia by
/// integrating over trimmed faces in surface parameters, so a pcurve that does
/// not match the loop would report a zero-area (or wrongly-trimmed) face even
/// though the volume integral still agreed.
pub(crate) fn uv_line(
    origin: Point3,
    u_axis: Point3,
    v_axis: Point3,
    start: Point3,
    end: Point3,
) -> Curve2 {
    let uv = |p: Point3| {
        let offset = sub(p, origin);
        [dot(offset, u_axis), dot(offset, v_axis)]
    };
    Curve2::Spline {
        knots: vec![0.0, 0.0, 1.0, 1.0],
        points: vec![uv(start), uv(end)],
    }
}
/// The modelled rectangle in the plane's `(u, v)`, around the loop with padding.
pub(crate) fn domain(
    origin: Point3,
    u_axis: Point3,
    v_axis: Point3,
    corners: &[Point3],
) -> [[f64; 2]; 2] {
    let (mut u_min, mut u_max) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut v_min, mut v_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for corner in corners {
        let offset = sub(*corner, origin);
        let u = dot(offset, u_axis);
        let v = dot(offset, v_axis);
        u_min = u_min.min(u);
        u_max = u_max.max(u);
        v_min = v_min.min(v);
        v_max = v_max.max(v);
    }
    if !u_min.is_finite() || !u_max.is_finite() || !v_min.is_finite() || !v_max.is_finite() {
        // No usable corner (unreachable: loops are non-empty and finite); a unit
        // square keeps the record structurally valid rather than emitting NaN.
        return [[-1.0, 1.0], [-1.0, 1.0]];
    }
    let extent = (u_max - u_min).max(v_max - v_min).max(1e-9);
    let pad = (extent * 0.05).max(1e-6);
    [[u_min - pad, u_max + pad], [v_min - pad, v_max + pad]]
}
/// Fill each edge's list of uses exactly as the record's radial cycle expects:
/// every use of every loop, in walk order, with `upper = !forward`.
pub(crate) fn list_uses(record: &mut Record) {
    for edge in &mut record.edges {
        edge.uses.clear();
    }
    for (face_index, face) in record.faces.iter().enumerate() {
        for (loop_index, loop_) in face.loops.iter().enumerate() {
            if let Loop::Edges { edges } = loop_ {
                for (position, use_) in edges.iter().enumerate() {
                    let target = &mut record.edges[use_.edge as usize];
                    target.uses.push(EdgeUseRef {
                        face: face_index as u32,
                        r#loop: loop_index as u32,
                        position: position as u32,
                        upper: !use_.forward,
                    });
                }
            }
        }
    }
}
pub(crate) fn boundary_kind(curve: &BrepCurve) -> &'static str {
    match curve {
        BrepCurve::Line { .. } => "line",
        BrepCurve::Circle { .. } => "circle",
        BrepCurve::Arc { .. } => "arc",
        BrepCurve::Unsupported { .. } => "unsupported",
    }
}
