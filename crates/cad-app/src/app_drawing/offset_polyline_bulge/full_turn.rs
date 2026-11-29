#![allow(unused_imports, unused_macros)]
use super::*;

/// One full turn: the sweep a single bulge segment cannot reach.
pub(crate) const FULL_TURN: f64 = std::f64::consts::TAU;
/// The most a trimmed arc may grow, in radians (a half turn).
pub(crate) const MAX_SWEEP_GROWTH: f64 = std::f64::consts::PI;
/// One source arc segment, resolved in the polyline's own plane.
///
/// `start`/`sweep` are the angles of [`cad_geometry::bulge_arc_geometry`]'s frame
/// (`arbitrary_axis(plane_normal)`), i.e. the very angles the tessellator and
/// EXPLODE read the bulge with.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SourceArc {
    pub(super) center: Point3,
    pub(super) radius: f64,
    pub(crate) start: f64,
    pub(crate) sweep: f64,
}
impl SourceArc {
    /// The arc's point at one plane angle.
    pub(crate) fn point_at(&self, angle: f64, ax: Point3, ay: Point3) -> Point3 {
        add(
            self.center,
            scale(
                add(scale(ax, angle.cos()), scale(ay, angle.sin())),
                self.radius,
            ),
        )
    }

    /// The plane angle of `point` about this arc's centre.
    pub(super) fn angle_of(&self, point: Point3, ax: Point3, ay: Point3) -> f64 {
        let offset = sub(point, self.center);
        dot(offset, ay).atan2(dot(offset, ax))
    }
}
/// One offset segment, untrimmed, in the polyline's plane.
#[derive(Debug, Clone, Copy)]
pub(crate) enum OffsetSegment {
    /// Already moved by `s·m`; `start`/`end` are the moved endpoints.
    Line { start: Point3, end: Point3 },
    /// Concentric with its source (radius already offset).
    Arc(SourceArc),
}
/// Offset a bulged LWPOLYLINE exactly to the side of `side_point`.
///
/// Returns the new geometry and the offset distance that was applied, exactly
/// like the straight arm. The plan is pure and all-or-nothing: every refusal
/// happens before the caller starts a transaction.
pub(crate) fn offset_polyline_with_arcs(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    side_point: Point3,
    distance_override: Option<f64>,
    gap: OffsetGapType,
) -> CadResult<(SemanticGeometry, f64)> {
    let tol = offset_tolerance();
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
    // A non-finite bulge is not an arc at all: name the segment, never guess.
    for (index, bulge) in bulges.iter().enumerate() {
        if !bulge.is_finite() {
            return Err(CadError::Unsupported(format!(
                "OFFSET offset.bulge_segment: LWPOLYLINE segment {index} has a non-finite bulge \
                 ({bulge}), which is not a constructible arc"
            )));
        }
    }

    let count = points.len();
    let segments = if closed { count } else { count - 1 };
    let dirs = unit_segment_directions(points, closed, tol)?;
    let normal = arc_plane_normal(points, &dirs, closed, tol)?;
    let arcs = source_arcs(points, bulges, normal, &dirs, tol)?;

    let picked = pick_signed_distance(points, &dirs, &arcs, normal, side_point);
    let signed = match distance_override {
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

    let offset: Vec<OffsetSegment> = (0..segments)
        .map(|index| offset_segment(index, points, &dirs, &arcs, normal, signed, tol))
        .collect::<CadResult<Vec<_>>>()?;

    let (ax, ay, _) = arbitrary_axis(normal);
    if gap != OffsetGapType::Sharp {
        let geometry = super::super::offset_gap::gapped_arc_ring(
            points, bulges, closed, gap, &dirs, &offset, normal, signed, tol, ax, ay,
        )?;
        return Ok((geometry, distance));
    }
    let mut out: Vec<Point3> = Vec::with_capacity(count);
    if closed {
        // One single pass including the wrap corner: a closed ring has a join at
        // every vertex, so the segment count and the vertex count coincide.
        for index in 0..count {
            out.push(join_vertex(
                index, points, &dirs, &offset, normal, signed, tol,
            )?);
        }
    } else {
        // The two ends are not mitred and no cap is invented: they move with
        // their own single segment (for an arc: along its own radius).
        out.push(open_vertex(&offset[0], ax, ay, true));
        for index in 1..count - 1 {
            out.push(join_vertex(
                index, points, &dirs, &offset, normal, signed, tol,
            )?);
        }
        out.push(open_vertex(&offset[segments - 1], ax, ay, false));
    }

    let out_bulges = rederive_bulges(bulges, &offset, &out, normal, tol)?;
    require_no_line_collapse(&out, &offset, &dirs, tol)?;
    let geometry = SemanticGeometry::Polyline {
        points: out,
        bulges: out_bulges,
        closed,
        width: 0.0,
    };
    if closed {
        super::super::offset_polyline::require_no_closed_self_intersection(&geometry, normal, tol)?;
    }
    Ok((geometry, distance))
}
/// The polyline's plane normal, or a named refusal when a bulge has no plane.
///
/// The **chord** pair decides whether the polyline has a plane of its own at all
/// (a bulge cannot invent one: a rotation about its chord leaves every arc of a
/// dumbbell-shaped polyline a valid arc, so `+Z` would be a guess). Once a corner
/// exists, [`cad_geometry::polyline_plane_normal`] supplies the single authoritative
/// normal — including its `+Z` rule for 2D data, which keeps a clockwise ring's
/// bulges in the DXF sign convention.
pub(crate) fn arc_plane_normal(
    points: &[Point3],
    dirs: &[Point3],
    closed: bool,
    tol: f64,
) -> CadResult<Point3> {
    let segments = dirs.len();
    let pairs = if closed { segments } else { segments - 1 };
    let sine_tol = turn_sine_tolerance();
    let mut corner = false;
    for index in 0..pairs {
        if length(cross(dirs[index], dirs[(index + 1) % segments])) > sine_tol {
            corner = true;
            break;
        }
    }
    if !corner {
        return Err(CadError::Unsupported(
            "OFFSET offset.ambiguous_plane: every chord of the LWPOLYLINE is collinear, so an arc \
             segment has no plane of its own; a bulge read in an assumed plane would be a \
             different arc"
                .into(),
        ));
    }
    let normal = polyline_plane_normal(points);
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
/// Resolve every arc segment into the polyline's plane, `None` for a line.
///
/// A bulge that [`cad_geometry::bulge_arc_geometry`] cannot turn into an arc (a
/// full turn or more, a degenerate chord) is a genuinely non-constructible bulge,
/// so it keeps the `offset.bulge_segment` name instead of being straightened.
pub(crate) fn source_arcs(
    points: &[Point3],
    bulges: &[f64],
    normal: Point3,
    dirs: &[Point3],
    tol: f64,
) -> CadResult<Vec<Option<SourceArc>>> {
    let count = points.len();
    let mut arcs = Vec::with_capacity(dirs.len());
    for index in 0..dirs.len() {
        let bulge = bulges.get(index).copied().unwrap_or(0.0);
        if bulge.abs() <= STRAIGHT_BULGE {
            arcs.push(None);
            continue;
        }
        let start = points[index];
        let end = points[(index + 1) % count];
        let Some(SemanticGeometry::Arc {
            center,
            radius,
            start: start_angle,
            sweep,
            ..
        }) = bulge_arc_geometry(start, end, bulge, normal)
        else {
            return Err(CadError::Unsupported(format!(
                "OFFSET offset.bulge_segment: LWPOLYLINE segment {index} has bulge {bulge}, which \
                 is not a constructible arc (a full turn or more, or a degenerate chord)"
            )));
        };
        if !radius.is_finite() || radius <= tol || !sweep.is_finite() || sweep.abs() >= FULL_TURN {
            return Err(CadError::Unsupported(format!(
                "OFFSET offset.bulge_segment: LWPOLYLINE segment {index} has bulge {bulge}, which \
                 does not describe a finite arc of less than one full turn"
            )));
        }
        arcs.push(Some(SourceArc {
            center,
            radius,
            start: start_angle,
            sweep,
        }));
    }
    Ok(arcs)
}
/// The pick's signed offset value, from the nearest segment (the shared rule).
///
/// The nearest segment is the one with the smallest Euclidean distance to the
/// finite segment (for an arc: the radial difference when the pick's angle is on
/// the span, otherwise the nearer end point), and the returned sign is always the
/// **displacement along `m`** at that segment, so one pick yields one side for the
/// whole polyline.
pub(crate) fn pick_signed_distance(
    points: &[Point3],
    dirs: &[Point3],
    arcs: &[Option<SourceArc>],
    normal: Point3,
    side_point: Point3,
) -> f64 {
    let count = points.len();
    let mut best: Option<(f64, f64)> = None;
    for (index, u) in dirs.iter().enumerate() {
        let start = points[index];
        let end = points[(index + 1) % count];
        let (distance, signed) = match arcs.get(index).copied().flatten() {
            None => line_pick(start, end, *u, normal, side_point),
            Some(arc) => arc_pick(arc, normal, side_point),
        };
        if best.map(|(current, _)| distance < current).unwrap_or(true) {
            best = Some((distance, signed));
        }
    }
    best.map(|(_, signed)| signed).unwrap_or(0.0)
}
/// The pick's distance to one arc and its signed offset value (see the module
/// docs for the `−sign(σ)` derivation).
pub(crate) fn arc_pick(arc: SourceArc, normal: Point3, side_point: Point3) -> (f64, f64) {
    let (ax, ay, _) = arbitrary_axis(normal);
    let offset = sub(side_point, arc.center);
    let (radial_x, radial_y) = (dot(offset, ax), dot(offset, ay));
    let reach = radial_x.hypot(radial_y);
    // The pick's distance to the arc's own circle, signed along `m` at that point.
    let signed = -(reach - arc.radius) * arc.sweep.signum();
    // The tolerance is one world tolerance expressed as an angle on this arc; the
    // axis case (no radial direction at all) is the same predicate at its limit.
    let angle_tolerance = (offset_tolerance() / arc.radius).max(1e-12);
    if !reach.is_finite() || reach <= offset_tolerance() {
        // On the axis there is no radial direction: every point of the arc is the
        // same distance away, so the arc's radius is its distance.
        return (arc.radius, signed);
    }
    if angle_on_arc(
        radial_y.atan2(radial_x),
        arc.start,
        arc.sweep,
        angle_tolerance,
    ) {
        (signed.abs(), signed)
    } else {
        // Off the span: the nearer end point is the nearest arc point (the same
        // rule the LINE arm applies to a pick beyond a segment end).
        let first = arc.point_at(arc.start, ax, ay);
        let last = arc.point_at(arc.start + arc.sweep, ax, ay);
        (
            distance(side_point, first).min(distance(side_point, last)),
            signed,
        )
    }
}
/// One offset segment: a shifted line or a concentric arc.
pub(crate) fn offset_segment(
    index: usize,
    points: &[Point3],
    dirs: &[Point3],
    arcs: &[Option<SourceArc>],
    normal: Point3,
    signed: f64,
    tol: f64,
) -> CadResult<OffsetSegment> {
    match arcs.get(index).copied().flatten() {
        None => {
            // A line moves by the constant signed vector `s·m`: still parallel,
            // still the same distance away.
            let shift = scale(cross(normal, dirs[index]), signed);
            Ok(OffsetSegment::Line {
                start: add(points[index], shift),
                end: add(points[(index + 1) % points.len()], shift),
            })
        }
        Some(arc) => {
            // `R' = R − s·sign(σ)`: the derivation is in the module docs. The
            // centre does not move and the angles are re-derived after the trim.
            let radius = arc.radius - signed * arc.sweep.signum();
            if !radius.is_finite() || radius <= tol {
                return Err(CadError::Unsupported(format!(
                    "OFFSET offset.arc_collapsed: LWPOLYLINE segment {index} (arc radius {}) \
                     would be offset to radius {radius}; the segment is neither deleted nor \
                     blended into its neighbours",
                    arc.radius
                )));
            }
            Ok(OffsetSegment::Arc(SourceArc { radius, ..arc }))
        }
    }
}
/// The open end of one offset segment (no cap, no mitre).
pub(crate) fn open_vertex(
    segment: &OffsetSegment,
    ax: Point3,
    ay: Point3,
    at_start: bool,
) -> Point3 {
    match segment {
        OffsetSegment::Line { start, end } => {
            if at_start {
                *start
            } else {
                *end
            }
        }
        OffsetSegment::Arc(arc) => {
            let angle = if at_start {
                arc.start
            } else {
                arc.start + arc.sweep
            };
            arc.point_at(angle, ax, ay)
        }
    }
}
/// The join at source vertex `index` between the two segments either side of it.
pub(crate) fn join_vertex(
    index: usize,
    points: &[Point3],
    dirs: &[Point3],
    offset: &[OffsetSegment],
    normal: Point3,
    signed: f64,
    tol: f64,
) -> CadResult<Point3> {
    let segments = offset.len();
    let previous = (index + segments - 1) % segments;
    let vertex = points[index];
    match (&offset[previous], &offset[index]) {
        // Two offset lines: the analytic miter (exactly the straight arm's point).
        (OffsetSegment::Line { .. }, OffsetSegment::Line { .. }) => {
            miter_vertex(vertex, dirs[previous], dirs[index], normal, signed)
        }
        _ => {
            // A tangency is resolved in closed form, not by the engine: the
            // engine's analytic solve returns the double root of a quadratic whose
            // discriminant is ~0 at a tangency, where a relative error of `eps`
            // becomes `sqrt(eps)` — so the root drifts (measured ~3e-10) and a
            // slightly negative discriminant collapses to "no intersection", i.e. a
            // spurious `join_failed`. A tangent join is the single most common
            // bulged-polyline join there is (every join of a FILLET-rounded outline
            // is tangent), and the touching point itself is exact.
            let candidates = match tangency_point(offset[previous], offset[index], tol) {
                Some(point) => vec![point],
                None => join_candidates(offset[previous], offset[index], normal, tol)?,
            };
            nearest_candidate(candidates, vertex, tol, index)
        }
    }
}
