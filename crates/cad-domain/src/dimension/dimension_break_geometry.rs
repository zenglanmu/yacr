//! The pure `DIMBREAK` gap geometry: where a crossing entity meets the drawn
//! dimension line / extension lines, and how the stored gaps are re-derived
//! when a recorded crossing source changes (R62).
//!
//! Both the `DIMBREAK` command (`cad-app`) and the shared drawing write path
//! (`cad-db`'s `drawing::dimension_rebind`) call these helpers, so the manual
//! command and the automatic rebuild can never disagree about the crossing
//! rule: XY projection of the dimension plane, a fixed gap width
//! (`DIMBREAK_GAP_WIDTH`) centred on each crossing, overlapping gaps on one
//! target line merged, and a source crossing several targets producing one gap
//! per target.
//!
//! A gap records the crossing entities it came from (`DimensionBreakSource`).
//! The manual command tags the selected crossing objects; the rebuild reads the
//! sources of the stored gaps, recomputes the gaps of every source that is
//! still a supported crossing geometry, and keeps static gaps (no sources
//! recorded) verbatim. A source that is missing, no longer a supported
//! geometry, or no longer crosses the drawn lines simply contributes no gap.

use std::collections::BTreeMap;

use super::*;
use crate::dimension_synthesis::{add, dot, length, scale, sub};
use crate::EntityId;

/// Tolerance for the collinearity / point-on-line checks.
const BREAK_GEOMETRY_EPS: f64 = 1e-7;
/// The degenerate-length guard for a drawn target line (the same epsilon the
/// dimension-edit commands use).
const MIN_TARGET_LENGTH: f64 = 1e-9;

fn invalid(message: impl Into<String>) -> CadError {
    CadError::InvalidInput(message.into())
}

/// One drawn target line of a linear/aligned dimension.
struct TargetLine {
    target: DimensionBreakTarget,
    start: Point3,
    end: Point3,
    direction: Point3,
    length: f64,
}

