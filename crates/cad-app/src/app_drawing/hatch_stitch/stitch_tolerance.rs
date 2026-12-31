#![allow(unused_imports, unused_macros)]
use super::*;

/// The absolute endpoint-chaining tolerance, in world units.
///
/// See the module docs: the hatch boundary is model-space world geometry, so an
/// absolute gap is the only honest tolerance here (there is no drawing scale or
/// unit context in this layer to make a relative one meaningful). Endpoints within
/// this distance are the same node. A larger gap is a real opening unless the
/// session `HPGAPTOL` tolerance (`> 0`) bridges it with a straight segment (see
/// [`super::gap_bridge`]); with the default `HPGAPTOL 0` it is refused exactly
/// as before.
pub(crate) const STITCH_TOLERANCE: f64 = 1e-6;
/// An `ARC` sweep at or below this magnitude is numerically no arc at all.
///
/// The classifier refuses such an edge as `hatch.boundary_degenerate` before
/// stitching; the value matches the tessellator's "no visible arc" slack.
pub(crate) const DEGENERATE_SWEEP: f64 = 1e-12;
/// One directed boundary edge offered to the stitcher.
///
/// `start → end` is the entity's own direction (`Arc` sweeps from `start` along
/// its stored sweep); the stitcher may consume it either way round.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StitchEdge {
    pub(crate) start: Point3,
    pub(crate) end: Point3,
}
/// How one loop segment consumes its edge.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StitchSegment {
    /// Index into [`stitch_edges`]' edge list: the caller's source edges first,
    /// followed by the accepted gap bridges. A bridge index is `>=` the
    /// caller's source-edge count (there is no source entity and its bulge is
    /// always `0`).
    pub(crate) edge: usize,
    /// `true` when the segment runs `end → start`, i.e. against the stored
    /// direction (an `Arc`'s sweep then flips sign).
    pub(crate) reversed: bool,
}
/// One closed loop stitched from `LINE`/`ARC` edges.
#[derive(Debug, Clone)]
pub(crate) struct StitchedLoop {
    /// One vertex per segment, in traversal order: vertex `i` is where segment `i`
    /// starts, and the closing segment ends back at vertex 0.
    pub(crate) points: Vec<Point3>,
    pub(crate) segments: Vec<StitchSegment>,
    /// How many segments are `HPGAPTOL` gap bridges (straight segments between
    /// two formerly free endpoints; never source entities).
    pub(crate) bridges: usize,
}
/// Stitch `edges` into closed loops, preserving selection order.
///
/// Returns one loop per edge-connected closed chain, in the order the chains are
/// discovered (the first unconsumed edge seeds each chain). Refusals change
/// nothing and name their reason: `hatch.boundary_branch` (ambiguous node) or
/// `hatch.boundary_open` (an unconsumed open chain).
///
/// `gap_tolerance` is the session `HPGAPTOL` value: when it is `> 0`, free
/// endpoints (degree-one nodes) within it are bridged by straight segments
/// through [`super::gap_bridge::bridge_free_endpoints`] before the chains are
/// walked. `0.0` (the default) bridges nothing and keeps the pre-`HPGAPTOL`
/// behaviour and refusal text byte for byte.
pub(crate) fn stitch_edges(
    edges: &[StitchEdge],
    gap_tolerance: f64,
) -> CadResult<Vec<StitchedLoop>> {
    if edges.is_empty() {
        return Ok(Vec::new());
    }
    let source_edges = edges.len();

    // 1. Node clustering (`start`, `end`) per edge, in selection order.
    let mut nodes: Vec<Point3> = Vec::new();
    let mut ends: Vec<(usize, usize)> = Vec::with_capacity(edges.len());
    for edge in edges {
        let start = node_index(&mut nodes, edge.start);
        let end = node_index(&mut nodes, edge.end);
        ends.push((start, end));
    }

    // 2. Branch check: more than two edge ends at one node has no unique pairing.
    let mut degree = vec![0usize; nodes.len()];
    for (start, end) in &ends {
        degree[*start] += 1;
        degree[*end] += 1;
    }
    if let Some((node, count)) = degree
        .iter()
        .copied()
        .enumerate()
        .find(|(_, count)| *count > 2)
    {
        let point = nodes[node];
        return Err(CadError::InvalidInput(format!(
            "HATCH boundary stitching is ambiguous: hatch.boundary_branch ({count} edge ends meet \
             at node ({}, {}, {}); a branch point has no unique pairing and is never guessed)",
            point.x, point.y, point.z
        )));
    }

    // 2b. `HPGAPTOL`: bridge open chains whose free endpoints are close enough.
    //     Bridges are accepted greedily from the smallest gap; each free node is
    //     used at most once, and a bridge becomes one more straight edge in the
    //     walk (index `source_edges + k`, bulge 0, no source entity).
    let bridges = super::gap_bridge::bridge_free_endpoints(&nodes, &ends, gap_tolerance, distance);
    for bridge in &bridges {
        ends.push((bridge.from, bridge.to));
    }

    // Undirected adjacency: `(edge index, true when the edge's start is at node)`.
    let mut incident: Vec<Vec<(usize, bool)>> = vec![Vec::new(); nodes.len()];
    for (index, (start, end)) in ends.iter().enumerate() {
        incident[*start].push((index, true));
        incident[*end].push((index, false));
    }

    // 3./4. Walk every edge-connected component exactly once.
    let mut used = vec![false; ends.len()];
    let mut loops = Vec::new();
    let mut unconsumed = 0usize;
    for seed in 0..edges.len() {
        if used[seed] {
            continue;
        }
        let (segments, closed) = walk_component(seed, &ends, &incident, &mut used);
        if closed {
            let points = segments
                .iter()
                .map(|segment| {
                    let (start, end) = ends[segment.edge];
                    nodes[if segment.reversed { end } else { start }]
                })
                .collect();
            let bridges = segments
                .iter()
                .filter(|segment| segment.edge >= source_edges)
                .count();
            loops.push(StitchedLoop {
                points,
                segments,
                bridges,
            });
        } else {
            // Only selected source edges are counted: a bridge segment in an
            // incomplete component is derived, not an unconsumed selection.
            unconsumed += segments
                .iter()
                .filter(|segment| segment.edge < source_edges)
                .count();
        }
    }
    if unconsumed > 0 {
        let gap_note = if gap_tolerance > 0.0 {
            format!(
                "the stitching tolerance is {STITCH_TOLERANCE:e} world units and the gap \
                 tolerance HPGAPTOL is {} world units; a gap larger than HPGAPTOL is never \
                 bridged",
                SessionState::format_hpgap_tol(gap_tolerance)
            )
        } else {
            format!(
                "the stitching tolerance is {STITCH_TOLERANCE:e} world units and a larger gap \
                 is never bridged"
            )
        };
        return Err(CadError::InvalidInput(format!(
            "HATCH boundary is not closed: hatch.boundary_open ({unconsumed} unconsumed of {} \
             selected LINE/ARC edge(s) form an open chain; {gap_note})",
            source_edges
        )));
    }
    Ok(loops)
}
/// The node holding `point`, creating one at `point` when none is close enough.
pub(crate) fn node_index(nodes: &mut Vec<Point3>, point: Point3) -> usize {
    for (index, existing) in nodes.iter().enumerate() {
        if distance(*existing, point) <= STITCH_TOLERANCE {
            return index;
        }
    }
    nodes.push(point);
    nodes.len() - 1
}
/// Walk one edge-connected component, consuming every edge it contains.
///
/// Returns the traversal chain and whether it closed. An open chain is walked in
/// both directions from the seed, so the refusal reports the whole unconsumed
/// chain rather than an arbitrary half of it.
pub(crate) fn walk_component(
    seed: usize,
    ends: &[(usize, usize)],
    incident: &[Vec<(usize, bool)>],
    used: &mut [bool],
) -> (Vec<StitchSegment>, bool) {
    used[seed] = true;
    let start_node = ends[seed].0;
    let mut segments = vec![StitchSegment {
        edge: seed,
        reversed: false,
    }];
    let mut node = ends[seed].1;
    let mut closed = false;
    loop {
        if node == start_node {
            closed = true;
            break;
        }
        let Some(&(edge, at_start)) = incident[node].iter().find(|(edge, _)| !used[*edge]) else {
            break;
        };
        used[edge] = true;
        // Leaving `node` through an edge whose *start* is here traverses it
        // forward; leaving through its end traverses it backwards.
        segments.push(StitchSegment {
            edge,
            reversed: !at_start,
        });
        node = if at_start { ends[edge].1 } else { ends[edge].0 };
    }
    if !closed {
        let mut head = Vec::new();
        let mut node = start_node;
        while let Some(&(edge, at_start)) = incident[node].iter().find(|(edge, _)| !used[*edge]) {
            used[edge] = true;
            // This edge must *end* at `node`: entering it at its start means the
            // chain runs it backwards.
            head.push(StitchSegment {
                edge,
                reversed: at_start,
            });
            node = if at_start { ends[edge].1 } else { ends[edge].0 };
        }
        head.reverse();
        head.extend(segments);
        segments = head;
    }
    (segments, closed)
}

