#![allow(unused_imports, unused_macros)]
use super::*;

/// Project and validate every edge; an unrepresentable edge is skipped.
pub(crate) fn prepare_edges(
    edges: &[PlanarEdge],
    to_2d: &impl Fn(Point3) -> [f64; 2],
) -> Vec<PreparedEdge> {
    let mut prepared = Vec::with_capacity(edges.len());
    for edge in edges {
        let start = to_2d(edge.start);
        let end = to_2d(edge.end);
        if !finite_2d(start) || !finite_2d(end) || distance_2d(start, end) <= STITCH_TOLERANCE {
            continue;
        }
        match edge.curve {
            EdgeCurve::Line => {
                let Some(direction) = unit_2d(sub_2d(end, start)) else {
                    continue;
                };
                prepared.push(PreparedEdge {
                    source: edge.source,
                    bridge: false,
                    curve: PreparedCurve::Line,
                    start,
                    end,
                    start_tangent: direction,
                    end_tangent: direction,
                });
            }
            EdgeCurve::Arc {
                center,
                radius,
                sweep,
            } => {
                let center = to_2d(center);
                if !finite_2d(center)
                    || !radius.is_finite()
                    || radius <= STITCH_TOLERANCE
                    || !sweep.is_finite()
                    || sweep.abs() <= DEGENERATE_SWEEP
                    || sweep.abs() > std::f64::consts::TAU + 1e-9
                {
                    continue;
                }
                // The projected endpoints must sit on one projected circle, and the
                // stored sweep must take the start angle to the end angle; otherwise
                // this "arc" is not a circular arc in the seed frame and is skipped
                // instead of being approximated.
                let start_radius = distance_2d(start, center);
                let end_radius = distance_2d(end, center);
                let radius_2d = 0.5 * (start_radius + end_radius);
                if radius_2d <= STITCH_TOLERANCE
                    || (start_radius - end_radius).abs() > ARC_ENDPOINT_TOLERANCE * radius_2d
                {
                    continue;
                }
                let start_angle = (start[1] - center[1]).atan2(start[0] - center[0]);
                let end_angle = (end[1] - center[1]).atan2(end[0] - center[0]);
                if angle_delta(start_angle + sweep, end_angle).abs() > ARC_ENDPOINT_TOLERANCE {
                    continue;
                }
                let sign = sweep.signum();
                let start_tangent = [-sign * start_angle.sin(), sign * start_angle.cos()];
                let swept_angle = start_angle + sweep;
                let end_tangent = [-sign * swept_angle.sin(), sign * swept_angle.cos()];
                prepared.push(PreparedEdge {
                    source: edge.source,
                    bridge: false,
                    curve: PreparedCurve::Arc {
                        center,
                        radius: radius_2d,
                        start_angle,
                        sweep,
                    },
                    start,
                    end,
                    start_tangent,
                    end_tangent,
                });
            }
        }
    }
    prepared
}
/// The node holding `point`, creating one at `point` when none is close enough.
pub(crate) fn node_index_2d(nodes: &mut Vec<[f64; 2]>, point: [f64; 2]) -> usize {
    for (index, existing) in nodes.iter().enumerate() {
        if distance_2d(*existing, point) <= STITCH_TOLERANCE {
            return index;
        }
    }
    nodes.push(point);
    nodes.len() - 1
}
/// Mark every edge that belongs to a dangling chain (iteratively).
///
/// A degree-1 node cannot be part of a face boundary, so its edge is removed and
/// the degrees are recomputed. Closed loops always survive; spurs (attached or
/// free-standing) disappear before any face is walked.
pub(crate) fn prune_dangling(ends: &[(usize, usize)]) -> Vec<bool> {
    let node_count = ends
        .iter()
        .flat_map(|(start, end)| [*start, *end])
        .max()
        .map_or(0, |node| node + 1);
    let mut alive = vec![true; ends.len()];
    loop {
        let mut degree = vec![0usize; node_count];
        for (index, (start, end)) in ends.iter().enumerate() {
            if !alive[index] {
                continue;
            }
            degree[*start] += 1;
            degree[*end] += 1;
        }
        let mut changed = false;
        for (index, (start, end)) in ends.iter().enumerate() {
            if alive[index] && (degree[*start] < 2 || degree[*end] < 2) {
                alive[index] = false;
                changed = true;
            }
        }
        if !changed {
            return alive;
        }
    }
}
/// The next half-edge of the face on the left: the clockwise neighbour of the
/// reverse half-edge in the node's outgoing fan.
pub(crate) fn next_half_edge(half: usize, half_to: &[usize], incident: &[Vec<usize>]) -> usize {
    let twin = half ^ 1;
    let fan = &incident[half_to[half]];
    let position = fan
        .iter()
        .position(|candidate| *candidate == twin)
        .expect("every live half-edge's twin is incident to its head node");
    fan[(position + fan.len() - 1) % fan.len()]
}
/// Remove out-and-back spike pairs (an edge immediately consumed backwards).
///
/// A bridge or a spur traversed twice contributes no area and no boundary; the
/// pair is dropped so the face ring stays a closed bulge loop.
pub(crate) fn remove_spikes(mut cycle: Vec<usize>) -> Vec<usize> {
    loop {
        let count = cycle.len();
        let mut removed = false;
        for index in 0..count {
            let next = (index + 1) % count;
            if cycle[next] == (cycle[index] ^ 1) {
                let (low, high) = if index < next {
                    (index, next)
                } else {
                    (next, index)
                };
                cycle.remove(high);
                cycle.remove(low);
                removed = true;
                break;
            }
        }
        if !removed || cycle.len() < 3 {
            return cycle;
        }
    }
}
/// Convert one boundary cycle into exact bulge geometry, or refuse it as degenerate.
///
/// A face with only two graph edges (an `ARC` closed by one straight chord) is the
/// thinnest possible lens; the creation-path validator needs three vertices, so
/// that single arc is split **exactly** into two sub-arcs (same circle,
/// `tan(sweep / 8)` each). Nothing is sampled, and every other face keeps one exact
/// segment per graph edge.
pub(crate) fn face_loop(
    cycle: &[usize],
    half_edge: &[usize],
    half_from: &[usize],
    nodes: &[[f64; 2]],
    prepared: &[PreparedEdge],
) -> Option<FaceLoop> {
    // A single half-edge is a self-loop (a full-turn arc) and bounds no lens; two
    // half-edges are the arc + chord lens handled by the exact split below.
    if cycle.len() < 2 {
        return None;
    }
    let mut points = Vec::with_capacity(cycle.len() + 1);
    let mut bulges = Vec::with_capacity(cycle.len() + 1);
    let mut split_done = false;
    for (index, half) in cycle.iter().copied().enumerate() {
        let start = nodes[half_from[half]];
        let end = nodes[half_from[cycle[(index + 1) % cycle.len()]]];
        // A zero-length segment makes the bulge meaningless and the loop invalid.
        if distance_2d(start, end) <= STITCH_TOLERANCE {
            return None;
        }
        points.push(start);
        let (bulge, split) = match prepared[half_edge[half]].curve {
            PreparedCurve::Line => (0.0, None),
            PreparedCurve::Arc {
                center,
                radius,
                start_angle,
                sweep,
            } => {
                // The traversal direction of this half-edge: forward keeps the
                // stored sweep, reverse starts at the end and negates it.
                let (angle, sweep) = if half.is_multiple_of(2) {
                    (start_angle, sweep)
                } else {
                    (start_angle + sweep, -sweep)
                };
                if cycle.len() < 3 && !split_done {
                    split_done = true;
                    let middle_angle = angle + sweep / 2.0;
                    let middle = [
                        center[0] + radius * middle_angle.cos(),
                        center[1] + radius * middle_angle.sin(),
                    ];
                    let sub_bulge = (sweep / 8.0).tan();
                    (sub_bulge, Some((middle, sub_bulge)))
                } else {
                    ((sweep / 4.0).tan(), None)
                }
            }
        };
        bulges.push(bulge);
        if let Some((middle, sub_bulge)) = split {
            points.push(middle);
            bulges.push(sub_bulge);
        }
    }
    if points.len() < 3 {
        return None;
    }
    let signed_area = exact_signed_area(&points, &bulges);
    if !signed_area.is_finite() || signed_area.abs() <= f64::MIN_POSITIVE {
        return None;
    }
    let mut sources: Vec<EntityId> = Vec::new();
    for half in cycle.iter().copied() {
        // An `HPGAPTOL` bridge has no source entity: the face walk must never
        // record the synthetic sentinel id as a boundary source.
        if prepared[half_edge[half]].bridge {
            continue;
        }
        let source = prepared[half_edge[half]].source;
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    let bridged_gaps = cycle
        .iter()
        .filter(|half| prepared[half_edge[**half]].bridge)
        .count();
    Some(FaceLoop {
        points,
        bulges,
        signed_area,
        edge_count: cycle.len() - bridged_gaps,
        bridged_gaps,
        sources,
    })
}
/// The exact signed area of a bulged loop: chord shoelace plus every circular
/// segment. Used for orientation and area comparisons only; the fill keeps the
/// loop's points and bulges.
pub(crate) fn exact_signed_area(points: &[[f64; 2]], bulges: &[f64]) -> f64 {
    let count = points.len();
    let mut area = 0.0;
    for index in 0..count {
        let a = points[index];
        let b = points[(index + 1) % count];
        area += 0.5 * (a[0] * b[1] - b[0] * a[1]);
    }
    for index in 0..count {
        let bulge = bulges[index];
        if bulge == 0.0 || !bulge.is_finite() {
            continue;
        }
        let sweep = 4.0 * bulge.atan();
        let a = points[index];
        let b = points[(index + 1) % count];
        let sin_half = (sweep / 2.0).sin();
        if sin_half.abs() <= 1e-12 {
            continue;
        }
        let radius = distance_2d(a, b) / (2.0 * sin_half.abs());
        area += 0.5 * radius * radius * (sweep - sweep.sin());
    }
    area
}
/// Sample a face ring for containment tests only (the bulge geometry itself is
/// never sampled here). Delegates to the single domain sampler, so a face ring
/// and a stored hatch loop use the same tessellation.
pub(crate) fn face_ring(face: &FaceLoop) -> Vec<[f64; 2]> {
    HatchLoop::new(
        face.points.clone(),
        face.bulges.clone(),
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
    .sampled_ring()
}
/// Locate the half-edge whose left face holds `seed`, by analytic ray casting.
///
/// The first direction that produces an unambiguous crossing wins (a hit on a
/// vertex, or a grazing hit, retries the next direction); the nearest crossing is
/// the one the ray leaves the seed's region through, and the half-edge whose
/// forward tangent keeps the seed on its left is that region's boundary edge.
pub(crate) fn locate_half(
    seed: [f64; 2],
    prepared: &[PreparedEdge],
    nodes: &[[f64; 2]],
    forward_half: &[Option<usize>],
) -> Option<usize> {
    for step in 0..RAY_DIRECTIONS {
        let angle = step as f64 * std::f64::consts::TAU / RAY_DIRECTIONS as f64;
        let direction = [angle.cos(), angle.sin()];
        let mut hits: Vec<(f64, usize, RayHit)> = Vec::new();
        for (index, edge) in prepared.iter().enumerate() {
            if forward_half[index].is_none() {
                continue;
            }
            for hit in ray_hits(edge, seed, direction) {
                hits.push((hit.t, index, hit));
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, index, hit)) = hits.first() else {
            continue;
        };
        if nodes
            .iter()
            .any(|node| distance_2d(*node, hit.point) <= STITCH_TOLERANCE)
        {
            continue;
        }
        let side = cross_2d(hit.tangent, sub_2d(seed, hit.point));
        if side.abs() <= 1e-12 {
            continue;
        }
        let forward = forward_half[*index].expect("checked above");
        return Some(if side > 0.0 { forward } else { forward ^ 1 });
    }
    None
}
/// Every analytic crossing of the ray `seed + t * direction` with one edge.
pub(crate) fn ray_hits(edge: &PreparedEdge, seed: [f64; 2], direction: [f64; 2]) -> Vec<RayHit> {
    match edge.curve {
        PreparedCurve::Line => {
            let span = sub_2d(edge.end, edge.start);
            let denominator = cross_2d(direction, span);
            if denominator.abs() <= 1e-12 {
                return Vec::new();
            }
            let offset = sub_2d(edge.start, seed);
            let t = cross_2d(offset, span) / denominator;
            if t <= RAY_MIN_DISTANCE {
                return Vec::new();
            }
            let u = cross_2d(offset, direction) / denominator;
            if !(0.0..=1.0).contains(&u) {
                return Vec::new();
            }
            vec![RayHit {
                t,
                point: [seed[0] + t * direction[0], seed[1] + t * direction[1]],
                tangent: edge.start_tangent,
            }]
        }
        PreparedCurve::Arc {
            center,
            radius,
            start_angle,
            sweep,
        } => {
            let offset = sub_2d(seed, center);
            let projection = dot_2d(offset, direction);
            let constant = dot_2d(offset, offset) - radius * radius;
            let discriminant = projection * projection - constant;
            if discriminant <= 0.0 {
                return Vec::new();
            }
            let root = discriminant.sqrt();
            let mut hits = Vec::new();
            for t in [-projection - root, -projection + root] {
                if t <= RAY_MIN_DISTANCE {
                    continue;
                }
                let point = [seed[0] + t * direction[0], seed[1] + t * direction[1]];
                let theta = (point[1] - center[1]).atan2(point[0] - center[0]);
                if !angle_within(theta, start_angle, sweep) {
                    continue;
                }
                let sign = sweep.signum();
                hits.push(RayHit {
                    t,
                    point,
                    tangent: [-sign * theta.sin(), sign * theta.cos()],
                });
            }
            hits
        }
    }
}
/// Whether `angle` lies on the arc that starts at `start` and sweeps `sweep`.
pub(crate) fn angle_within(angle: f64, start: f64, sweep: f64) -> bool {
    if !angle.is_finite() || !start.is_finite() || !sweep.is_finite() {
        return false;
    }
    let mut delta = (angle - start) % std::f64::consts::TAU;
    if delta < 0.0 {
        delta += std::f64::consts::TAU;
    }
    if sweep >= 0.0 {
        delta <= sweep + ARC_RANGE_TOLERANCE || delta >= std::f64::consts::TAU - ARC_RANGE_TOLERANCE
    } else {
        delta >= std::f64::consts::TAU + sweep - ARC_RANGE_TOLERANCE || delta <= ARC_RANGE_TOLERANCE
    }
}
pub(crate) fn degenerate_face_refusal() -> CadError {
    CadError::InvalidInput(
        "HATCHPOINT boundary face walk did not terminate: hatch.boundary_face_degenerate (the \
         LINE/ARC half-edge fan is inconsistent; no face is guessed)"
            .into(),
    )
}
pub(crate) fn finite_2d(point: [f64; 2]) -> bool {
    point[0].is_finite() && point[1].is_finite()
}
pub(crate) fn sub_2d(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
