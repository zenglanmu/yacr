#![allow(unused_imports, unused_macros)]
use super::*;

/// The pair's touching point when the two offset carriers are **tangent**.
///
/// `None` when they are not tangent within `tol` (the engine then resolves the
/// transverse case), and also when they are concentric (two distinct circles: no
/// touch; one circle: no unique join). The test is the same distance/radius
/// comparison `cad-geometry`'s own circle solve uses to decide whether a second
/// root exists, so the two never disagree about what "tangent" means.
pub(crate) fn tangency_point(
    first: OffsetSegment,
    second: OffsetSegment,
    tol: f64,
) -> Option<Point3> {
    match (first, second) {
        (OffsetSegment::Line { start, end }, OffsetSegment::Arc(arc))
        | (OffsetSegment::Arc(arc), OffsetSegment::Line { start, end }) => {
            // The perpendicular foot from the centre onto the offset line.
            let direction = sub(end, start);
            let len = length(direction);
            if !len.is_finite() || len <= 0.0 {
                return None;
            }
            let unit = scale(direction, 1.0 / len);
            let foot = add(start, scale(unit, dot(sub(arc.center, start), unit)));
            if (distance(foot, arc.center) - arc.radius).abs() <= tol {
                Some(foot)
            } else {
                None
            }
        }
        (OffsetSegment::Arc(first_arc), OffsetSegment::Arc(second_arc)) => {
            let between = sub(second_arc.center, first_arc.center);
            let separation = length(between);
            // Concentric (within the tolerance the engine's own circle solve uses
            // for the same test): either two distinct circles that never touch, or
            // one and the same circle, which has no unique join either.
            if !separation.is_finite() || separation <= tol {
                return None;
            }
            let unit = scale(between, 1.0 / separation);
            if (first_arc.radius + second_arc.radius - separation).abs() <= tol {
                // External tangency: the touch point is on the joining ray.
                return Some(add(first_arc.center, scale(unit, first_arc.radius)));
            }
            if ((first_arc.radius - second_arc.radius).abs() - separation).abs() <= tol {
                // Internal tangency: the touch point is on the ray from the
                // enclosing centre through the enclosed one, or the other way round
                // when the first circle is the smaller.
                let side = if first_arc.radius >= second_arc.radius {
                    1.0
                } else {
                    -1.0
                };
                return Some(add(first_arc.center, scale(unit, side * first_arc.radius)));
            }
            None
        }
        (OffsetSegment::Line { .. }, OffsetSegment::Line { .. }) => None,
    }
}
/// Every intersection of the two offset segments' own (unbounded) carriers.
pub(crate) fn join_candidates(
    first: OffsetSegment,
    second: OffsetSegment,
    normal: Point3,
    tol: f64,
) -> CadResult<Vec<Point3>> {
    let (probe_first, probe_second) = match (first, second) {
        (OffsetSegment::Line { start, end }, OffsetSegment::Arc(arc)) => {
            (line_probe(start, end, arc, tol), circle_probe(arc, normal))
        }
        (OffsetSegment::Arc(arc), OffsetSegment::Line { start, end }) => {
            (circle_probe(arc, normal), line_probe(start, end, arc, tol))
        }
        (OffsetSegment::Arc(first_arc), OffsetSegment::Arc(second_arc)) => (
            circle_probe(first_arc, normal),
            circle_probe(second_arc, normal),
        ),
        (OffsetSegment::Line { .. }, OffsetSegment::Line { .. }) => {
            return Err(CadError::Invariant(
                "OFFSET join: a line/line join is the analytic miter, never an intersection query"
                    .into(),
            ));
        }
    };
    DefaultGeometryEngine
        .intersect_local(&probe_first, &probe_second, &TolerancePolicy::default())
        .map_err(|error| {
            CadError::Unsupported(format!(
                "OFFSET offset.join_failed: the two offset segments could not be intersected \
                 ({error})"
            ))
        })
}
/// A full circle probe: never an `Arc`, which would filter the hits by the
/// source span and hide a miter point outside it.
pub(crate) fn circle_probe(arc: SourceArc, normal: Point3) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center: arc.center,
        normal,
        radius: arc.radius,
    }
}
/// The offset line extended well past both ends, so a corner outside the source
/// segment's own span is still reachable (FILLET's own extension rule).
///
/// Any intersection with the circle satisfies `|p − mid| <= R + |c − mid|`, so a
/// probe of exactly that reach contains every candidate; it is measured from the
/// segment's midpoint so both directions are covered.
pub(crate) fn line_probe(start: Point3, end: Point3, arc: SourceArc, tol: f64) -> SemanticGeometry {
    let direction = sub(end, start);
    let len = length(direction);
    let unit = if len.is_finite() && len > 0.0 {
        scale(direction, 1.0 / len)
    } else {
        // Unreachable for a validated source segment; a zero reach is still a
        // legal (degenerate) probe rather than a panic.
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    };
    let middle = scale(add(start, end), 0.5);
    let reach = arc.radius + distance(middle, arc.center) + tol;
    SemanticGeometry::Line {
        start: sub(middle, scale(unit, reach)),
        end: add(middle, scale(unit, reach)),
    }
}
/// The candidate nearest `vertex`; two equally near candidates are ambiguous.
pub(crate) fn nearest_candidate(
    candidates: Vec<Point3>,
    vertex: Point3,
    tol: f64,
    index: usize,
) -> CadResult<Point3> {
    let mut scored: Vec<(f64, Point3)> = candidates
        .into_iter()
        .filter(|point| is_finite_point(*point))
        .map(|point| (distance(point, vertex), point))
        .collect();
    if scored.is_empty() {
        return Err(CadError::Unsupported(format!(
            "OFFSET offset.join_failed: the two offset segments either side of vertex {index} \
             ({:.6}, {:.6}) do not meet",
            vertex.x, vertex.y
        )));
    }
    scored.sort_by(|left, right| left.0.total_cmp(&right.0));
    if scored.len() > 1 && scored[1].0 - scored[0].0 <= tol {
        return Err(CadError::Unsupported(format!(
            "OFFSET offset.join_failed: the two offset segments either side of vertex {index} \
             ({:.6}, {:.6}) meet at two equally near points ({:.9} and {:.9} away), so there is no \
             join to pick",
            vertex.x, vertex.y, scored[0].0, scored[1].0
        )));
    }
    Ok(scored[0].1)
}
/// Re-derive every arc segment's bulge from its trimmed join points.
///
/// The sweep comes from the **centre angles only** (never from a cross product),
/// measured along the traversal direction, so the sign is preserved by
/// construction; the emitted bulge is then verified through
/// [`cad_geometry::bulge_arc_geometry`]. Straight segments keep their stored bulge
/// byte for byte.
pub(crate) fn rederive_bulges(
    bulges: &[f64],
    offset: &[OffsetSegment],
    out: &[Point3],
    normal: Point3,
    tol: f64,
) -> CadResult<Vec<f64>> {
    let mut out_bulges = bulges.to_vec();
    for (index, segment) in offset.iter().enumerate() {
        let OffsetSegment::Arc(arc) = segment else {
            continue;
        };
        let start = out[index];
        let end = out[(index + 1) % out.len()];
        let bulge = arc_segment_bulge(index, arc, start, end, normal, tol)?;
        if index < out_bulges.len() {
            out_bulges[index] = bulge;
        }
    }
    Ok(out_bulges)
}
/// The bulge of one offset arc segment trimmed from `start` to `end`.
///
/// The sweep comes from the **centre angles only** (never from a cross product),
/// measured along the traversal direction, so the sign is preserved by
/// construction; the emitted bulge is then verified through
/// [`cad_geometry::bulge_arc_geometry`]. Shared by the sharp re-derivation and the
/// gapped assembly, so the two can never disagree about an arc's bulge.
pub(crate) fn arc_segment_bulge(
    index: usize,
    arc: &SourceArc,
    start: Point3,
    end: Point3,
    normal: Point3,
    tol: f64,
) -> CadResult<f64> {
    let (ax, ay, _) = arbitrary_axis(normal);
    let angle_tolerance = (tol / arc.radius).max(1e-12);
    let start_angle = arc.angle_of(start, ax, ay);
    let end_angle = arc.angle_of(end, ax, ay);
    // The forward span in the traversal direction: always the same sign as the
    // source sweep, so a reversal cannot slip through.
    let sweep = if arc.sweep >= 0.0 {
        norm_tau(end_angle - start_angle)
    } else {
        -norm_tau(start_angle - end_angle)
    };
    if !sweep.is_finite() || sweep.abs() <= angle_tolerance {
        return Err(CadError::Unsupported(format!(
            "OFFSET offset.collapsed: offset arc segment {index} collapses to zero sweep \
             between its two joins"
        )));
    }
    if sweep.abs() > arc.sweep.abs() + MAX_SWEEP_GROWTH {
        return Err(CadError::Unsupported(format!(
            "OFFSET offset.arc_mismatch: offset arc segment {index} would need a {:.6} rad \
             sweep where its source has {:.6} rad, which means the join wrapped to the far \
             side of the circle",
            sweep, arc.sweep
        )));
    }
    let bulge = arc_sweep_to_bulge(sweep).ok_or_else(|| {
        CadError::Unsupported(format!(
            "OFFSET offset.arc_mismatch: offset arc segment {index} produced a \
             non-representable sweep {sweep}"
        ))
    })?;
    require_recovered_arc(index, start, end, bulge, arc, sweep, normal)?;
    Ok(bulge)
}
/// Verify an emitted bulge against the single `bulge → arc` authority.
pub(crate) fn require_recovered_arc(
    index: usize,
    start: Point3,
    end: Point3,
    bulge: f64,
    arc: &SourceArc,
    sweep: f64,
    normal: Point3,
) -> CadResult<()> {
    let mismatch = || {
        CadError::Unsupported(format!(
            "OFFSET offset.arc_mismatch: the offset arc of segment {index} does not survive the \
             bulge round-trip (bulge {bulge})"
        ))
    };
    let Some(SemanticGeometry::Arc {
        center,
        radius,
        sweep: recovered_sweep,
        ..
    }) = bulge_arc_geometry(start, end, bulge, normal)
    else {
        return Err(mismatch());
    };
    let tolerance = 1e-9 * (1.0 + arc.radius);
    if distance(center, arc.center) > tolerance
        || (radius - arc.radius).abs() > tolerance
        || (recovered_sweep - sweep).abs() > tolerance
    {
        return Err(mismatch());
    }
    Ok(())
}
/// Refuse an offset **line** segment that folded back or shrank away.
///
/// Arc segments are covered by the sweep checks above; a line must keep its source
/// direction (`dot > 0`) and a real length, exactly like the straight arm.
pub(crate) fn require_no_line_collapse(
    out: &[Point3],
    offset: &[OffsetSegment],
    dirs: &[Point3],
    tol: f64,
) -> CadResult<()> {
    for (index, segment) in offset.iter().enumerate() {
        if matches!(segment, OffsetSegment::Arc(_)) {
            continue;
        }
        let next = (index + 1) % out.len();
        let piece = sub(out[next], out[index]);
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
/// An angle normalised into `[0, TAU)`.
pub(crate) fn norm_tau(angle: f64) -> f64 {
    let mut value = angle % FULL_TURN;
    if value < 0.0 {
        value += FULL_TURN;
    }
    value
}
/// Whether `angle` lies on the (possibly negative-sweep) arc.
///
/// `cad-geometry` keeps its own copy `pub(crate)`; this planner intersects
/// `Circle`s only (never `Arc`s), so it needs the predicate locally.
pub(crate) fn angle_on_arc(angle: f64, start: f64, sweep: f64, angle_tolerance: f64) -> bool {
    if sweep.abs() >= FULL_TURN - 1e-9 {
        return true;
    }
    let normalized_start = norm_tau(start);
    let normalized_angle = norm_tau(angle);
    if sweep >= 0.0 {
        norm_tau(normalized_angle - normalized_start) <= sweep + angle_tolerance
    } else {
        norm_tau(normalized_start - normalized_angle) <= -sweep + angle_tolerance
    }
}
