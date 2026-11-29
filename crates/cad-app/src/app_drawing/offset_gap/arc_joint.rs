#![allow(unused_imports, unused_macros)]
use super::*;

/// The joint at source vertex `index` for the arc-aware arm.
#[allow(clippy::too_many_arguments)]
pub(crate) fn arc_joint(
    index: usize,
    points: &[Point3],
    dirs: &[Point3],
    offset: &[OffsetSegment],
    normal: Point3,
    signed: f64,
    gap: OffsetGapType,
    tol: f64,
    ax: Point3,
    ay: Point3,
) -> CadResult<JointVertices> {
    let segments = offset.len();
    let previous = (index + segments - 1) % segments;
    let vertex = points[index];
    let first = segment_end_point(&offset[previous], ax, ay);
    let second = segment_start_point(&offset[index], ax, ay);
    // A gap is a local **divergence**, decided from the two traversal tangents
    // alone (never from an intersection, which legitimately does not exist at a
    // gap): offsetting to the outer side of a turn (`signed · turn < 0`) leaves a
    // gap, offsetting to the inner side crosses the carriers and the miter trims.
    // The tangents are the source segments' own tangents at the vertex — a
    // concentric/shifted offset preserves them — so the sign test is exact for
    // line/line, line/arc and arc/arc joints alike.
    let diverges = if gap == OffsetGapType::Sharp {
        false
    } else {
        let previous_direction = segment_end_direction(&offset[previous], ax, ay);
        let next_direction = segment_start_direction(&offset[index], ax, ay);
        let turn = dot(cross(previous_direction, next_direction), normal)
            .atan2(dot(previous_direction, next_direction));
        turn.is_finite() && signed * turn < 0.0
    };
    if !diverges {
        let miter = join_vertex(index, points, dirs, offset, normal, signed, tol)?;
        return Ok(JointVertices::Miter(miter));
    }
    match gap {
        OffsetGapType::Sharp => {
            // Unreachable by the `diverges` guard; keeps the match total.
            let miter = join_vertex(index, points, dirs, offset, normal, signed, tol)?;
            Ok(JointVertices::Miter(miter))
        }
        OffsetGapType::Chamfer => Ok(JointVertices::Gap {
            first,
            second,
            bulge: 0.0,
        }),
        OffsetGapType::Fillet => {
            let bulge = fillet_bulge(first, second, vertex, normal)?;
            Ok(JointVertices::Gap {
                first,
                second,
                bulge,
            })
        }
    }
}
/// The untrimmed start point of one offset segment.
pub(crate) fn segment_start_point(segment: &OffsetSegment, ax: Point3, ay: Point3) -> Point3 {
    match segment {
        OffsetSegment::Line { start, .. } => *start,
        OffsetSegment::Arc(arc) => arc.point_at(arc.start, ax, ay),
    }
}
/// The untrimmed end point of one offset segment.
pub(crate) fn segment_end_point(segment: &OffsetSegment, ax: Point3, ay: Point3) -> Point3 {
    match segment {
        OffsetSegment::Line { end, .. } => *end,
        OffsetSegment::Arc(arc) => arc.point_at(arc.start + arc.sweep, ax, ay),
    }
}
/// The unit traversal direction at one offset segment's start.
pub(crate) fn segment_start_direction(segment: &OffsetSegment, ax: Point3, ay: Point3) -> Point3 {
    match segment {
        OffsetSegment::Line { start, end } => unit_or_zero(sub(*end, *start)),
        OffsetSegment::Arc(arc) => arc_tangent(arc, arc.start, ax, ay),
    }
}
/// The unit traversal direction at one offset segment's end.
pub(crate) fn segment_end_direction(segment: &OffsetSegment, ax: Point3, ay: Point3) -> Point3 {
    match segment {
        OffsetSegment::Line { start, end } => unit_or_zero(sub(*end, *start)),
        OffsetSegment::Arc(arc) => arc_tangent(arc, arc.start + arc.sweep, ax, ay),
    }
}
/// The unit tangent of an arc at one angle, in its stored traversal direction.
pub(crate) fn arc_tangent(arc: &SourceArc, angle: f64, ax: Point3, ay: Point3) -> Point3 {
    let tangent = add(scale(ax, -angle.sin()), scale(ay, angle.cos()));
    if arc.sweep < 0.0 {
        scale(tangent, -1.0)
    } else {
        tangent
    }
}
/// A unit vector, or zero for a degenerate input (unreachable for a validated
/// offset segment; a zero direction simply makes the gap test false).
pub(crate) fn unit_or_zero(vector: Point3) -> Point3 {
    let len = length(vector);
    if len.is_finite() && len > 0.0 {
        scale(vector, 1.0 / len)
    } else {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}
/// Refuse a gapped offset whose offset **line** segment folded back or vanished.
pub(crate) fn require_no_line_collapse_gapped(
    out: &[Point3],
    offset: &[OffsetSegment],
    joint_first: &[usize],
    joint_last: &[usize],
    dirs: &[Point3],
    closed: bool,
    tol: f64,
) -> CadResult<()> {
    for (index, segment) in offset.iter().enumerate() {
        if matches!(segment, OffsetSegment::Arc(_)) {
            continue;
        }
        let next = if closed {
            (index + 1) % offset.len()
        } else {
            index + 1
        };
        let piece = sub(out[joint_first[next]], out[joint_last[index]]);
        let len = length(piece);
        let along = dot(piece, dirs[index]);
        if !len.is_finite() || len <= tol || !along.is_finite() || along <= tol {
            return Err(CadError::Unsupported(format!(
                "OFFSET offset.collapsed: offset segment {index} collapses to zero length or \
                 folds back (it would self-intersect at its vertex)"
            )));
        }
    }
    Ok(())
}