/// The linear dimension frame: `(direction, first, second, dimension_line)`.
fn linear_frame(dimension: &DimensionGeometry) -> CadResult<(Point3, Point3, Point3, Point3)> {
    match (dimension.kind(), &dimension.definition().points) {
        (
            DimensionKind::Linear { rotation },
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => Ok((
            Point3 {
                x: rotation.cos(),
                y: rotation.sin(),
                z: 0.0,
            },
            *first,
            *second,
            *dimension_line,
        )),
        (
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => {
            let raw = sub(*second, *first);
            let len = length(raw);
            if !len.is_finite() || len <= MIN_TARGET_LENGTH {
                return Err(invalid(
                    "dimension break: the aligned dimension has no measurable direction",
                ));
            }
            Ok((scale(raw, 1.0 / len), *first, *second, *dimension_line))
        }
        _ => Err(invalid(
            "dimension break: only a linear or aligned dimension has a dimension line",
        )),
    }
}

/// The drawn dimension line and extension lines of a dimension, matching the
/// shared synthesis' suppression/offset rules.
fn target_lines(dimension: &DimensionGeometry) -> CadResult<Vec<TargetLine>> {
    let (direction, first, second, dimension_line) = linear_frame(dimension)?;
    let style = dimension.style();
    let project = |point: Point3| {
        let t = dot(sub(point, dimension_line), direction);
        add(dimension_line, scale(direction, t))
    };
    let q1 = project(first);
    let q2 = project(second);
    let mut segments: Vec<(DimensionBreakTarget, Point3, Point3)> = Vec::new();
    for (index, (point, foot)) in [(first, q1), (second, q2)].into_iter().enumerate() {
        let suppressed = if index == 0 {
            style.suppress_ext1
        } else {
            style.suppress_ext2
        };
        if suppressed {
            continue;
        }
        let v = sub(foot, point);
        let len = length(v);
        if len <= MIN_TARGET_LENGTH {
            continue;
        }
        let u = scale(v, 1.0 / len);
        let start = add(point, scale(u, style.ext_offset));
        let end = add(foot, scale(u, style.ext_beyond));
        segments.push((
            if index == 0 {
                DimensionBreakTarget::ExtensionLine1
            } else {
                DimensionBreakTarget::ExtensionLine2
            },
            start,
            end,
        ));
    }
    let mid = scale(add(q1, q2), 0.5);
    match (style.suppress_dim1, style.suppress_dim2) {
        (false, false) => segments.push((DimensionBreakTarget::DimensionLine, q1, q2)),
        (true, false) => segments.push((DimensionBreakTarget::DimensionLine, mid, q2)),
        (false, true) => segments.push((DimensionBreakTarget::DimensionLine, q1, mid)),
        (true, true) => {}
    }
    let mut lines = Vec::new();
    for (target, start, end) in segments {
        let raw = sub(end, start);
        let length = length(raw);
        if !length.is_finite() || length <= MIN_TARGET_LENGTH {
            continue;
        }
        lines.push(TargetLine {
            target,
            start,
            end,
            direction: scale(raw, 1.0 / length),
            length,
        });
    }
    Ok(lines)
}

/// Deterministic order: target line, then start/end coordinates.
pub fn compare_breaks(a: &DimensionBreak, b: &DimensionBreak) -> std::cmp::Ordering {
    let a_start = a.start();
    let b_start = b.start();
    let a_end = a.end();
    let b_end = b.end();
    a.target()
        .cmp(&b.target())
        .then(a_start.x.total_cmp(&b_start.x))
        .then(a_start.y.total_cmp(&b_start.y))
        .then(a_start.z.total_cmp(&b_start.z))
        .then(a_end.x.total_cmp(&b_end.x))
        .then(a_end.y.total_cmp(&b_end.y))
        .then(a_end.z.total_cmp(&b_end.z))
}

/// Whether two gaps on the same target overlap along that target line.
pub fn breaks_overlap(a: &DimensionBreak, b: &DimensionBreak) -> bool {
    if a.target() != b.target() {
        return false;
    }
    let a_start = a.start();
    let a_end = a.end();
    let dx = a_end.x - a_start.x;
    let dy = a_end.y - a_start.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= 1e-12 {
        return false;
    }
    let ux = dx / len;
    let uy = dy / len;
    let project = |p: Point3| (p.x - a_start.x) * ux + (p.y - a_start.y) * uy;
    let b_start = b.start();
    let b_end = b.end();
    let b0 = project(b_start);
    let b1 = project(b_end);
    let (lo, hi) = if b0 <= b1 { (b0, b1) } else { (b1, b0) };
    hi.min(len) - lo.max(0.0) > 1e-9
}

/// Whether `gap` lies entirely inside the interval of `old` (same target) and
/// every source of `gap` is already recorded on `old`.
fn gap_is_covered_by(old: &DimensionBreak, gap: &DimensionBreak) -> bool {
    if old.target() != gap.target() {
        return false;
    }
    let old_start = old.start();
    let old_end = old.end();
    let dx = old_end.x - old_start.x;
    let dy = old_end.y - old_start.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= 1e-12 {
        return false;
    }
    let ux = dx / len;
    let uy = dy / len;
    let project = |p: Point3| (p.x - old_start.x) * ux + (p.y - old_start.y) * uy;
    let g0 = project(gap.start());
    let g1 = project(gap.end());
    let (lo, hi) = if g0 <= g1 { (g0, g1) } else { (g1, g0) };
    if lo < -1e-9 || hi > len + 1e-9 {
        return false;
    }
    if gap.sources().is_empty() {
        return false;
    }
    gap.sources().iter().all(|source| {
        old.sources()
            .iter()
            .any(|old_source| old_source.entity() == source.entity())
    })
}

/// Merge the new breaks into the stored list: a new gap replaces every existing
/// gap it overlaps on the same target line; disjoint existing gaps are kept;
/// duplicate new gaps collapse to one. Deterministic order by
/// [`compare_breaks`].
pub fn merge_breaks(existing: &[DimensionBreak], new: &[DimensionBreak]) -> Vec<DimensionBreak> {
    let mut new_unique: Vec<DimensionBreak> = Vec::new();
    for gap in new {
        if new_unique
            .iter()
            .any(|kept| kept.target() == gap.target() && breaks_overlap(kept, gap))
        {
            continue;
        }
        // A crossing already recorded inside an existing associative gap (all
        // its sources are listed there and its interval is covered) is already
        // satisfied: repeating the same DIMBREAK must stay the named no-op
        // instead of replacing the merged multi-source gap with the single new
        // crossing.
        if existing.iter().any(|old| gap_is_covered_by(old, gap)) {
            continue;
        }
        new_unique.push(gap.clone());
    }
    let mut merged: Vec<DimensionBreak> = existing
        .iter()
        .filter(|old| {
            !new_unique
                .iter()
                .any(|gap| gap.target() == old.target() && breaks_overlap(gap, old))
        })
        .cloned()
        .collect();
    merged.extend(new_unique);
    merged.sort_by(compare_breaks);
    merged.dedup_by(|a, b| a.target() == b.target() && breaks_overlap(a, b));
    merged
}

/// Compute the gap records for the given crossing entities.
///
/// `crossings` pairs each crossing entity id with its current geometry. Each
/// returned gap names the crossing entities whose intersection produced it (a
/// gap merged from overlapping crossings lists every contributing entity, in
/// ascending entity-id order). Returns an empty list when nothing crosses.
pub fn break_gaps_for_crossings(
    dimension: &DimensionGeometry,
    crossings: &[(EntityId, &SemanticGeometry)],
) -> CadResult<Vec<DimensionBreak>> {
    let lines = target_lines(dimension)?;
    let half = DIMBREAK_GAP_WIDTH * 0.5;
    let mut gaps: Vec<DimensionBreak> = Vec::new();
    for line in &lines {
        // (parameter along the target line, crossing index).
        let mut parameters: Vec<(f64, usize)> = Vec::new();
        for (index, &(_, geometry)) in crossings.iter().enumerate() {
            for (x, y) in intersect_crossing(geometry, line) {
                let point = Point3 {
                    x,
                    y,
                    z: line.start.z,
                };
                let t = dot(sub(point, line.start), line.direction);
                let tol = BREAK_GEOMETRY_EPS * (1.0 + line.length);
                if t.is_finite() && t >= -tol && t <= line.length + tol {
                    parameters.push((t.clamp(0.0, line.length), index));
                }
            }
        }
        parameters.sort_by(|a, b| a.0.total_cmp(&b.0));
        let eps = BREAK_GEOMETRY_EPS * (1.0 + line.length);
        // Cluster parameters within `eps`; each cluster carries the crossing
        // indices that met there (a polyline vertex reports the same point from
        // two adjacent segments, and two crossings can coincide).
        let mut clusters: Vec<(f64, Vec<usize>)> = Vec::new();
        for (t, index) in parameters {
            if let Some((last_t, indices)) = clusters.last_mut() {
                if (t - *last_t).abs() <= eps {
                    if !indices.contains(&index) {
                        indices.push(index);
                    }
                    continue;
                }
            }
            clusters.push((t, vec![index]));
        }
        struct Interval {
            lo: f64,
            hi: f64,
            indices: Vec<usize>,
        }
        let mut intervals: Vec<Interval> = Vec::new();
        for (t, indices) in clusters {
            let lo = (t - half).max(0.0);
            let hi = (t + half).min(line.length);
            if hi - lo > 1e-9 {
                intervals.push(Interval { lo, hi, indices });
            }
        }
        // Merge overlapping intervals and union their crossing indices.
        let mut merged: Vec<Interval> = Vec::new();
        for mut interval in intervals {
            if let Some(last) = merged.last_mut() {
                if interval.lo <= last.hi + 1e-9 {
                    last.hi = last.hi.max(interval.hi);
                    for index in interval.indices.drain(..) {
                        if !last.indices.contains(&index) {
                            last.indices.push(index);
                        }
                    }
                    continue;
                }
            }
            merged.push(interval);
        }
        for interval in merged {
            let start_z = line.start.z + (line.end.z - line.start.z) * (interval.lo / line.length);
            let end_z = line.start.z + (line.end.z - line.start.z) * (interval.hi / line.length);
            let mut start = add(line.start, scale(line.direction, interval.lo));
            let mut end = add(line.start, scale(line.direction, interval.hi));
            start.z = start_z;
            end.z = end_z;
            let gap = DimensionBreak::new(line.target, start, end)
                .map_err(|error| invalid(format!("dimbreak.degenerate: {error}")))?;
            let mut sources: Vec<DimensionBreakSource> = Vec::new();
            for index in interval.indices {
                let (entity, geometry) = crossings[index];
                if let Some(kind) = DimensionBreakSourceKind::of_geometry(geometry) {
                    if !sources.iter().any(|kept| kept.entity == entity) {
                        sources.push(
                            DimensionBreakSource::new(entity, kind)
                                .map_err(|error| invalid(format!("dimbreak.source: {error}")))?,
                        );
                    }
                }
            }
            sources.sort_by_key(|source| source.entity.0);
            let gap = if sources.is_empty() {
                gap
            } else {
                gap.with_sources(sources)
                    .map_err(|error| invalid(format!("dimbreak.source: {error}")))?
            };
            gaps.push(gap);
        }
    }
    gaps.sort_by(compare_breaks);
    Ok(gaps)
}

/// The result of re-deriving a dimension's associative break gaps.
#[derive(Debug, Clone, PartialEq)]
pub struct BreakRebuild {
    /// The complete new break list (static gaps kept, associative gaps
    /// recomputed).
    pub breaks: Vec<DimensionBreak>,
    /// Whether the list actually differs from the stored one.
    pub changed: bool,
}

/// Re-derive the associative `DIMBREAK` gaps of `dimension` from the post-edit
/// source geometries.
///
/// * a static gap (empty source list) is kept verbatim;
/// * every source entity referenced by an associative gap is looked up in
///   `post_sources`: a missing entity, an unsupported geometry kind, or a
///   geometry that no longer crosses the drawn dimension/extension lines
///   contributes no gap (its old gaps are removed);
/// * the remaining sources are intersected with the dimension's current drawn
///   lines with the same rule as the `DIMBREAK` command, and their computed
///   gaps replace any overlapping static gap on the same target line (the same
///   "a new gap replaces an overlapping existing one" rule the command uses);
/// * a dimension whose breaks are all static is returned unchanged
///   (`changed == false`).
pub fn rebuild_dimension_breaks(
    dimension: &DimensionGeometry,
    post_sources: &BTreeMap<EntityId, Option<SemanticGeometry>>,
) -> BreakRebuild {
    let old = dimension.breaks();
    let mut source_ids: Vec<EntityId> = Vec::new();
    for gap in old {
        for source in gap.sources() {
            if !source_ids.contains(&source.entity()) {
                source_ids.push(source.entity());
            }
        }
    }
    if source_ids.is_empty() {
        return BreakRebuild {
            breaks: old.to_vec(),
            changed: false,
        };
    }
    let static_breaks: Vec<DimensionBreak> =
        old.iter().filter(|gap| gap.is_static()).cloned().collect();
    let mut crossings: Vec<(EntityId, &SemanticGeometry)> = Vec::new();
    for id in &source_ids {
        if let Some(Some(geometry)) = post_sources.get(id) {
            if DimensionBreakSourceKind::of_geometry(geometry).is_some() {
                crossings.push((*id, geometry));
            }
        }
    }
    let computed = if crossings.is_empty() {
        Vec::new()
    } else {
        match break_gaps_for_crossings(dimension, &crossings) {
            Ok(gaps) => gaps,
            // A dimension whose drawn frame is degenerate keeps its stored
            // gaps rather than losing them to an unrepresentable recompute.
            Err(_) => {
                return BreakRebuild {
                    breaks: old.to_vec(),
                    changed: false,
                }
            }
        }
    };
    let combined = merge_breaks(&static_breaks, &computed);
    let changed = combined.as_slice() != old;
    BreakRebuild {
        breaks: combined,
        changed,
    }
}

/// The XY intersections of one crossing geometry with the infinite target line.
fn intersect_crossing(geometry: &SemanticGeometry, line: &TargetLine) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = Vec::new();
    match geometry {
        SemanticGeometry::Line { start, end } => {
            if let Some(point) = segment_crossing(*start, *end, line) {
                points.push(point);
            }
        }
        SemanticGeometry::Polyline {
            points: vertices,
            bulges,
            closed,
            ..
        } => {
            let count = vertices.len();
            let segment_count = if *closed {
                count
            } else {
                count.saturating_sub(1)
            };
            for index in 0..segment_count {
                let p0 = vertices[index];
                let p1 = vertices[(index + 1) % count];
                let bulge = bulges.get(index).copied().unwrap_or(0.0);
                if bulge.abs() <= 1e-12 {
                    if let Some(point) = segment_crossing(p0, p1, line) {
                        points.push(point);
                    }
                } else {
                    for point in bulge_arc_crossing(p0, p1, bulge, line) {
                        points.push(point);
                    }
                }
            }
        }
        SemanticGeometry::Circle { center, radius, .. } => {
            for point in circle_crossing(*center, *radius, line) {
                points.push(point);
            }
        }
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            for (x, y) in circle_crossing(*center, *radius, line) {
                let angle = (y - center.y).atan2(x - center.x);
                if angle_on_arc(angle, *start, *sweep) {
                    points.push((x, y));
                }
            }
        }
        _ => {}
    }
    points
}

