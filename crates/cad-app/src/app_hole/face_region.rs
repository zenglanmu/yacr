//! Area centroid and face-region containment for `HOLE FACE`.
//!
//! The selected planar face is bounded by one outer loop and zero or more inner
//! (hole) loops. Every loop is sampled into a closed world-space polyline
//! (`Line` contributes its start point, a full `Circle` is sampled in 64
//! chords, a proper `Arc` in `ceil(64 * sweep / 2π)` chords, and `Unsupported`
//! curves are refused unless they are the only content of the face), projected
//! into an orthonormal frame of the face plane and treated as a polygon for
//! topology and point containment. The hole-circle fit's distance check
//! measures `Line`/`Circle`/`Arc` loops against the true curves
//! (`face_distance`).
//!
//! The **area and area centroid** of each loop are integrated exactly in
//! closed form by Green's theorem for every supported curve (`Line`, `Circle`,
//! `Arc`) in the same face-plane frame (`face_area`). A loop with a curve that
//! cannot be integrated exactly falls back to the shoelace area and centroid
//! of its sampled polygon. `Unsupported` curves are still refused by
//! `sample_loop` before this point when the loop also contains sampled curves
//! (the fallback is only reachable through the helper directly).
//!
//! Ring topology is validated before the region centroid formula (the
//! degenerate-ring area checks below run first):
//!
//! * every ring must sample at least three distinct points, be finite and
//!   enclose a non-zero area (exact Green integral for supported curves, the
//!   shoelace polygon only as the fallback); otherwise `hole.face_bounds` (the
//!   pre-existing degenerate-ring code);
//! * every ring must be simple: for a ring of `Line`/`Circle`/`Arc` edges the
//!   true curves are tested (`face_intersect::exact_ring_self_intersects`) —
//!   non-adjacent edges may not intersect (proper crossings, endpoint touches,
//!   T-junctions, collinear overlaps and near-touches within `1e-9` all count),
//!   and adjacent edges may only meet at their common endpoint(s) (no second
//!   crossing, collinear overlap or fold-back). A ring with an edge without an
//!   exact 2D description falls back to the sampled polygon `ring_is_simple`
//!   (the same rules with `TOPOLOGY_EPSILON`). A self-intersecting outer loop
//!   is `hole.face_loops` with `the outer loop self-intersects`; any other
//!   self-intersecting ring is `hole.face_loops` with `an inner loop
//!   self-intersects`;
//! * exactly one ring must **strictly contain** every vertex of every other
//!   ring: against the candidate ring's true curves
//!   (`face_inside::exact_point_strictly_inside_loop`) when the candidate loop
//!   is made of `Line`/`Circle`/`Arc`, per vertex, with the sampled
//!   `point_strictly_inside` fallback; a vertex on the boundary does not count
//!   as strictly inside. That ring is the outer boundary. With zero or several
//!   such candidates the face is refused with the stable code
//!   `hole.face_loops: the face rings are not one outer loop with holes`,
//!   before any kernel work or transaction;
//! * every inner ring must have all vertices strictly inside the outer ring
//!   (same exact-or-sampled vertex test) and no edge that intersects any outer
//!   edge; two inner rings must have no intersecting edges. The edge test is
//!   exact on the true curves (`face_intersect::exact_rings_intersect`) when
//!   both loops are made of `Line`/`Circle`/`Arc`, and falls back to the
//!   sampled `rings_intersect` when either loop has an edge without an exact 2D
//!   description. Touching, shared endpoints, T-junctions, collinear overlaps,
//!   tangency and coincident circle arcs are intersections. Inner rings must
//!   not nest: a sampled vertex of one ring inside the other ring's true curves
//!   (same exact-or-sampled vertex test) is refused. Violations are also
//!   `hole.face_loops` with a reason attached.
//!
//! The degenerate-ring area check runs before the per-ring simplicity check,
//! so a symmetric bowtie whose shoelace area is zero (for example
//! `(0,0)-(10,0)-(0,8)-(10,8)`) is still `hole.face_bounds`; a self-intersecting
//! polygon with non-zero shoelace area is `hole.face_loops`. Cross-ring
//! topology is checked after the per-ring simplicity check.
//!
//! Once the outer/inner classification is proven, every non-outer ring is
//! subtracted:
//!
//! ```text
//! A_out = |A(outer)|,  A_in_i = |A(inner_i)|
//! C = (A_out · C_outer − Σ A_in_i · C_inner_i) / (A_out − Σ A_in_i)
//! ```
//!
//! where each loop's `A` and `C` are the exact Green-theorem area and centroid
//! for `Line`/`Circle`/`Arc` loops (the shoelace polygon formula only as the
//! helper fallback for a loop that cannot be integrated exactly). A loop's
//! area is orientation-independent (`|A|`), so reversed loop directions (as
//! produced by a neighbouring face) do not change the result.
//!
//! **Exact curves, sampled vertices**: ring simplicity
//! (`face_intersect::exact_ring_self_intersects`), inner-loop nesting (the
//! sampled vertices of one ring tested against the other ring's true curves),
//! outer/inner classification (the true candidate ring against the **sampled
//! vertices** of every other ring, not every point of the other ring's true
//! curve) and cross-ring edge intersection all test the true curves when the
//! loops are made of `Line`/`Circle`/`Arc`. A loop with an `Unsupported` (or
//! otherwise unprojectable) edge falls back to the sampled polygon for
//! simplicity, vertex containment and edge intersection; this is the same
//! fallback contract as the exact area, membership and distance.
//!
//! The hole centre's material membership is exact for loops made of
//! `Line`/`Circle`/`Arc` edges (`face_inside`): the centre is in the material
//! when it is strictly inside the outer loop and strictly outside every inner
//! loop (a boundary point is not strictly inside), and the sampled polygon
//! decides only a loop whose edges cannot be projected to 2D lines, circles
//! and arcs (`Unsupported`, a tilted circular edge, ...). The hole-circle
//! fit's distance check uses the exact point-to-curve distance for the same
//! supported loops (`face_distance`); the chord-sampled polygon only
//! approximates that distance (it understates the clearance to a circle from
//! its centre and overstates the clearance from outside an inner circle). A
//! loop with an `Unsupported` edge, or a curve whose projection is not a
//! circle in the face plane, falls back to its sampled polygon edge distance
//! and membership, matching the area/centroid fallback. The exact
//! area/centroid can differ from the sampled polygon's value, which is the
//! intended change for the `HOLE FACE` centre.
//!
//! The area arithmetic itself is `hole.face_bounds`: a non-finite or zero area,
//! an inner area within `1e-9` of the outer area, or material area
//! `A_out − Σ A_in <= 1e-9` is refused. Topology is `hole.face_loops`; a
//! geometrically valid region that cannot hold the hole circle is
//! `hole.face_bounds` (see below).
//!
//! After the centroid is computed, [`FaceRegion::ensure_radius_fits`] requires
//! the whole hole circle to lie in the face region: the centroid must be
//! strictly inside the outer loop and strictly outside every inner loop (the
//! exact curve membership for `Line`/`Circle`/`Arc` loops, the sampled polygon
//! for a fallback loop), and its distance to every loop boundary must be at
//! least `radius - DISTANCE_EPSILON` away (the exact curve distance for
//! `Line`/`Circle`/`Arc` loops, the sampled polygon edge distance for a
//! fallback loop). Failure is always `hole.face_bounds`, before any kernel work
//! or transaction.

