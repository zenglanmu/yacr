#![allow(unused_imports, unused_macros)]
use super::*;

/// The corner operation a polyline-mode FILLET/CHAMFER applies at every eligible
/// junction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PolylineCornerSpec {
    /// FILLET with radius `>= 0` (`0` = sharp corner).
    Fillet { radius: f64, trim: bool },
    /// CHAMFER with `a` along the incoming arm and `b` along the outgoing arm
    /// (our declared orientation rule); `0/0` = intersect-only. When `angle` is
    /// `Some`, the per-vertex outgoing distance is derived from the local corner
    /// angle like the two-line angle method (`b = a·sin α / sin(φ + α)`) and the
    /// stored `b` is unused.
    Chamfer {
        a: f64,
        b: f64,
        angle: Option<f64>,
        trim: bool,
    },
}
impl PolylineCornerSpec {
    pub(crate) fn stem(self) -> &'static str {
        match self {
            Self::Fillet { .. } => "fillet",
            Self::Chamfer { .. } => "chamfer",
        }
    }

    pub(crate) fn command_name(self) -> &'static str {
        match self {
            Self::Fillet { .. } => "FILLET POLYLINE",
            Self::Chamfer { .. } => "CHAMFER POLYLINE",
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Fillet { .. } => "fillet polyline",
            Self::Chamfer { .. } => "chamfer polyline",
        }
    }

    pub(crate) fn diagnostic_code(self) -> &'static str {
        match self {
            Self::Fillet { .. } => "drawing.fillet_polyline",
            Self::Chamfer { .. } => "drawing.chamfer_polyline",
        }
    }

    pub(crate) fn trim(self) -> bool {
        match self {
            Self::Fillet { trim, .. } | Self::Chamfer { trim, .. } => trim,
        }
    }
}
/// The result of one polyline corner plan.
pub(crate) struct PolylinePlan {
    /// The rewritten vertices (trim on).
    pub points: Vec<Point3>,
    /// One bulge per vertex; the trailing entry of an open polyline is unused.
    pub bulges: Vec<f64>,
    pub closed: bool,
    /// Joining entities to insert (trim off only).
    pub inserted: Vec<SemanticGeometry>,
    pub cornered: usize,
    pub skipped: usize,
}
/// A `<stem>.polyline_<code>: <detail>` refusal string (the planner's currency).
pub(crate) fn refusal(stem: &str, code: &str, detail: impl std::fmt::Display) -> String {
    format!("{stem}.polyline_{code}: {detail}")
}
/// One polyline segment.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seg {
    pub(crate) start: Point3,
    pub(crate) end: Point3,
    pub(crate) length: f64,
    bulge: f64,
    straight: bool,
}
/// One eligible junction, resolved to the two tangent points and the join.
pub(crate) struct Candidate {
    pub(crate) left: usize,
    pub(crate) right: usize,
    /// The arc segment removed by this corner, if any.
    pub(crate) inter: Option<usize>,
    pub(crate) t_left: Point3,
    pub(crate) t_right: Point3,
    /// Bulge of the joining segment (`0.0` for a chamfer/intersect-only).
    pub(crate) bulge: f64,
    /// The joining entity a trim-off rewrite inserts (`None` when degenerate).
    pub(crate) join: Option<SemanticGeometry>,
    /// How much of the left segment's `end` endpoint the corner consumes.
    pub(crate) consume_left: f64,
    /// How much of the right segment's `start` endpoint the corner consumes.
    pub(crate) consume_right: f64,
    /// This candidate closes an open polyline (start/end junction).
    pub(crate) closing: bool,
}
/// Plan the polyline rewrite: apply the corner operation at every eligible
/// junction of `points`/`bulges`.
///
/// Returns the rewritten polyline for trim on, or the joining entities for trim
/// off. Every refusal is a `String` naming its code and the plan is
/// **all-or-nothing**: a refusal means the caller writes nothing. The plan is
/// pure — no database, no session, no history.
pub(crate) fn plan_polyline_corners(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    spec: PolylineCornerSpec,
    tol: f64,
) -> Result<PolylinePlan, String> {
    let stem = spec.stem();
    validate_spec(spec, stem)?;
    let count = points.len();
    if count < 3 {
        return Err(refusal(
            stem,
            "too_few_vertices",
            format!("a polyline needs at least three vertices, got {count}"),
        ));
    }
    if !points.iter().all(|p| is_finite_point(*p)) {
        return Err(refusal(
            stem,
            "degenerate",
            "the polyline has a non-finite vertex",
        ));
    }
    if !is_xy_parallel(points) {
        return Err(refusal(
            stem,
            "not_planar",
            "the polyline vertices are not coplanar in a plane parallel to world XY",
        ));
    }
    let seg_count = if closed { count } else { count - 1 };
    let mut segs: Vec<Seg> = Vec::with_capacity(seg_count);
    for index in 0..seg_count {
        let start = points[index];
        let end = points[(index + 1) % count];
        let length = distance(start, end);
        if !length.is_finite() || length <= tol {
            return Err(refusal(
                stem,
                "degenerate",
                format!(
                    "vertices {index} and {} coincide (a zero-length segment has no direction)",
                    (index + 1) % count
                ),
            ));
        }
        let bulge = bulges.get(index).copied().unwrap_or(0.0);
        if !bulge.is_finite() {
            return Err(refusal(
                stem,
                "degenerate",
                format!("segment {index} has a non-finite bulge"),
            ));
        }
        segs.push(Seg {
            start,
            end,
            length,
            bulge,
            straight: bulge.abs() <= tol,
        });
    }
    for index in 0..seg_count {
        let next = if closed {
            (index + 1) % seg_count
        } else {
            index + 1
        };
        if next < seg_count && !segs[index].straight && !segs[next].straight {
            return Err(refusal(
                stem,
                "arc_chain",
                format!("segments {index} and {next} are both arcs; only a single intervening arc is supported"),
            ));
        }
    }

    // Every eligible junction, in the polyline's own order.
    let mut candidates = Vec::new();
    let in_range = |index: usize| closed || index < seg_count;
    for left in 0..seg_count {
        if !segs[left].straight {
            continue;
        }
        let adjacent = left + 1;
        if in_range(adjacent) {
            let right = adjacent % seg_count;
            if segs[right].straight {
                if let Some(candidate) =
                    build_candidate(&segs, left, right, None, false, spec, tol)?
                {
                    candidates.push(candidate);
                }
            }
        }
        let middle = left + 1;
        let far = left + 2;
        if in_range(middle) && in_range(far) {
            let mid = middle % seg_count;
            let right = far % seg_count;
            if !segs[mid].straight && segs[right].straight {
                if let Some(candidate) =
                    build_candidate(&segs, left, right, Some(mid), false, spec, tol)?
                {
                    candidates.push(candidate);
                }
            }
        }
    }
    if !closed {
        // Start/end junction: the start and end segments are joined by the
        // corner of their infinite lines and the result closes the polyline.
        let left = seg_count - 1;
        if segs[left].straight && segs[0].straight {
            if let Some(candidate) = build_candidate(&segs, left, 0, None, true, spec, tol)? {
                candidates.push(candidate);
            }
        }
    }

    if !spec.trim() {
        let inserted = candidates
            .iter()
            .filter_map(|candidate| candidate.join.clone())
            .collect();
        return Ok(PolylinePlan {
            points: points.to_vec(),
            bulges: bulges.to_vec(),
            closed,
            inserted,
            cornered: candidates.iter().filter(|c| c.join.is_some()).count(),
            skipped: candidates.iter().filter(|c| c.join.is_none()).count(),
        });
    }

    // Trim on: greedy per-segment budget (too-short segments stay unmodified).
    let mut start_pt: Vec<Point3> = segs.iter().map(|seg| seg.start).collect();
    let mut end_pt: Vec<Point3> = segs.iter().map(|seg| seg.end).collect();
    let mut removed = vec![false; seg_count];
    let mut join_bulge = vec![0.0; seg_count];
    let mut start_used = vec![0.0; seg_count];
    let mut end_used = vec![0.0; seg_count];
    let mut cornered = 0usize;
    let mut skipped = 0usize;
    let mut closing_accepted = false;
    for candidate in &candidates {
        let fits = start_used[candidate.left] + end_used[candidate.left] + candidate.consume_left
            <= segs[candidate.left].length - tol
            && start_used[candidate.right] + end_used[candidate.right] + candidate.consume_right
                <= segs[candidate.right].length - tol;
        if !fits {
            skipped += 1;
            continue;
        }
        end_pt[candidate.left] = candidate.t_left;
        start_pt[candidate.right] = candidate.t_right;
        end_used[candidate.left] += candidate.consume_left.max(0.0);
        start_used[candidate.right] += candidate.consume_right.max(0.0);
        if let Some(middle) = candidate.inter {
            removed[middle] = true;
        }
        join_bulge[candidate.left] = candidate.bulge;
        cornered += 1;
        if candidate.closing {
            closing_accepted = true;
        }
    }
    let (points_out, bulges_out) = assemble(&segs, &start_pt, &end_pt, &removed, &join_bulge, tol);
    Ok(PolylinePlan {
        points: points_out,
        bulges: bulges_out,
        closed: closed || closing_accepted,
        inserted: Vec::new(),
        cornered,
        skipped,
    })
}
/// Walk the kept segments and assemble the rewritten vertices/bulges.
pub(crate) fn assemble(
    segs: &[Seg],
    start_pt: &[Point3],
    end_pt: &[Point3],
    removed: &[bool],
    join_bulge: &[f64],
    tol: f64,
) -> (Vec<Point3>, Vec<f64>) {
    let same = |a: Point3, b: Point3| distance(a, b) <= tol;
    let mut points: Vec<Point3> = Vec::new();
    let mut bulges: Vec<f64> = Vec::new();
    let mut previous: Option<usize> = None;
    for (index, seg) in segs.iter().enumerate() {
        if removed[index] {
            continue;
        }
        let start = start_pt[index];
        match previous {
            None => {
                points.push(start);
                bulges.push(seg.bulge);
            }
            Some(prev) => {
                if same(*points.last().unwrap_or(&start), start) {
                    // Shared vertex (a skipped corner): the previous point's
                    // outgoing segment is this one.
                    if let Some(last) = bulges.last_mut() {
                        *last = seg.bulge;
                    }
                } else {
                    // The accepted corner opens a gap: the previous point's
                    // outgoing segment is the joining segment.
                    if let Some(last) = bulges.last_mut() {
                        *last = join_bulge[prev];
                    }
                    points.push(start);
                    bulges.push(seg.bulge);
                }
            }
        }
        let end = end_pt[index];
        if !same(start, end) {
            points.push(end);
            bulges.push(0.0);
        }
        previous = Some(index);
    }
    if points.len() > 1 && same(*points.last().unwrap(), points[0]) {
        // A closed polyline's walk returns to its first vertex: drop the
        // duplicate (its outgoing bulge is the last segment's, already set).
        points.pop();
        bulges.pop();
    } else if let Some(prev) = previous {
        // The final point is a distinct vertex: its outgoing segment is the
        // accepted start/end corner's join (or the unused trailing bulge of an
        // open polyline, which is the zero default).
        if let Some(last) = bulges.last_mut() {
            *last = join_bulge[prev];
        }
    }
    (points, bulges)
}