/// Segment-segment crossing of a crossing line against the infinite target
/// line, in XY. Parallel/collinear lines do not cross at a unique point.
fn segment_crossing(start: Point3, end: Point3, line: &TargetLine) -> Option<(f64, f64)> {
    let ax = start.x;
    let ay = start.y;
    let bx = end.x - start.x;
    let by = end.y - start.y;
    let cx = line.start.x;
    let cy = line.start.y;
    let dx = line.direction.x;
    let dy = line.direction.y;
    let denom = bx * dy - by * dx;
    if denom.abs() <= 1e-12 {
        return None;
    }
    let tx = cx - ax;
    let ty = cy - ay;
    let t = (tx * dy - ty * dx) / denom;
    let eps = 1e-9;
    if !(-eps..=1.0 + eps).contains(&t) {
        return None;
    }
    Some((ax + t * bx, ay + t * by))
}

/// The XY intersection points of an infinite line (the target line) with a
/// circle.
fn circle_crossing(center: Point3, radius: f64, line: &TargetLine) -> Vec<(f64, f64)> {
    if !radius.is_finite() || radius <= 0.0 {
        return Vec::new();
    }
    let ox = line.start.x - center.x;
    let oy = line.start.y - center.y;
    let dx = line.direction.x;
    let dy = line.direction.y;
    let a = dx * dx + dy * dy;
    if a <= 1e-18 {
        return Vec::new();
    }
    let b = 2.0 * (ox * dx + oy * dy);
    let c = ox * ox + oy * oy - radius * radius;
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < -1e-9 {
        return Vec::new();
    }
    let root = discriminant.max(0.0).sqrt();
    let mut out = Vec::new();
    for s in [(-b - root) / (2.0 * a), (-b + root) / (2.0 * a)] {
        out.push((line.start.x + dx * s, line.start.y + dy * s));
    }
    out
}