use super::*;
use cad_domain::BrepLoop;

#[path = "face_area.rs"]
pub(crate) mod face_area;

#[path = "face_distance.rs"]
pub(crate) mod face_distance;

#[path = "face_inside.rs"]
pub(crate) mod face_inside;

#[path = "face_intersect.rs"]
pub(crate) mod face_intersect;

/// Full circles are sampled into this many chords; arcs use a proportional
/// number of segments (at least one).
const CIRCLE_SEGMENTS: usize = 64;
/// A loop whose absolute area (exact for supported curves, shoelace for the
/// fallback) is at most this is degenerate.
const AREA_EPSILON: f64 = 1e-9;
/// Points within this distance of a ring edge count as touching the boundary
/// for the sampled topology tests (strict containment and segment intersection)
/// and for the exact topology tolerances (`face_inside`/`face_intersect`).
const TOPOLOGY_EPSILON: f64 = 1e-9;
/// The centroid/edge tolerance for the fit test (`distance >= radius - eps`).
const DISTANCE_EPSILON: f64 = 1e-9;

/// One planar face region in its own 2D plane frame: the area centroid, the
/// sampled boundary loops, which loop is the outer boundary and the clearance
/// from the centroid to every loop boundary for the radius fit.
pub(super) struct FaceRegion {
    loops: Vec<Vec<[f64; 2]>>,
    outer: usize,
    /// The distance from `center` to each loop boundary: the exact curve
    /// distance when the loop is exactly measurable, otherwise its sampled
    /// polygon edge distance (`face_distance::loop_clearance`).
    clearances: Vec<f64>,
    /// Whether `center` is strictly inside each loop's exact curve boundary
    /// (`face_inside::exact_point_strictly_inside_loop`); a loop without an
    /// exact membership falls back to its sampled polygon
    /// (`point_strictly_inside`).
    center_inside: Vec<bool>,
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn scale(vector: Point3, factor: f64) -> Point3 {
    Point3 {
        x: vector.x * factor,
        y: vector.y * factor,
        z: vector.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    crate::assembly::dot(a, b)
}

fn cross(a: Point3, b: Point3) -> Point3 {
    crate::assembly::cross(a, b)
}

/// Orthonormal frame `(u, v, normal)` of a plane, matching the tessellator's
/// `frame_from`: `u` is `preferred_x` projected into the plane (or a fallback
/// axis when it is parallel to the normal) and `v = normal × u`.
fn frame_from(axis: Point3, preferred_x: Point3) -> Option<(Point3, Point3, Point3)> {
    let z = crate::assembly::normalized(axis)?;
    let mut x = sub(preferred_x, scale(z, dot(preferred_x, z)));
    if dot(x, x).sqrt() < 1e-9 {
        let alt = if z.x.abs() < 0.9 {
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            }
        } else {
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
        };
        x = sub(alt, scale(z, dot(alt, z)));
    }
    let x = crate::assembly::normalized(x)?;
    let y = cross(z, x);
    Some((x, y, z))
}

/// Why an arc's endpoint angles cannot be turned into a proper sweep.
enum ArcAngleIssue {
    NonFinite,
    NotProper,
}

/// Endpoint angles and the positive counter-clockwise sweep of an arc in the
/// curve's own `(u, v)` frame (about the curve `normal`): the single rule
/// shared by chord sampling and the exact Green-theorem integrals.
///
/// `from` is the angle of `start`; `sweep` is the angle from `start` to `end`
/// in `(0, 2π)`, counter-clockwise about the frame normal.
fn arc_angles(
    center: Point3,
    u: Point3,
    v: Point3,
    start: Point3,
    end: Point3,
) -> Result<(f64, f64), ArcAngleIssue> {
    let angle = |point: Point3| {
        let d = sub(point, center);
        dot(d, v).atan2(dot(d, u))
    };
    let from = angle(start);
    let to = angle(end);
    if !from.is_finite() || !to.is_finite() {
        return Err(ArcAngleIssue::NonFinite);
    }
    let delta = to - from;
    let sweep = if delta > 0.0 {
        delta
    } else {
        delta + std::f64::consts::TAU
    };
    if !(sweep > 0.0 && sweep < std::f64::consts::TAU) {
        return Err(ArcAngleIssue::NotProper);
    }
    Ok((from, sweep))
}

/// Drop consecutive (and wrap-around) duplicate points from a ring.
fn dedupe_ring(points: &mut Vec<Point3>) {
    points.dedup_by(|a, b| {
        let d = sub(*a, *b);
        dot(d, d) <= 1e-18
    });
    while points.len() >= 2 {
        let d = sub(points[0], points[points.len() - 1]);
        if dot(d, d) <= 1e-18 {
            points.pop();
        } else {
            break;
        }
    }
}

/// Sample one boundary loop into its closed point cycle.
///
/// Returns `Ok(None)` when the loop yields no sample at all (empty, or only
/// unsupported curves — the old `hole.face_empty` case). An unsupported curve
/// mixed with supported geometry, a non-positive/non-finite radius, a
/// degenerate curve frame, an improper arc or a loop with fewer than three
/// distinct points is `hole.face_bounds`: the region cannot be bounded.
fn sample_loop(loop_: &BrepLoop) -> CadResult<Option<Vec<Point3>>> {
    let mut points = Vec::new();
    let mut unsupported = false;
    for curve in &loop_.edges {
        match curve {
            BrepCurve::Line { start, .. } => points.push(*start),
            BrepCurve::Circle {
                center,
                normal,
                u_dir,
                radius,
            } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has a circular boundary with a non-positive or \
                         non-finite radius",
                    ));
                }
                let Some((u, v, _)) = frame_from(*normal, *u_dir) else {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has a degenerate circular boundary frame",
                    ));
                };
                for index in 0..CIRCLE_SEGMENTS {
                    let turn = std::f64::consts::TAU * (index as f64) / (CIRCLE_SEGMENTS as f64);
                    points.push(add(
                        *center,
                        add(
                            scale(u, *radius * turn.cos()),
                            scale(v, *radius * turn.sin()),
                        ),
                    ));
                }
            }
            BrepCurve::Arc {
                center,
                normal,
                u_dir,
                radius,
                start,
                end,
            } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has an arc boundary with a non-positive or \
                         non-finite radius",
                    ));
                }
                let Some((u, v, _)) = frame_from(*normal, *u_dir) else {
                    return Err(invalid(
                        "hole.face_bounds",
                        "the selected face has a degenerate arc boundary frame",
                    ));
                };
                let (from, sweep) =
                    match arc_angles(*center, u, v, *start, *end) {
                        Ok(angles) => angles,
                        Err(ArcAngleIssue::NonFinite) => {
                            return Err(invalid(
                                "hole.face_bounds",
                                "the selected face has an arc boundary with a non-finite endpoint \
                             angle",
                            ))
                        }
                        Err(ArcAngleIssue::NotProper) => return Err(invalid(
                            "hole.face_bounds",
                            "the selected face has an arc boundary that does not sweep a proper \
                             part of one turn",
                        )),
                    };
                let segments = ((CIRCLE_SEGMENTS as f64) * sweep / std::f64::consts::TAU)
                    .ceil()
                    .max(1.0) as usize;
                points.push(*start);
                for index in 1..segments {
                    let turn = from + sweep * (index as f64) / (segments as f64);
                    points.push(add(
                        *center,
                        add(
                            scale(u, *radius * turn.cos()),
                            scale(v, *radius * turn.sin()),
                        ),
                    ));
                }
            }
            BrepCurve::Unsupported { .. } => unsupported = true,
        }
    }
    dedupe_ring(&mut points);
    if unsupported {
        if points.is_empty() {
            return Ok(None);
        }
        return Err(invalid(
            "hole.face_bounds",
            "the selected face has an unsupported boundary curve, so the hole region cannot \
             be bounded",
        ));
    }
    if points.is_empty() {
        return Ok(None);
    }
    if points.len() < 3 {
        return Err(invalid(
            "hole.face_bounds",
            "the selected face has a degenerate boundary loop with fewer than three distinct \
             points",
        ));
    }
    Ok(Some(points))
}

