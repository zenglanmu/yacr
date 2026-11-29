#![allow(unused_imports, unused_macros)]
use super::*;

/// Plan a LINE merge: collinear, **gaps allowed**, union of the spans.
pub(crate) fn plan_lines(lines: &[(Point3, Point3)]) -> CadResult<Joined> {
    let tol = join_tolerance();
    let reference = longest_line(lines)?;
    let direction = sub(reference.1, reference.0);
    let reference_length = length(direction);
    if !reference_length.is_finite() || reference_length <= tol {
        return Err(invalid(
            "join.degenerate",
            "the longest selected LINE has no length to merge along",
        ));
    }
    let unit = scale(direction, 1.0 / reference_length);
    let base = reference.0;

    let mut spans: Vec<Span> = Vec::with_capacity(lines.len());
    for (index, (start, end)) in lines.iter().enumerate() {
        for point in [start, end] {
            if !is_finite_point(*point) {
                return Err(invalid(
                    "join.degenerate",
                    format!("LINE {index} has a non-finite endpoint"),
                ));
            }
        }
        let chord = sub(*end, *start);
        let chord_length = length(chord);
        if !chord_length.is_finite() || chord_length <= tol {
            return Err(invalid(
                "join.degenerate",
                format!("LINE {index} has no length"),
            ));
        }
        let along = scale(chord, 1.0 / chord_length);
        let across = sub(along, scale(unit, dot(along, unit)));
        if length(across) > (tol / chord_length).max(1e-12) {
            return Err(invalid(
                "join.not_collinear",
                format!("LINE {index} is not parallel to the merge direction"),
            ));
        }
        let mut projected = [0.0_f64; 2];
        for (slot, point) in [start, end].iter().enumerate() {
            let offset = sub(**point, base);
            let along = dot(offset, unit);
            if length(sub(offset, scale(unit, along))) > tol {
                return Err(invalid(
                    "join.not_collinear",
                    format!("LINE {index} does not lie on the first pick's line"),
                ));
            }
            projected[slot] = along;
        }
        spans.push(Span {
            start: projected[0].min(projected[1]),
            end: projected[0].max(projected[1]),
        });
    }

    let union_start = spans
        .iter()
        .map(|span| span.start)
        .fold(f64::INFINITY, f64::min);
    let union_end = spans
        .iter()
        .map(|span| span.end)
        .fold(f64::NEG_INFINITY, f64::max);
    if union_end - union_start <= tol {
        return Err(invalid(
            "join.degenerate",
            "the selected LINEs have no extent to merge",
        ));
    }
    let start = add(base, scale(unit, union_start));
    let end = add(base, scale(unit, union_end));
    // A LINE is an unordered segment: order the pair ascending so the same picks
    // always produce byte-identical geometry (a declared choice).
    let (start, end) = if (start.x, start.y, start.z) <= (end.x, end.y, end.z) {
        (start, end)
    } else {
        (end, start)
    };
    Ok(Joined::Line { start, end })
}
/// The smallest covering span of `[0, 2π)` intervals, or a full turn.
///
/// `spans` are `(start, length)` with `start ∈ [0, 2π)` and `length ∈ (0, 2π)`.
pub(crate) fn covering_span(spans: &[(f64, f64)]) -> (f64, f64) {
    let tol = 1e-12_f64;
    let mut intervals: Vec<(f64, f64)> = Vec::new();
    for (start, length) in spans {
        let start = normalize_positive(*start);
        let length = length.abs();
        let end = start + length;
        if end <= TAU + tol {
            intervals.push((start, end.min(TAU)));
        } else {
            intervals.push((start, TAU));
            intervals.push((0.0, end - TAU));
        }
    }
    intervals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (start, end) in intervals {
        match merged.last_mut() {
            Some(last) if start <= last.1 + tol => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    if merged.len() == 1 && merged[0].0 <= tol && merged[0].1 >= TAU - tol {
        return (0.0, TAU);
    }
    let mut best_gap = -1.0_f64;
    let mut cover_start = 0.0;
    for index in 0..merged.len() {
        let gap_start = merged[index].1;
        let gap_end = if index + 1 < merged.len() {
            merged[index + 1].0
        } else {
            merged[0].0 + TAU
        };
        let gap = gap_end - gap_start;
        if gap > best_gap {
            best_gap = gap;
            cover_start = gap_end % TAU;
        }
    }
    (cover_start, TAU - best_gap.max(0.0))
}
/// Plan an ARC merge: same centre/normal/radius and direction, **gaps allowed**;
/// `close` turns a full turn into a CIRCLE.
pub(crate) fn plan_arcs(arcs: &[ArcEntry], close: bool) -> CadResult<Joined> {
    let tol = join_tolerance();
    let (center, normal, radius, _start, sweep) = arcs[0];
    if !is_finite_point(center) || !is_finite_point(normal) {
        return Err(invalid("join.degenerate", "the first ARC is not finite"));
    }
    let radius = radius.abs();
    if !radius.is_finite() || radius <= tol {
        return Err(invalid("join.degenerate", "the first ARC has no radius"));
    }
    let angle_tol = angle_tolerance(radius);
    if !sweep.is_finite() || sweep.abs() <= angle_tol {
        return Err(invalid("join.degenerate", "the first ARC has no sweep"));
    }
    let sign = if sweep > 0.0 { 1.0 } else { -1.0 };

    let mut spans: Vec<(f64, f64)> = Vec::with_capacity(arcs.len());
    let mut total_sweep = 0.0_f64;
    for (index, (other_center, other_normal, other_radius, other_start, other_sweep)) in
        arcs.iter().enumerate()
    {
        if !is_finite_point(*other_center) || !is_finite_point(*other_normal) {
            return Err(invalid(
                "join.degenerate",
                format!("ARC {index} is not finite"),
            ));
        }
        if distance(center, *other_center) > tol {
            return Err(invalid(
                "join.not_contiguous",
                format!("ARC {index} has a different centre; only concentric ARCs merge"),
            ));
        }
        let normal_dot = dot(normal, *other_normal);
        let cross = Point3 {
            x: normal.y * other_normal.z - normal.z * other_normal.y,
            y: normal.z * other_normal.x - normal.x * other_normal.z,
            z: normal.x * other_normal.y - normal.y * other_normal.x,
        };
        if normal_dot <= 0.0 || length(cross) > (tol / radius).max(1e-12) {
            return Err(invalid(
                "join.not_contiguous",
                format!("ARC {index} has a different normal; only co-planar ARCs merge"),
            ));
        }
        let other_radius = other_radius.abs();
        if !other_radius.is_finite() || (other_radius - radius).abs() > tol {
            return Err(invalid(
                "join.not_contiguous",
                format!("ARC {index} has a different radius; only equal radii merge"),
            ));
        }
        if !other_sweep.is_finite() || other_sweep.abs() <= angle_tol {
            return Err(invalid(
                "join.degenerate",
                format!("ARC {index} has no sweep"),
            ));
        }
        if other_sweep * sign <= 0.0 {
            return Err(invalid(
                "join.not_contiguous",
                format!("ARC {index} runs the other way; JOIN needs one direction"),
            ));
        }
        total_sweep += other_sweep.abs();
        spans.push((normalize_positive(other_start * sign), other_sweep.abs()));
    }
    if total_sweep > TAU + angle_tol {
        return Err(invalid(
            "join.sweep_overflow",
            format!(
                "the summed sweep {total_sweep} exceeds one full turn; JOIN never wraps an ARC"
            ),
        ));
    }
    let (cover_start, total) = covering_span(&spans);
    if close {
        if total >= TAU - angle_tol {
            return Ok(Joined::Circle {
                center,
                normal,
                radius,
            });
        }
        return Err(invalid(
            "join.not_closed",
            "JOIN CLOSE needs the ARCs to cover a full turn; they leave a gap",
        ));
    }
    Ok(Joined::Arc {
        center,
        normal,
        radius,
        start: normalize_signed(sign * cover_start),
        sweep: sign * total.min(TAU),
    })
}
/// Plan an ELLIPSE merge: same frame axes, **gaps allowed**; `close` requires a
/// full turn (the result stays an ELLIPSE, full sweep).
pub(crate) fn plan_ellipses(ellipses: &[EllipseEntry], close: bool) -> CadResult<Joined> {
    let tol = join_tolerance();
    let (center, normal, major_axis, ratio, _start, sweep) = ellipses[0];
    if !is_finite_point(center) || !is_finite_point(normal) || !is_finite_point(major_axis) {
        return Err(invalid(
            "join.degenerate",
            "the first ELLIPSE is not finite",
        ));
    }
    if !ratio.is_finite() || ratio <= 0.0 {
        return Err(invalid(
            "join.degenerate",
            "the first ELLIPSE has no valid ratio",
        ));
    }
    let major_length = length(major_axis);
    if major_length <= tol {
        return Err(invalid(
            "join.degenerate",
            "the first ELLIPSE has no major axis",
        ));
    }
    let sign = if sweep >= 0.0 { 1.0 } else { -1.0 };
    let mut spans: Vec<(f64, f64)> = Vec::with_capacity(ellipses.len());
    let mut total_sweep = 0.0_f64;
    for (index, (other_center, other_normal, other_major, other_ratio, other_start, other_sweep)) in
        ellipses.iter().enumerate()
    {
        if !is_finite_point(*other_center)
            || !is_finite_point(*other_normal)
            || !is_finite_point(*other_major)
        {
            return Err(invalid(
                "join.degenerate",
                format!("ELLIPSE {index} is not finite"),
            ));
        }
        if distance(center, *other_center) > tol {
            return Err(invalid(
                "join.not_contiguous",
                format!("ELLIPSE {index} has a different centre"),
            ));
        }
        if distance(normal, *other_normal) > tol {
            return Err(invalid(
                "join.not_contiguous",
                format!("ELLIPSE {index} has a different plane normal"),
            ));
        }
        if distance(major_axis, *other_major) > tol {
            return Err(invalid(
                "join.not_contiguous",
                format!("ELLIPSE {index} has a different major axis"),
            ));
        }
        if (ratio - other_ratio).abs() > tol {
            return Err(invalid(
                "join.not_contiguous",
                format!("ELLIPSE {index} has a different minor/major ratio"),
            ));
        }
        if !other_sweep.is_finite() || other_sweep.abs() <= 1e-12 {
            return Err(invalid(
                "join.degenerate",
                format!("ELLIPSE {index} has no sweep"),
            ));
        }
        if other_sweep * sign < 0.0 {
            return Err(invalid(
                "join.not_contiguous",
                format!("ELLIPSE {index} runs the other way; JOIN needs one direction"),
            ));
        }
        total_sweep += other_sweep.abs();
        spans.push((normalize_positive(other_start * sign), other_sweep.abs()));
    }
    if total_sweep > TAU + 1e-9 {
        return Err(invalid(
            "join.sweep_overflow",
            format!(
                "the summed sweep {total_sweep} exceeds one full turn; JOIN never wraps an ELLIPSE"
            ),
        ));
    }
    let (cover_start, total) = covering_span(&spans);
    if close && total < TAU - 1e-9 {
        return Err(invalid(
            "join.not_closed",
            "JOIN CLOSE needs the ELLIPSE arcs to cover a full turn; they leave a gap",
        ));
    }
    Ok(Joined::Ellipse {
        center,
        normal,
        major_axis,
        ratio,
        start: normalize_signed(sign * cover_start),
        sweep: sign * total.min(TAU),
    })
}
/// Plan a POLYLINE source merge: LINEs, ARCs and open POLYLINEs chained
/// end-to-end on one +Z plane.
pub(crate) fn plan_polyline_sources(sources: &[DbEntity], close: bool) -> CadResult<Joined> {
    let mut pieces = Vec::with_capacity(sources.len());
    for source in sources {
        pieces.push(piece_from_geometry(&source.geometry, "join")?);
    }
    let chain = chain_pieces(pieces, "join")?;
    let tol = join_tolerance();
    let z_min = chain
        .points
        .iter()
        .map(|point| point.z)
        .fold(f64::INFINITY, f64::min);
    let z_max = chain
        .points
        .iter()
        .map(|point| point.z)
        .fold(f64::NEG_INFINITY, f64::max);
    if z_max - z_min > tol {
        return Err(unsupported(
            "join.noncoplanar",
            "the selected curves do not lie on one plane; a 3D POLYLINE result is outside \
             this build's scope",
        ));
    }
    let mut points = chain.points;
    let mut bulges = chain.bulges;
    let mut closed = false;
    if close {
        let first = points[0];
        let last = *points.last().expect("a chain has points");
        if distance(first, last) > tol {
            return Err(invalid(
                "join.not_closed",
                "JOIN CLOSE needs the polyline ends to meet; they leave a gap",
            ));
        }
        points.pop();
        if !bulges.is_empty() {
            bulges.pop();
        }
        closed = true;
    }
    Ok(Joined::Polyline {
        points,
        bulges,
        closed,
    })
}
/// Normalise an angle into `[0, 2π)`.
pub(crate) fn normalize_positive(angle: f64) -> f64 {
    let value = angle % TAU;
    if value < 0.0 {
        value + TAU
    } else {
        value
    }
}