/// Whether an angle (radians) lies on an arc starting at `start` with signed
/// `sweep` (a full circle sweep covers every angle).
fn angle_on_arc(angle: f64, start: f64, sweep: f64) -> bool {
    let two_pi = std::f64::consts::TAU;
    let eps = 1e-9;
    if sweep.abs() >= two_pi - eps {
        return true;
    }
    if sweep >= 0.0 {
        let delta = (angle - start).rem_euclid(two_pi);
        delta <= sweep + eps || two_pi - delta <= eps
    } else {
        let delta = (start - angle).rem_euclid(two_pi);
        delta <= -sweep + eps || two_pi - delta <= eps
    }
}

/// The crossing points of a bulge arc segment with the target line. The arc's
/// center/radius follow the standard bulge formula
/// (`center = mid + perp(chord) * (1 - b²)/(4b)`).
fn bulge_arc_crossing(p0: Point3, p1: Point3, bulge: f64, line: &TargetLine) -> Vec<(f64, f64)> {
    let cx = p1.x - p0.x;
    let cy = p1.y - p0.y;
    let chord = (cx * cx + cy * cy).sqrt();
    if chord <= 1e-12 || !bulge.is_finite() {
        return Vec::new();
    }
    let theta = 4.0 * bulge.atan();
    let half_sin = (theta * 0.5).sin();
    if half_sin.abs() <= 1e-12 {
        return Vec::new();
    }
    let radius = chord / (2.0 * half_sin.abs());
    let mx = (p0.x + p1.x) * 0.5;
    let my = (p0.y + p1.y) * 0.5;
    // perp(chord) = (-cy, cx)
    let offset = (1.0 - bulge * bulge) / (4.0 * bulge);
    let center = Point3 {
        x: mx + (-cy) * offset,
        y: my + cx * offset,
        z: p0.z,
    };
    let start_angle = (p0.y - center.y).atan2(p0.x - center.x);
    let mut out = Vec::new();
    for (x, y) in circle_crossing(center, radius, line) {
        let angle = (y - center.y).atan2(x - center.x);
        if angle_on_arc(angle, start_angle, theta) {
            out.push((x, y));
        }
    }
    out
}