/// Signed polygon area and polygon centroid from the shoelace sums.
///
/// `None` for a non-finite or zero-area polygon.
fn polygon_area_centroid(ring: &[[f64; 2]]) -> Option<(f64, [f64; 2])> {
    let count = ring.len();
    if count < 3 {
        return None;
    }
    let mut twice_area = 0.0;
    let mut weighted_x = 0.0;
    let mut weighted_y = 0.0;
    for index in 0..count {
        let a = ring[index];
        let b = ring[(index + 1) % count];
        let cross = a[0] * b[1] - b[0] * a[1];
        twice_area += cross;
        weighted_x += (a[0] + b[0]) * cross;
        weighted_y += (a[1] + b[1]) * cross;
    }
    if !(twice_area.is_finite() && weighted_x.is_finite() && weighted_y.is_finite()) {
        return None;
    }
    let area = 0.5 * twice_area;
    if area.abs() <= AREA_EPSILON {
        return None;
    }
    let factor = 1.0 / (6.0 * area);
    Some((area, [weighted_x * factor, weighted_y * factor]))
}

/// Squared-free distance from `point` to the segment `start..end`.
fn point_to_segment(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length_squared = dx * dx + dy * dy;
    let parameter = if length_squared > 0.0 {
        (((point[0] - start[0]) * dx + (point[1] - start[1]) * dy) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = start[0] + parameter * dx;
    let y = start[1] + parameter * dy;
    ((point[0] - x).powi(2) + (point[1] - y).powi(2)).sqrt()
}

/// Even-odd point-in-polygon test in the face plane.
fn polygon_contains(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut previous = ring.len() - 1;
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[previous];
        let crosses = (a[1] > point[1]) != (b[1] > point[1])
            && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0];
        if crosses {
            inside = !inside;
        }
        previous = index;
    }
    inside
}

