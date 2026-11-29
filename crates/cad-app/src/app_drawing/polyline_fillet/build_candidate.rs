#![allow(unused_imports, unused_macros)]
use super::*;

/// Resolve one junction into its tangent points and joining geometry.
pub(crate) fn build_candidate(
    segs: &[Seg],
    left: usize,
    right: usize,
    inter: Option<usize>,
    closing: bool,
    spec: PolylineCornerSpec,
    tol: f64,
) -> Result<Option<Candidate>, String> {
    let stem = spec.stem();
    let left_seg = segs[left];
    let right_seg = segs[right];
    let corner = match cad_geometry::infinite_line_intersection(
        left_seg.start,
        left_seg.end,
        right_seg.start,
        right_seg.end,
        tol,
    ) {
        cad_geometry::LineIntersection::Point(corner) => corner,
        // Parallel/collinear segments have no corner: nothing to modify.
        cad_geometry::LineIntersection::Parallel | cad_geometry::LineIntersection::Collinear => {
            return Ok(None);
        }
    };
    let unit = |from: Point3, to: Point3| -> Option<(f64, f64)> {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let length = dx.hypot(dy);
        if !length.is_finite() || length <= tol {
            None
        } else {
            Some((dx / length, dy / length))
        }
    };
    let dir_left = unit(corner, left_seg.start);
    let dir_right = unit(corner, right_seg.end);
    let (Some(dir_left), Some(dir_right)) = (dir_left, dir_right) else {
        return Ok(None);
    };
    let dot = (dir_left.0 * dir_right.0 + dir_left.1 * dir_right.1).clamp(-1.0, 1.0);
    let phi = dot.acos();
    let (t_left, t_right, bulge, join) = match spec {
        PolylineCornerSpec::Fillet { radius, .. } => {
            if radius == 0.0 {
                (corner, corner, 0.0, None)
            } else {
                let half = phi * 0.5;
                let (sin_half, cos_half) = half.sin_cos();
                if !sin_half.is_finite() || sin_half <= tol || (std::f64::consts::PI - phi) <= tol {
                    // Collinear arms (a straight-through vertex or a spike) have
                    // no corner: leave the vertex unmodified.
                    return Ok(None);
                }
                let tangent = radius * cos_half / sin_half;
                if !tangent.is_finite() || tangent <= tol {
                    return Ok(None);
                }
                let t1 = Point3 {
                    x: corner.x + dir_left.0 * tangent,
                    y: corner.y + dir_left.1 * tangent,
                    z: corner.z,
                };
                let t2 = Point3 {
                    x: corner.x + dir_right.0 * tangent,
                    y: corner.y + dir_right.1 * tangent,
                    z: corner.z,
                };
                let bisector = (dir_left.0 + dir_right.0, dir_left.1 + dir_right.1);
                let length = bisector.0.hypot(bisector.1);
                if !length.is_finite() || length <= tol {
                    return Ok(None);
                }
                let centre_distance = radius / sin_half;
                let centre = Point3 {
                    x: corner.x + bisector.0 / length * centre_distance,
                    y: corner.y + bisector.1 / length * centre_distance,
                    z: corner.z,
                };
                let start = (t1.y - centre.y).atan2(t1.x - centre.x);
                let end = (t2.y - centre.y).atan2(t2.x - centre.x);
                let sweep = normalize_signed(end - start);
                let Some(bulge) = arc_sweep_to_bulge(sweep) else {
                    return Err(refusal(
                        stem,
                        "arc_sweep",
                        format!("a corner produced the non-representable sweep {sweep}"),
                    ));
                };
                let join = SemanticGeometry::Arc {
                    center: centre,
                    normal: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    radius,
                    start,
                    sweep,
                };
                (t1, t2, bulge, Some(join))
            }
        }
        PolylineCornerSpec::Chamfer { a, b, angle, .. } => {
            let b = match angle {
                Some(alpha) if alpha > 0.0 => {
                    let denominator = (phi + alpha).sin();
                    if !denominator.is_finite() || denominator <= tol {
                        return Ok(None);
                    }
                    a * alpha.sin() / denominator
                }
                _ => b,
            };
            if a <= tol && b <= tol {
                (corner, corner, 0.0, None)
            } else {
                let t1 = Point3 {
                    x: corner.x + dir_left.0 * a,
                    y: corner.y + dir_left.1 * a,
                    z: corner.z,
                };
                let t2 = Point3 {
                    x: corner.x + dir_right.0 * b,
                    y: corner.y + dir_right.1 * b,
                    z: corner.z,
                };
                if distance(t1, t2) <= tol {
                    return Ok(None);
                }
                (
                    t1,
                    t2,
                    0.0,
                    Some(SemanticGeometry::Line { start: t1, end: t2 }),
                )
            }
        }
    };
    // How far the tangent points sit inside the two segments, measured from the
    // junction endpoints. The left segment joins at its `end`, the right at its
    // `start`; a negative inset is an extension (allowed only for intersect-only).
    let offset = |anchor: Point3, point: Point3, segment: Seg| {
        let (dx, dy) = (
            segment.end.x - segment.start.x,
            segment.end.y - segment.start.y,
        );
        let length = dx.hypot(dy);
        if !length.is_finite() || length <= 0.0 {
            return f64::NAN;
        }
        ((point.x - anchor.x) * dx + (point.y - anchor.y) * dy) / length
    };
    let left_position = offset(left_seg.start, t_left, left_seg);
    let right_position = offset(right_seg.start, t_right, right_seg);
    let consume_left = left_seg.length - left_position;
    let consume_right = right_position;
    let intersect_only = matches!(spec, PolylineCornerSpec::Fillet { radius, .. } if radius == 0.0)
        || matches!(spec, PolylineCornerSpec::Chamfer { a, b, angle, .. }
            if a == 0.0 && (angle.is_none() || angle == Some(0.0)) && b == 0.0);
    let fits_left =
        left_position <= left_seg.length + tol && (intersect_only || left_position >= -tol);
    let fits_right =
        right_position <= right_seg.length + tol && (intersect_only || right_position >= -tol);
    if !fits_left || !fits_right {
        // A t point off the finite segment: leave this junction unmodified.
        return Ok(None);
    }
    Ok(Some(Candidate {
        left,
        right,
        inter,
        t_left,
        t_right,
        bulge,
        join,
        consume_left: consume_left.max(0.0),
        consume_right: consume_right.max(0.0),
        closing,
    }))
}
/// The spec's own number validation (the meaning is per command).
pub(crate) fn validate_spec(spec: PolylineCornerSpec, stem: &str) -> Result<(), String> {
    match spec {
        PolylineCornerSpec::Fillet { radius, .. } => {
            if !radius.is_finite() || radius < 0.0 {
                return Err(refusal(
                    stem,
                    "radius_negative",
                    format!("the FILLET radius must be finite and non-negative, got {radius}"),
                ));
            }
        }
        PolylineCornerSpec::Chamfer { a, b, angle, .. } => {
            if !a.is_finite() || !b.is_finite() || a < 0.0 || b < 0.0 {
                return Err(refusal(
                    stem,
                    "distance_negative",
                    format!(
                        "the CHAMFER distances must be finite and non-negative, got A={a}, B={b}"
                    ),
                ));
            }
            if let Some(angle) = angle {
                if !angle.is_finite() || angle < 0.0 || angle >= std::f64::consts::PI {
                    return Err(refusal(
                        stem,
                        "angle_out_of_range",
                        format!("the CHAMFER angle must be in 0..180 degrees, got {angle} rad"),
                    ));
                }
            }
        }
    }
    Ok(())
}
/// Test-only parity reference: the plan the **two-line** `plan_fillet` builds for
/// the same two arms (the polyline corner is the same geometry).
#[cfg(test)]
pub(crate) type TwoLineFilletPlan = ((Point3, Point3), (Point3, Point3), Option<SemanticGeometry>);
#[cfg(test)]
pub(crate) fn two_line_fillet_plan(
    first: (Point3, Point3),
    pick_first: Point3,
    second: (Point3, Point3),
    pick_second: Point3,
    radius: f64,
    tol: f64,
) -> Option<TwoLineFilletPlan> {
    let input = super::super::helpers::TwoLineInput {
        first,
        pick_first,
        second,
        pick_second,
    };
    super::super::helpers::plan_fillet(&input, radius, tol)
        .ok()
        .map(|edit| (edit.first, edit.second, edit.inserted))
}
/// Test-only: the runtime corner tolerance the command hands the planner.
#[cfg(test)]
pub(crate) fn polyline_corner_tolerance() -> f64 {
    corner_tolerance()
}
