#![allow(unused_imports, unused_macros)]
use super::*;

/// Below this a polyline bulge is a straight segment (the tessellator's rule,
/// matching `app_drawing::explode`'s `STRAIGHT_BULGE`).
pub(crate) const STRAIGHT_BULGE: f64 = 1e-12;
/// The `sin` of the turn below which two adjacent unit segment directions count
/// as parallel.
///
/// A **direction** predicate, so it is dimensionless (the magnitude of a `cross`
/// of two unit vectors) rather than a world distance; it is derived from the
/// tolerance policy's computation tolerance so the judgement is not a second,
/// hand-picked constant.
pub(crate) fn turn_sine_tolerance() -> f64 {
    TolerancePolicy::default().computation_world.max(1e-12)
}
/// The miter denominator below which the two offset lines are treated as
/// parallel (a doubling-back vertex) and the join is refused as collapsed.
///
/// `1 + m_a·m_b` is `1 + cos(turn)`; it vanishes only as the turn approaches a
/// half turn. A *long* (but finite) miter at a very sharp corner is exact miter
/// geometry and is deliberately not refused.
pub(crate) fn miter_reversal_tolerance() -> f64 {
    TolerancePolicy::default().computation_world.max(1e-12)
}
/// Offset a LWPOLYLINE to the side of `side_point`.
///
/// Returns the new geometry and the offset distance that was applied (the pick's
/// distance to the picked segment), so the command can report the exact value
/// instead of a re-derivation. A polyline with at least one real bulge is handed
/// to the arc arm ([`super::super::offset_polyline_bulge`]); everything here is then the
/// straight-only path and is byte-for-byte what it always was under
/// [`OffsetGapType::Sharp`].
pub(crate) fn offset_polyline(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    side_point: Point3,
    gap: OffsetGapType,
) -> CadResult<(SemanticGeometry, f64)> {
    offset_polyline_with_distance(points, bulges, closed, side_point, None, gap)
}
/// The same arm with an optional fixed distance.
///
/// `distance = Some(d)` implements the `OFFSET` **distance** prompt: the side
/// point only selects the side, every segment still moves by exactly `d`.
/// `None` is the bare-command `Through` behaviour (the pick's distance to the
/// nearest segment is used).
///
/// `gap` is `OFFSETGAPTYPE`: [`OffsetGapType::Sharp`] keeps the analytic miter
/// (byte-identical to the pre-gap-type path), while [`OffsetGapType::Fillet`]
/// and [`OffsetGapType::Chamfer`] fill every real gap between two offset
/// segments at a joint and keep the miter where the offset segments already
/// cross (a trim, not a gap).
pub(crate) fn offset_polyline_with_distance(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    side_point: Point3,
    distance: Option<f64>,
    gap: OffsetGapType,
) -> CadResult<(SemanticGeometry, f64)> {
    let tol = offset_tolerance();
    // An arc segment is the sibling arm's job; a bulge that is not even a finite
    // number is nobody's: name it and write nothing (the caller has not started a
    // transaction yet).
    if bulges
        .iter()
        .any(|bulge| bulge.is_finite() && bulge.abs() > STRAIGHT_BULGE)
    {
        return super::super::offset_polyline_bulge::offset_polyline_with_arcs(
            points, bulges, closed, side_point, distance, gap,
        );
    }
    for (index, bulge) in bulges.iter().enumerate() {
        if !bulge.is_finite() {
            return Err(CadError::Unsupported(format!(
                "OFFSET offset.bulge_segment: LWPOLYLINE segment {index} has a non-finite bulge \
                 ({bulge}), which is not a constructible arc"
            )));
        }
    }
    if points.len() < 2 {
        return Err(CadError::InvalidInput(
            "OFFSET source LWPOLYLINE needs at least two vertices".into(),
        ));
    }
    if !points.iter().all(|p| is_finite_point(*p)) {
        return Err(CadError::InvalidInput(
            "OFFSET source LWPOLYLINE has a non-finite vertex".into(),
        ));
    }

    let dirs = unit_segment_directions(points, closed, tol)?;
    let normal = polyline_normal(points, &dirs, closed, side_point, tol)?;
    let picked = pick_signed_distance(points, &dirs, normal, side_point);
    let signed = match distance {
        Some(requested) => {
            if picked.abs() <= tol {
                return Err(CadError::InvalidInput(
                    "OFFSET side point must not lie on the polyline when a distance is given"
                        .into(),
                ));
            }
            picked.signum() * requested
        }
        None => picked,
    };
    let distance = signed.abs();
    if !distance.is_finite() || distance <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET distance must be positive; pick a point off the polyline".into(),
        ));
    }

    // Every segment moves by the same signed vector magnitude, so all of them
    // stay parallel to their source segment (constant distance, no tapering).
    let offsets: Vec<Point3> = dirs
        .iter()
        .map(|u| scale(cross(normal, *u), signed))
        .collect();

    let count = points.len();
    let segments = dirs.len();
    if gap != OffsetGapType::Sharp {
        return super::super::offset_gap::offset_straight_with_gap(
            points, bulges, closed, gap, &dirs, &offsets, normal, signed, distance, tol,
        );
    }
    let mut out: Vec<Point3> = Vec::with_capacity(count);
    if closed {
        for index in 0..count {
            let previous = (index + segments - 1) % segments;
            out.push(miter_vertex(
                points[index],
                dirs[previous],
                dirs[index],
                normal,
                signed,
            )?);
        }
    } else {
        // The two end vertices are not mitred: one segment each, no invented cap.
        out.push(add(points[0], offsets[0]));
        for index in 1..count - 1 {
            out.push(miter_vertex(
                points[index],
                dirs[index - 1],
                dirs[index],
                normal,
                signed,
            )?);
        }
        out.push(add(points[count - 1], offsets[segments - 1]));
    }
    require_no_vertex_collapse(&out, &dirs, tol)?;
    let geometry = SemanticGeometry::Polyline {
        points: out,
        bulges: bulges.to_vec(),
        closed,
        width: 0.0,
    };
    if closed {
        require_no_closed_self_intersection(&geometry, normal, tol)?;
    }
    Ok((geometry, distance))
}
pub(crate) fn unit_segment_directions(
    points: &[Point3],
    closed: bool,
    tol: f64,
) -> CadResult<Vec<Point3>> {
    let count = points.len();
    let segments = if closed { count } else { count - 1 };
    let mut dirs = Vec::with_capacity(segments);
    for index in 0..segments {
        let vector = sub(points[(index + 1) % count], points[index]);
        let len = length(vector);
        if !len.is_finite() || len <= tol {
            return Err(CadError::InvalidInput(format!(
                "OFFSET source LWPOLYLINE segment {index} is degenerate (zero length)"
            )));
        }
        dirs.push(scale(vector, 1.0 / len));
    }
    Ok(dirs)
}
/// The polyline's plane normal, derived from its own first real corner.
pub(crate) fn polyline_normal(
    points: &[Point3],
    dirs: &[Point3],
    closed: bool,
    side_point: Point3,
    tol: f64,
) -> CadResult<Point3> {
    let segments = dirs.len();
    let pairs = if closed { segments } else { segments - 1 };
    let sine_tol = turn_sine_tolerance();
    let mut normal: Option<Point3> = None;
    for index in 0..pairs {
        let turn = cross(dirs[index], dirs[(index + 1) % segments]);
        if length(turn) > sine_tol {
            normal = Some(normalize(turn));
            break;
        }
    }
    let Some(normal) = normal else {
        if closed {
            return Err(CadError::InvalidInput(
                "OFFSET source LWPOLYLINE is a degenerate closed shape (it has no real corner)"
                    .into(),
            ));
        }
        // A straight polyline: no plane of its own, so the LINE arm's frame is
        // used (the line plus the pick point).
        let toward = sub(side_point, points[0]);
        let reach = length(toward);
        if !reach.is_finite() || reach <= tol {
            return Err(CadError::InvalidInput(
                "OFFSET distance must be positive; pick a point off the polyline".into(),
            ));
        }
        let sine = length(cross(dirs[0], toward)) / reach;
        if !sine.is_finite() || sine <= sine_tol {
            return Err(CadError::InvalidInput(
                "OFFSET distance must be positive; pick a point off the polyline".into(),
            ));
        }
        return Ok(normalize(cross(dirs[0], toward)));
    };
    // The normal came from two of the polyline's own edges, so every vertex must
    // lie in that plane; a skew vertex has no single offset side.
    let base = points[0];
    for (index, point) in points.iter().enumerate() {
        if dot(sub(*point, base), normal).abs() > tol {
            return Err(CadError::Unsupported(format!(
                "OFFSET offset.non_planar: LWPOLYLINE vertex {index} is off the polyline's own \
                 plane; a non-planar polyline has no single offset side"
            )));
        }
    }
    Ok(normal)
}
/// The pick's **signed** in-plane perpendicular distance to the line of the
/// segment nearest the pick.
///
/// The nearest segment is the one with the smallest Euclidean distance to the
/// finite segment; the value returned is the pick's perpendicular distance to
/// that segment's own line (the LINE arm's rule), signed along `cross(n, u)`, so
/// its sign is the side to offset to.
pub(crate) fn pick_signed_distance(
    points: &[Point3],
    dirs: &[Point3],
    normal: Point3,
    side_point: Point3,
) -> f64 {
    let count = points.len();
    let mut best: Option<(f64, f64)> = None;
    for (index, u) in dirs.iter().enumerate() {
        let start = points[index];
        let end = points[(index + 1) % count];
        let (distance, signed) = line_pick(start, end, *u, normal, side_point);
        if best.map(|(current, _)| distance < current).unwrap_or(true) {
            best = Some((distance, signed));
        }
    }
    best.map(|(_, signed)| signed).unwrap_or(0.0)
}
/// The pick's distance to one straight segment and its signed offset value.
///
/// The distance is the Euclidean distance to the **finite** segment (an end point
/// for a pick beyond an end), while the signed value is always the pick's
/// perpendicular displacement along `m = cross(n, u)` — the LINE arm's rule. The
/// arc arm shares this function, so a line pick can never mean two different
/// things in the two arms.
pub(crate) fn line_pick(
    start: Point3,
    end: Point3,
    u: Point3,
    normal: Point3,
    side_point: Point3,
) -> (f64, f64) {
    let toward = sub(side_point, start);
    let along = dot(toward, u);
    let signed = dot(toward, cross(normal, u));
    let reach = length(sub(end, start));
    let distance = if along <= 0.0 {
        length(toward)
    } else if along >= reach {
        length(sub(side_point, end))
    } else {
        signed.abs()
    };
    (distance, signed)
}
/// The analytic miter vertex between two adjacent segments.
///
/// A vanishing denominator is a doubling-back vertex: the two offset lines are
/// parallel, so there is no join, only a spike of unbounded length — refused.
pub(crate) fn miter_vertex(
    vertex: Point3,
    before: Point3,
    after: Point3,
    normal: Point3,
    signed_distance: f64,
) -> CadResult<Point3> {
    let m_before = cross(normal, before);
    let m_after = cross(normal, after);
    let denominator = 1.0 + dot(m_before, m_after);
    if !denominator.is_finite() || denominator <= miter_reversal_tolerance() {
        return Err(CadError::Unsupported(format!(
            "OFFSET offset.collapsed: the polyline doubles back at vertex ({:.6}, {:.6}); \
             the offset has no miter join there",
            vertex.x, vertex.y
        )));
    }
    Ok(add(
        vertex,
        scale(add(m_before, m_after), signed_distance / denominator),
    ))
}
/// Refuse an offset that folded a segment back on itself or shrank it away.
///
/// Every offset segment must keep its source segment's direction (`dot > 0`) and
/// a real length; anything else is a bow-tie the user did not ask for.
pub(crate) fn require_no_vertex_collapse(
    out: &[Point3],
    dirs: &[Point3],
    tol: f64,
) -> CadResult<()> {
    for (index, u) in dirs.iter().enumerate() {
        let next = (index + 1) % out.len();
        let segment = sub(out[next], out[index]);
        let len = length(segment);
        let along = dot(segment, *u);
        if !len.is_finite() || len <= tol || !along.is_finite() || along <= tol {
            return Err(CadError::Unsupported(format!(
                "OFFSET offset.collapsed: offset segment {index} collapses to zero length or \
                 folds back (it would self-intersect at its vertex)"
            )));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Sampled offset arms: ELLIPSE / elliptical arc and SPLINE sources.
//
// A constant-distance offset of an ellipse is **not** an ellipse (the offset
// curve has a different eccentricity), so both arms produce a real B-spline
// through sampled offset points — the "oval-shaped spline" AutoCAD produces —
// and never an `Ellipse`.
//
// ## Sampling tolerance
//
// The samples are chosen so the sampled polyline's chord deviation from the
// true offset is at most `scale · 1e-4` world units (and never below the
// tolerance policy's predicate tolerance), where `scale` is the curve's largest
// radius / control-polygon extent. The step follows the circle sagitta
// `h ≈ sqrt(8 · tol · scale)`; the sample count is clamped to `[16, 2048]`, so
// the tolerance is honoured up to that budget and reported as a documented
// approximation, never as an exact curve.
//
// ## Result kind
//
// The result is a **clamped, approximating** cubic B-spline whose control
// points are the sampled offsets (stored with the `knots: []` clamped-uniform
// shorthand and `weights: []` all-ones shorthand). The curve interpolates its
// first and last sample; interior samples are approximated. A full ellipse
// repeats its first sample at the end, so the result closes visually. The
// sampled result is stored open (`closed: false`): closing it is a property of
// the source ring, not of the sampling, so the flag is not invented here.
// ---------------------------------------------------------------------------
/// The world sampling tolerance shared by both sampled arms.
pub(crate) fn sample_tolerance(scale: f64) -> f64 {
    (scale.abs() * 1e-4).max(offset_tolerance())
}
/// The number of sampling steps for a parameter span and a curve scale.
pub(crate) fn sample_steps(span: f64, scale: f64) -> usize {
    let scale = scale.abs().max(offset_tolerance());
    let step = (8.0 * sample_tolerance(scale) * scale).sqrt();
    // Arc length is at most `span · scale`; `step` is the chord budget.
    let steps = (span.max(0.0) * scale / step.max(1e-12)).ceil();
    if !steps.is_finite() {
        return 2048;
    }
    (steps as usize).clamp(16, 2048)
}
/// Build the clamped cubic (degree 3, degree 1 for a degenerate count) spline
/// through `points`, using the database's shorthand conventions.
pub(crate) fn spline_through_points(points: Vec<Point3>) -> CadResult<SemanticGeometry> {
    if points.len() < 2 || !points.iter().all(|point| is_finite_point(*point)) {
        return Err(CadError::InvalidInput(
            "OFFSET sampled offset needs at least two finite points".into(),
        ));
    }
    let degree = if points.len() >= 4 { 3 } else { 1 };
    Ok(SemanticGeometry::Spline {
        degree,
        // Empty vectors are the database's documented shorthand:
        // clamped-uniform knots and unit weights.
        knots: Vec::new(),
        control_points: points,
        weights: Vec::new(),
        closed: false,
    })
}