/// `true` only when `point` is inside `ring` and not within
/// `TOPOLOGY_EPSILON` of any edge (a boundary point is not strictly inside).
fn point_strictly_inside(point: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let count = ring.len();
    for index in 0..count {
        if point_to_segment(point, ring[index], ring[(index + 1) % count]) <= TOPOLOGY_EPSILON {
            return false;
        }
    }
    polygon_contains(point, ring)
}

/// Twice the signed area of the triangle `(a, b, c)`.
fn orient(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Closed-segment intersection: proper crossings, endpoint touches, collinear
/// overlaps and near-touches within `TOPOLOGY_EPSILON` all count as
/// intersecting (the topology test is conservative and rejects them).
fn segments_intersect(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    if a[0].max(b[0]) + TOPOLOGY_EPSILON < c[0].min(d[0])
        || c[0].max(d[0]) + TOPOLOGY_EPSILON < a[0].min(b[0])
        || a[1].max(b[1]) + TOPOLOGY_EPSILON < c[1].min(d[1])
        || c[1].max(d[1]) + TOPOLOGY_EPSILON < a[1].min(b[1])
    {
        return false;
    }
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    let straddles = |p: f64, q: f64| (p > 0.0 && q < 0.0) || (p < 0.0 && q > 0.0);
    if straddles(o1, o2) && straddles(o3, o4) {
        return true;
    }
    point_to_segment(c, a, b) <= TOPOLOGY_EPSILON
        || point_to_segment(d, a, b) <= TOPOLOGY_EPSILON
        || point_to_segment(a, c, d) <= TOPOLOGY_EPSILON
        || point_to_segment(b, c, d) <= TOPOLOGY_EPSILON
}

/// `true` when two adjacent edges sharing `shared` (the edges `shared..first`
/// and `shared..second`) overlap or fold back instead of meeting only at the
/// shared vertex. For distinct edges this holds exactly when one of the two
/// non-shared endpoints lies on the other edge (within `TOPOLOGY_EPSILON`):
/// a collinear overlap in either direction, or a fold-back over the previous
/// edge. A straight continuation (the two other endpoints on opposite sides of
/// `shared`) does not count.
fn adjacent_edges_overlap(shared: [f64; 2], first: [f64; 2], second: [f64; 2]) -> bool {
    point_to_segment(second, shared, first) <= TOPOLOGY_EPSILON
        || point_to_segment(first, shared, second) <= TOPOLOGY_EPSILON
}

/// Whether `ring` is a simple polygon: its edges meet only at consecutive
/// shared vertices.
///
/// Non-adjacent edges may not intersect (the closed-segment test counts proper
/// crossings, endpoint touches, T-junctions, collinear overlaps and
/// near-touches within `TOPOLOGY_EPSILON`), and adjacent edges may only meet at
/// the shared vertex (no collinear overlap or fold-back). A repeated vertex
/// makes edges from different positions of the cycle meet, so it is refused
/// too.
fn ring_is_simple(ring: &[[f64; 2]]) -> bool {
    let count = ring.len();
    if count < 3 {
        return false;
    }
    for first in 0..count {
        let a = ring[first];
        let b = ring[(first + 1) % count];
        for second in (first + 1)..count {
            let c = ring[second];
            let d = ring[(second + 1) % count];
            if second == first + 1 {
                // Consecutive edges (a, b) and (b, d) share only `b`.
                if adjacent_edges_overlap(b, a, d) {
                    return false;
                }
            } else if first == 0 && second == count - 1 {
                // The closing edge (c, a) and the first edge (a, b) share `a`.
                if adjacent_edges_overlap(a, b, c) {
                    return false;
                }
            } else if segments_intersect(a, b, c, d) {
                return false;
            }
        }
    }
    true
}

/// Whether any edge of `first` intersects any edge of `second`.
fn rings_intersect(first: &[[f64; 2]], second: &[[f64; 2]]) -> bool {
    for index in 0..first.len() {
        let a = first[index];
        let b = first[(index + 1) % first.len()];
        for other in 0..second.len() {
            if segments_intersect(a, b, second[other], second[(other + 1) % second.len()]) {
                return true;
            }
        }
    }
    false
}

/// The stable topology refusal for `HOLE FACE`.
fn face_loops_refusal(reason: &str) -> CadError {
    invalid(
        "hole.face_loops",
        format!("the face rings are not one outer loop with holes: {reason}"),
    )
}

/// Validate that every ring is simple, before the cross-ring topology test.
///
/// A ring of `Line`/`Circle`/`Arc` edges is judged on its true curves
/// (`face_intersect::exact_ring_self_intersects`): `Some(true)` is refused,
/// `Some(false)` skips the sampled `ring_is_simple` check (sampling a curve
/// loop can only add false positives), and `None` (a ring without an exact 2D
/// description) keeps the sampled check. The degenerate-ring area check and
/// the sample degeneracy checks in `sample_loop` are separate and still run
/// before this function.
///
/// The reason names an outer self-intersection only for the sole ring or for
/// the ring that strictly contains every vertex of every other ring; any other
/// offending ring is reported as an inner loop. The messages are unchanged.
fn validate_ring_simplicity(
    loops: &[Vec<[f64; 2]>],
    sampled_loops: &[&BrepLoop],
    frame: face_distance::FaceFrame,
) -> CadResult<()> {
    for (index, ring) in loops.iter().enumerate() {
        let exact = face_intersect::exact_ring_self_intersects(sampled_loops[index], &frame);
        let nonsimple = match exact {
            Some(value) => value,
            None => !ring_is_simple(ring),
        };
        if !nonsimple {
            continue;
        }
        let is_outer = loops.len() == 1
            || loops.iter().enumerate().all(|(other, other_ring)| {
                other == index
                    || other_ring
                        .iter()
                        .all(|vertex| point_strictly_inside(*vertex, ring))
            });
        let reason = if is_outer {
            "the outer loop self-intersects"
        } else {
            "an inner loop self-intersects"
        };
        return Err(face_loops_refusal(reason));
    }
    Ok(())
}

/// Whether `point` is strictly inside the ring `index`: the exact membership
/// of the ring's true curves (`face_inside`) when it has an exact 2D
/// description, otherwise the sampled polygon's `point_strictly_inside`.
fn vertex_strictly_inside_ring(
    point: [f64; 2],
    loops: &[Vec<[f64; 2]>],
    sampled_loops: &[&BrepLoop],
    index: usize,
    frame: face_distance::FaceFrame,
) -> bool {
    face_inside::exact_point_strictly_inside_loop(sampled_loops[index], frame, point)
        .unwrap_or_else(|| point_strictly_inside(point, &loops[index]))
}

/// Whether any true curve edge of ring `first` intersects any true curve edge
/// of ring `second`: `face_intersect::exact_rings_intersect` when both loops
/// have an exact 2D description, otherwise the sampled `rings_intersect`.
fn rings_intersect_exact(
    first: usize,
    second: usize,
    loops: &[Vec<[f64; 2]>],
    sampled_loops: &[&BrepLoop],
    frame: face_distance::FaceFrame,
) -> bool {
    face_intersect::exact_rings_intersect(sampled_loops[first], sampled_loops[second], frame)
        .unwrap_or_else(|| rings_intersect(&loops[first], &loops[second]))
}

/// Classify the outer ring by strict containment and validate every inner ring.
///
/// The caller has already validated that every ring is simple.
/// A single ring is its own outer boundary. With several rings exactly one
/// must strictly contain every **sampled vertex** of every other ring, tested
/// against the candidate ring's true curves when supported (`face_inside`) and
/// the sampled polygon otherwise; every inner ring must have all vertices
/// strictly inside the outer ring, must not intersect any outer edge, and
/// inner rings must be pairwise edge-disjoint on the true curves
/// (`face_intersect`, sampled `rings_intersect` fallback) and non-nested (a
/// vertex of one sampled ring inside the other ring's true curves, same
/// exact-or-sampled vertex test). Any violation is `hole.face_loops` with a
/// reason.
fn classify_outer_loop(
    loops: &[Vec<[f64; 2]>],
    sampled_loops: &[&BrepLoop],
    frame: face_distance::FaceFrame,
) -> CadResult<usize> {
    if loops.len() == 1 {
        return Ok(0);
    }
    let mut candidates = Vec::new();
    for candidate in 0..loops.len() {
        let contains_all = loops.iter().enumerate().all(|(other, ring)| {
            other == candidate
                || ring.iter().all(|vertex| {
                    vertex_strictly_inside_ring(*vertex, loops, sampled_loops, candidate, frame)
                })
        });
        if contains_all {
            candidates.push(candidate);
        }
    }
    let outer = match candidates.as_slice() {
        [only] => *only,
        [] => return Err(face_loops_refusal("no ring contains the others")),
        _ => return Err(face_loops_refusal("more than one ring contains the others")),
    };
    for inner in 0..loops.len() {
        if inner == outer {
            continue;
        }
        if !loops[inner]
            .iter()
            .all(|vertex| vertex_strictly_inside_ring(*vertex, loops, sampled_loops, outer, frame))
        {
            return Err(face_loops_refusal(
                "an inner loop is not strictly inside the outer loop",
            ));
        }
        if rings_intersect_exact(inner, outer, loops, sampled_loops, frame) {
            return Err(face_loops_refusal("an inner loop crosses the outer loop"));
        }
        for other in (inner + 1)..loops.len() {
            if other == outer {
                continue;
            }
            if rings_intersect_exact(inner, other, loops, sampled_loops, frame) {
                return Err(face_loops_refusal("inner loops overlap"));
            }
            let nested = loops[other].iter().any(|vertex| {
                vertex_strictly_inside_ring(*vertex, loops, sampled_loops, inner, frame)
            }) || loops[inner].iter().any(|vertex| {
                vertex_strictly_inside_ring(*vertex, loops, sampled_loops, other, frame)
            });
            if nested {
                return Err(face_loops_refusal(
                    "an inner loop is nested inside another inner loop",
                ));
            }
        }
    }
    Ok(outer)
}

impl FaceRegion {
    /// Sample `face` with its placement, project its loops into the face plane
    /// and compute the area centroid of the region.
    ///
    /// `outward` is the world unit outward normal already fixed by the caller
    /// (placement-mapped surface normal, negated when the face is reversed).
    /// Returns the world-space centroid and the region used by the later
    /// radius fit. A face with no boundary points is `hole.face_empty`; every
    /// degenerate, unsupported-mixed or non-finite boundary (and every area
    /// arithmetic failure) is `hole.face_bounds`; a self-intersecting ring or a
    /// ring topology that is not exactly one outer loop whose vertices strictly
    /// contain pairwise disjoint, non-nested inner loops is `hole.face_loops`.
    pub(super) fn from_face(
        face: &BrepFace,
        placement: BrepPlacement,
        outward: Point3,
    ) -> CadResult<(Point3, FaceRegion)> {
        let mut rings_world = Vec::new();
        let mut sampled_loops: Vec<&BrepLoop> = Vec::new();
        for loop_ in &face.loops {
            let Some(points) = sample_loop(loop_)? else {
                continue;
            };
            let world: Vec<Point3> = points
                .into_iter()
                .map(|point| placement.apply(point))
                .collect();
            if world
                .iter()
                .any(|point| !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()))
            {
                return Err(invalid(
                    "hole.face_bounds",
                    "the selected face has a non-finite boundary point",
                ));
            }
            rings_world.push(world);
            sampled_loops.push(loop_);
        }
        if rings_world.is_empty() {
            return Err(invalid(
                "hole.face_empty",
                "the selected face has no boundary points to place the hole on",
            ));
        }
        let Some((u, v, _)) = frame_from(
            outward,
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        ) else {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face plane frame is degenerate",
            ));
        };
        let origin = rings_world[0][0];
        let loops: Vec<Vec<[f64; 2]>> = rings_world
            .iter()
            .map(|ring| {
                ring.iter()
                    .map(|point| {
                        let d = sub(*point, origin);
                        [dot(d, u), dot(d, v)]
                    })
                    .collect()
            })
            .collect();
        let frame = face_distance::FaceFrame {
            placement,
            origin,
            u,
            v,
            normal: outward,
        };
        let mut areas = Vec::with_capacity(loops.len());
        let mut centroids = Vec::with_capacity(loops.len());
        for (index, ring) in loops.iter().enumerate() {
            let Some((area, centroid)) = face_area::loop_area_centroid(
                sampled_loops[index],
                placement,
                origin,
                u,
                v,
                outward,
                ring,
            ) else {
                return Err(invalid(
                    "hole.face_bounds",
                    "the selected face has a degenerate boundary loop with no finite area",
                ));
            };
            areas.push(area);
            centroids.push(centroid);
        }
        validate_ring_simplicity(&loops, &sampled_loops, frame)?;
        let outer = classify_outer_loop(&loops, &sampled_loops, frame)?;
        let outer_area = areas[outer];
        if outer_area <= AREA_EPSILON {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary encloses no finite area",
            ));
        }
        let mut total = outer_area;
        let mut weighted = [
            outer_area * centroids[outer][0],
            outer_area * centroids[outer][1],
        ];
        for (index, area) in areas.iter().enumerate() {
            if index == outer {
                continue;
            }
            if *area >= outer_area - AREA_EPSILON {
                return Err(invalid(
                    "hole.face_bounds",
                    "the selected face boundary encloses no finite area",
                ));
            }
            total -= *area;
            weighted[0] -= *area * centroids[index][0];
            weighted[1] -= *area * centroids[index][1];
        }
        if !(total.is_finite() && total > AREA_EPSILON) {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary encloses no finite area",
            ));
        }
        let center = [weighted[0] / total, weighted[1] / total];
        if !(center[0].is_finite() && center[1].is_finite()) {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary has no finite area centroid",
            ));
        }
        let world = add(origin, add(scale(u, center[0]), scale(v, center[1])));
        if !(world.x.is_finite() && world.y.is_finite() && world.z.is_finite()) {
            return Err(invalid(
                "hole.face_bounds",
                "the selected face boundary has no finite area centroid",
            ));
        }
        let clearances: Vec<f64> = sampled_loops
            .iter()
            .enumerate()
            .map(|(index, loop_)| {
                face_distance::loop_clearance(loop_, frame, center, &loops[index])
            })
            .collect();
        let center_inside: Vec<bool> = sampled_loops
            .iter()
            .enumerate()
            .map(|(index, loop_)| {
                face_inside::exact_point_strictly_inside_loop(loop_, frame, center)
                    .unwrap_or_else(|| point_strictly_inside(center, &loops[index]))
            })
            .collect();
        Ok((
            world,
            FaceRegion {
                loops,
                outer,
                clearances,
                center_inside,
            },
        ))
    }

    /// Require the hole circle (`radius` in world units) to lie inside the face
    /// region: the centroid is in the material (strictly inside the outer loop
    /// and strictly outside every inner loop; the exact curve membership for
    /// `Line`/`Circle`/`Arc` loops, the sampled polygon fallback otherwise),
    /// and its distance to every loop boundary is at least
    /// `radius - DISTANCE_EPSILON`. The distance is the exact point-to-curve
    /// distance for a loop of `Line`/`Circle`/`Arc` edges and the sampled
    /// polygon edge distance for a fallback loop.
    pub(super) fn ensure_radius_fits(&self, radius: f64) -> CadResult<()> {
        if !(radius.is_finite() && radius > 0.0) {
            return Err(invalid(
                "hole.face_bounds",
                format!("the hole radius must be finite and positive, got {radius}"),
            ));
        }
        let refusal = || {
            invalid(
                "hole.face_bounds",
                format!("the hole (radius {radius:.2}) does not fit inside the face boundary"),
            )
        };
        if !self.center_inside[self.outer] {
            return Err(refusal());
        }
        for index in 0..self.loops.len() {
            if index != self.outer && self.center_inside[index] {
                return Err(refusal());
            }
        }
        let clearance = radius - DISTANCE_EPSILON;
        for distance in &self.clearances {
            if !distance.is_finite() || *distance < clearance {
                return Err(refusal());
            }
        }
        Ok(())
    }
}