// ---------------------------------------------------------------------------
// Planar half-edge graph and face walk (HATCHPOINT edge-chain discovery)
// ---------------------------------------------------------------------------
/// Angular slack for the "is this angle inside the arc's swept range" test.
pub(crate) const ARC_RANGE_TOLERANCE: f64 = 1e-9;
/// Angular slack for matching an arc's stored sweep to its two endpoints.
pub(crate) const ARC_ENDPOINT_TOLERANCE: f64 = 1e-6;
/// A ray crossing this close to the seed is the seed itself, not a crossing.
pub(crate) const RAY_MIN_DISTANCE: f64 = 1e-12;
/// How many ray directions point location may try before it gives up.
pub(crate) const RAY_DIRECTIONS: usize = 16;
/// The exact curve of one face-walk edge, in the seed plane.
#[derive(Debug, Clone, Copy)]
pub(crate) enum EdgeCurve {
    /// A straight segment: one direction for the whole edge.
    Line,
    /// A circular arc, kept exactly by centre/radius/sweep (never sampled).
    Arc {
        center: Point3,
        radius: f64,
        sweep: f64,
    },
}
/// One undirected boundary edge offered to the planar face walk.
///
/// `start` → `end` is the entity's own direction (an `ARC` sweeps from its start
/// along `sweep`); the walk may consume the edge either way round.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PlanarEdge {
    /// The entity this edge came from (boundary-set / remove / add filtering).
    pub(crate) source: EntityId,
    pub(crate) start: Point3,
    pub(crate) end: Point3,
    pub(crate) curve: EdgeCurve,
}
/// One closed face of the planar edge graph, as exact bulge geometry.
#[derive(Debug, Clone)]
pub(crate) struct FaceLoop {
    /// One vertex per traversed half-edge, in walk order.
    pub(crate) points: Vec<[f64; 2]>,
    /// `tan(sweep / 4)` per segment (`0` for a `LINE`), signed by the traversal.
    pub(crate) bulges: Vec<f64>,
    /// Exact signed area: positive when the region lies on the walk's left.
    pub(crate) signed_area: f64,
    /// Boundary edges the face consumes (after removing out-and-back spikes).
    pub(crate) edge_count: usize,
    /// How many of those boundary segments are `HPGAPTOL` gap bridges (straight
    /// segments between formerly free endpoints; never source entities).
    pub(crate) bridged_gaps: usize,
    /// Source entities of the half-edges that bound this face, deduplicated in
    /// walk order.
    pub(crate) sources: Vec<EntityId>,
}
/// The exhaustive face set of one planar edge graph.
pub(crate) struct PlanarFaces {
    /// Every face with at least three distinct vertices and a non-zero area.
    pub(crate) faces: Vec<FaceLoop>,
    /// The face the analytic ray/walk located around the seed, if any.
    ///
    /// It is the seed's region: a counter-clockwise cycle is that region's own
    /// outer boundary; a region with holes can be met on one of its clockwise hole
    /// cycles, in which case the outer boundary is the smallest positive-area face
    /// whose ring contains the seed (see [`walk_faces`]).
    pub(crate) containing: Option<usize>,
}
/// One 2D edge after projection, with its analytic curve and end tangents.
pub(crate) struct PreparedEdge {
    /// The source entity of the original [`PlanarEdge`].
    pub(crate) source: EntityId,
    /// `true` for a synthetic `HPGAPTOL` bridge segment: a straight line
    /// between two formerly free endpoints with no source entity.
    pub(crate) bridge: bool,
    pub(crate) curve: PreparedCurve,
    pub(crate) start: [f64; 2],
    pub(crate) end: [f64; 2],
    /// Unit direction of travel at `start` (`start → end`).
    pub(crate) start_tangent: [f64; 2],
    /// Unit direction of travel at `end` (`start → end`).
    pub(crate) end_tangent: [f64; 2],
}
#[derive(Clone, Copy)]
pub(crate) enum PreparedCurve {
    Line,
    Arc {
        center: [f64; 2],
        radius: f64,
        start_angle: f64,
        sweep: f64,
    },
}
/// One ray/edge crossing: the travelled distance, the point and the forward
/// (stored-direction) tangent there.
pub(crate) struct RayHit {
    pub(crate) t: f64,
    pub(crate) point: [f64; 2],
    pub(crate) tangent: [f64; 2],
}
/// Build the planar subdivision of `edges` and locate the face holding `seed`.
///
/// The seed and the edges must lie in `plane`'s own 2D frame; the caller filters
/// visibility, plane and elevation. A face walk that does not terminate is refused
/// by name (`hatch.boundary_face_degenerate`) because that would be an internal
/// invariant break, not a property of the input.
///
/// `gap_tolerance` is the session `HPGAPTOL` value: when it is `> 0`, free
/// endpoints (degree-one nodes) within it are bridged by straight segments
/// **before** dangling chains are pruned, so a nearly closed loop or two open
/// chains can bound a face. `0.0` (the default) adds no bridge and keeps the
/// pre-`HPGAPTOL` discovery exactly.
pub(crate) fn walk_faces(
    edges: &[PlanarEdge],
    plane: &HatchPlane,
    seed: Point3,
    gap_tolerance: f64,
) -> CadResult<PlanarFaces> {
    let to_2d = plane_projection(plane);
    let mut prepared = prepare_edges(edges, &to_2d);

    // 1. Cluster endpoints at the absolute stitching tolerance.
    let mut nodes: Vec<[f64; 2]> = Vec::new();
    let mut ends: Vec<(usize, usize)> = Vec::with_capacity(prepared.len());
    for edge in &prepared {
        let start = node_index_2d(&mut nodes, edge.start);
        let end = node_index_2d(&mut nodes, edge.end);
        ends.push((start, end));
    }

    // 1b. `HPGAPTOL`: bridge free endpoints (degree one) within the tolerance
    //     with straight segments, using the same greedy nearest-gap rule the
    //     selection stitcher uses. A bridge is a `PreparedEdge` with no source
    //     entity, so it never becomes a candidate source id.
    let bridges =
        super::gap_bridge::bridge_free_endpoints(&nodes, &ends, gap_tolerance, distance_2d);
    for bridge in bridges {
        let start = nodes[bridge.from];
        let end = nodes[bridge.to];
        let Some(direction) = unit_2d(sub_2d(end, start)) else {
            continue;
        };
        ends.push((bridge.from, bridge.to));
        prepared.push(PreparedEdge {
            source: EntityId(0),
            bridge: true,
            curve: PreparedCurve::Line,
            start,
            end,
            start_tangent: direction,
            end_tangent: direction,
        });
    }
    if prepared.len() < 2 {
        return Ok(PlanarFaces {
            faces: Vec::new(),
            containing: None,
        });
    }

    // 2. A degree-1 node ends an open chain, which bounds no face: prune every
    //    dangling chain iteratively. A closed loop always keeps degree >= 2.
    let alive = prune_dangling(&ends);

    // 3. One edge becomes two half-edges (forward = even, reverse = odd), so the
    //    twin of half-edge `h` is always `h ^ 1`.
    let mut half_edge: Vec<usize> = Vec::new();
    let mut half_from: Vec<usize> = Vec::new();
    let mut half_to: Vec<usize> = Vec::new();
    let mut half_angle: Vec<f64> = Vec::new();
    let mut forward_half: Vec<Option<usize>> = vec![None; prepared.len()];
    for (index, edge) in prepared.iter().enumerate() {
        if !alive[index] {
            continue;
        }
        let (start, end) = ends[index];
        forward_half[index] = Some(half_edge.len());
        half_edge.push(index);
        half_from.push(start);
        half_to.push(end);
        half_angle.push(edge.start_tangent[1].atan2(edge.start_tangent[0]));
        half_edge.push(index);
        half_from.push(end);
        half_to.push(start);
        half_angle.push((-edge.end_tangent[1]).atan2(-edge.end_tangent[0]));
    }
    let half_count = half_edge.len();
    let mut incident: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for half in 0..half_count {
        incident[half_from[half]].push(half);
    }
    for list in &mut incident {
        list.sort_by(|a, b| half_angle[*a].total_cmp(&half_angle[*b]));
    }

    // 4. Walk every unvisited half-edge: each walk is one boundary cycle of a face.
    let mut visited = vec![false; half_count];
    let mut cycle_of_half = vec![usize::MAX; half_count];
    let mut cycles: Vec<Vec<usize>> = Vec::new();
    for start in 0..half_count {
        if visited[start] {
            continue;
        }
        let cycle_index = cycles.len();
        let mut cycle = Vec::new();
        let mut half = start;
        loop {
            if visited[half] || cycle.len() > half_count {
                return Err(degenerate_face_refusal());
            }
            visited[half] = true;
            cycle_of_half[half] = cycle_index;
            cycle.push(half);
            half = next_half_edge(half, &half_to, &incident);
            if half == start {
                break;
            }
        }
        cycles.push(remove_spikes(cycle));
    }

    // 5. Keep the closed, non-degenerate faces and remember the half → face map.
    let mut faces = Vec::new();
    let mut face_of_cycle: Vec<Option<usize>> = vec![None; cycles.len()];
    for (index, cycle) in cycles.iter().enumerate() {
        if let Some(face) = face_loop(cycle, &half_edge, &half_from, &nodes, &prepared) {
            face_of_cycle[index] = Some(faces.len());
            faces.push(face);
        }
    }
    let mut face_of_half = vec![usize::MAX; half_count];
    for (half, cycle) in cycle_of_half.iter().copied().enumerate() {
        if let Some(face) = face_of_cycle[cycle] {
            face_of_half[half] = face;
        }
    }

    // 6. Locate the seed: the ray finds the half-edge whose left face holds it and
    //    the walk of that half-edge names the face. A positive (counter-clockwise)
    //    cycle is the region's own outer boundary; a negative cycle is the hole
    //    side of a region that has several boundary cycles, so its outer boundary
    //    is resolved as the smallest positive face that contains the seed.
    let seed_2d = to_2d(seed);
    let ray_face = locate_half(seed_2d, &prepared, &nodes, &forward_half)
        .map(|half| face_of_half[half])
        .filter(|face| *face != usize::MAX);
    let containing = match ray_face {
        None => None,
        Some(face) if faces[face].signed_area > 0.0 => Some(face),
        Some(_) => {
            let mut best: Option<usize> = None;
            for (index, face) in faces.iter().enumerate() {
                if face.signed_area <= 0.0 {
                    continue;
                }
                if !cad_domain::hatch::point_in_ring(seed_2d, &face_ring(face)) {
                    continue;
                }
                if best.is_none_or(|current: usize| face.signed_area < faces[current].signed_area) {
                    best = Some(index);
                }
            }
            best
        }
    };
    Ok(PlanarFaces { faces, containing })
}
