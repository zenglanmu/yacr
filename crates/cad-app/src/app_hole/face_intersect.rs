//! Exact cross-ring intersection for `HOLE FACE` ring topology.
//!
//! The cross-ring topology tests used to compare the sampled polygon edges of
//! two rings. Sampling a full circle into 64 chords understates its boundary by
//! the sagitta `r·(1 − cos(π/64))`: an inner circle that lies inside the thin
//! sliver between an outer circle and its inscribed 64-gon can therefore touch
//! the sampled outer polygon although the true curves are `0.005` apart.
//! [`exact_rings_intersect`] answers the same question on the true curves for
//! loops made of `Line`/`Circle`/`Arc` edges.
//!
//! Every edge is projected into the same 2D face frame the sampler, the exact
//! area/centroid (`face_area`), the exact membership (`face_inside`) and the
//! exact boundary distance (`face_distance`) use:
//!
//! * `Line { start, end }` → the two 2D endpoints;
//! * `Circle { center, normal, radius, .. }` → the 2D centre and the scaled
//!   radius (`radius × placement.scale`); the mapped normal must be aligned
//!   with the face normal (otherwise the projection is not a circle);
//! * `Arc { center, normal, u_dir, radius, start, end }` → the 2D centre,
//!   radius, start angle and the signed sweep in the 2D traversal direction,
//!   built from [`super::arc_angles`] and
//!   [`super::face_area::curve_direction_sign`] exactly like `face_inside`,
//!   `face_area` and `face_distance`.
//!
//! Edge pair rules (all distances and parameters are measured with the
//! absolute tolerance [`INTERSECT_EPSILON`] = `1e-9`; an angular span compares
//! with the equivalent `1e-9 / radius` radians, and a segment parameter with
//! `1e-9 / length`):
//!
//! * **Line–Line**: the closed segments intersect when they cross properly
//!   (parameters within `[0, 1]` expanded by the tolerance), when they are
//!   collinear and their projected intervals overlap, or when an endpoint lies
//!   on the other segment (endpoint touch, T-junction).
//! * **Line–Circle/Arc**: the distance from the circle centre to the line is
//!   compared with the radius (within tolerance); the two foot-relative
//!   parameters `t = t0 ± sqrt(r² − d²)/length` are kept when they fall in the
//!   segment `[0, 1]`. A tangent line (`d ≈ r`) yields the single tangent
//!   point. For an arc the candidate point must also lie in the arc's closed
//!   angular span (or within tolerance of an endpoint).
//! * **Circle/Arc–Circle/Arc**: with centres `d` apart, `d > r1 + r2 + ε` or
//!   `d < |r1 − r2| − ε` is empty (separate or nested); `d ≈ 0` with equal
//!   radii is the same circle (a full circle overlaps anything on it, two arcs
//!   overlap when either arc has an endpoint in the other's closed span) and
//!   `d ≈ 0` with different radii is empty; otherwise the standard two-point
//!   formula applies, each point filtered by the arcs' closed spans. A
//!   near-tangent circle pair (within the tolerance of external or internal
//!   tangency) counts as intersecting when the tangency point lies in both
//!   spans.
//! * **Endpoint cover**: besides the analytic solutions, for each pair the two
//!   endpoints of a `Line` or `Arc` (a full circle has none) are tested against
//!   the other curve as "distance ≤ ε and, for an arc, in its closed span or
//!   within ε of an endpoint". This makes endpoint touches and T-junctions
//!   robust regardless of the analytic branch's rounding.
//!
//! Any edge pair intersecting is `Some(true)`; if every pair is disjoint the
//! result is `Some(false)`. A loop that is empty, or contains an edge without an
//! exact 2D line/circle/arc description (`Unsupported`, a mapped circular
//! normal not aligned with the face normal, a degenerate frame/radius/arc, a
//! non-finite coordinate), has no exact answer: the helper returns `None` and
//! the caller falls back to the sampled polygon `rings_intersect`.
//!
//! [`exact_ring_self_intersects`] applies the same edge-pair predicates to one
//! loop on its true curves. A ring of `Line`/`Circle`/`Arc` edges is simple
//! when no two non-adjacent edges intersect (the same closed-curve predicate:
//! crossings, endpoint touches, T-junctions, collinear overlaps, tangency and
//! coincident circle arcs) and two adjacent edges meet only at their shared
//! endpoint(s). Adjacent-edge contacts are decided point by point against the
//! true curves: any intersection point farther than `INTERSECT_EPSILON` from
//! every common endpoint of the pair is a self-intersection (a second
//! line–arc crossing, two arcs meeting again away from the shared vertex, or
//! collinear overlap/fold-back). A single-edge full circle or proper arc is
//! simple; `arc_angles` always yields a sweep in `(0, 2π)` and rejects a
//! full-turn arc as `NotProper`, so `edge_to_2d` never produces a sweep above
//! `2π` and the oversized-sweep branch is defensive. The same `None` rule
//! applies when any edge has no exact 2D description.

use cad_domain::{BrepCurve, BrepLoop};

use super::face_area::curve_direction_sign;
use super::face_distance::{map_point, map_radius, FaceFrame};
use super::{arc_angles, frame_from, point_to_segment};

/// Distance tolerance of the exact intersection predicates: points, a point and
/// a curve, or two curves closer than this count as intersecting (the same
/// `1e-9` the sampled topology test uses for near-touches).
const INTERSECT_EPSILON: f64 = 1e-9;

fn finite2(point: [f64; 2]) -> bool {
    point[0].is_finite() && point[1].is_finite()
}

/// One loop edge in the 2D face frame. `face_inside` reuses this description
/// so both predicates share one projection and arc-sweep convention.
pub(crate) enum Edge2d {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    FullCircle {
        center: [f64; 2],
        radius: f64,
    },
    Arc {
        center: [f64; 2],
        radius: f64,
        /// 2D angle of the arc start point about `center`.
        start_angle: f64,
        /// `+1` for counter-clockwise 2D traversal, `−1` clockwise.
        direction: f64,
        /// Positive sweep in `(0, 2π)`.
        sweep: f64,
        start: [f64; 2],
        end: [f64; 2],
    },
}

/// Project one loop edge into the 2D face frame, sharing the exact-area and
/// exact-distance conventions. `None` when the edge has no exact 2D line,
/// circle or arc description in this face (`Unsupported`, a mapped normal not
/// aligned with the face normal, a degenerate frame/radius/arc, non-finite
/// coordinates).
pub(crate) fn edge_to_2d(curve: &BrepCurve, frame: FaceFrame) -> Option<Edge2d> {
    match curve {
        BrepCurve::Line { start, end } => {
            let start = map_point(*start, frame);
            let end = map_point(*end, frame);
            if !finite2(start) || !finite2(end) {
                return None;
            }
            Some(Edge2d::Line { start, end })
        }
        BrepCurve::Circle {
            center,
            normal,
            radius,
            ..
        } => {
            let radius_2d = map_radius(*radius, frame)?;
            // The projected point set is a circle only when the curve plane
            // matches the face plane; otherwise fall back (same rule as the
            // exact area integral and the exact distance).
            curve_direction_sign(*normal, frame.placement, frame.normal)?;
            let center_2d = map_point(*center, frame);
            if !finite2(center_2d) {
                return None;
            }
            Some(Edge2d::FullCircle {
                center: center_2d,
                radius: radius_2d,
            })
        }
        BrepCurve::Arc {
            center,
            normal,
            u_dir,
            radius,
            start,
            end,
        } => {
            let radius_2d = map_radius(*radius, frame)?;
            let (u_c, v_c, _) = frame_from(*normal, *u_dir)?;
            // Same sweep rule as chord sampling, the exact area integral and
            // the exact distance.
            let Ok((_from, sweep)) = arc_angles(*center, u_c, v_c, *start, *end) else {
                return None;
            };
            let sign = curve_direction_sign(*normal, frame.placement, frame.normal)?;
            let center_2d = map_point(*center, frame);
            let start_2d = map_point(*start, frame);
            let end_2d = map_point(*end, frame);
            if !finite2(center_2d) || !finite2(start_2d) || !finite2(end_2d) {
                return None;
            }
            let theta0 = (start_2d[1] - center_2d[1]).atan2(start_2d[0] - center_2d[0]);
            if !theta0.is_finite() {
                return None;
            }
            Some(Edge2d::Arc {
                center: center_2d,
                radius: radius_2d,
                start_angle: theta0,
                direction: sign,
                sweep,
                start: start_2d,
                end: end_2d,
            })
        }
        BrepCurve::Unsupported { .. } => None,
    }
}

fn point_distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn on_line_segment(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> bool {
    point_to_segment(point, start, end) <= INTERSECT_EPSILON
}

fn on_circle(point: [f64; 2], center: [f64; 2], radius: f64) -> bool {
    (point_distance(point, center) - radius).abs() <= INTERSECT_EPSILON
}

/// Whether `theta` lies in the closed angular span `[start_angle, start_angle +
/// sweep]` traversed in `direction`, with `angle_eps` tolerance at both ends
/// (a point just before the start or just past the end still counts).
fn angle_in_arc_span(
    start_angle: f64,
    direction: f64,
    sweep: f64,
    theta: f64,
    angle_eps: f64,
) -> bool {
    let (travel, behind) = if direction >= 0.0 {
        let travel = (theta - start_angle).rem_euclid(std::f64::consts::TAU);
        (travel, std::f64::consts::TAU - travel)
    } else {
        let travel = (start_angle - theta).rem_euclid(std::f64::consts::TAU);
        (travel, std::f64::consts::TAU - travel)
    };
    if !travel.is_finite() {
        return false;
    }
    travel <= sweep + angle_eps || behind <= angle_eps
}

/// Whether `point` lies in the angular span (or within ε of an endpoint) of a
/// full circle or an arc; a `Line` has no span. Does not check the radius.
fn point_in_arc_span(point: [f64; 2], edge: &Edge2d) -> bool {
    match edge {
        Edge2d::FullCircle { .. } => true,
        Edge2d::Arc {
            center,
            radius,
            start_angle,
            direction,
            sweep,
            start,
            end,
        } => {
            if point_distance(point, *start) <= INTERSECT_EPSILON
                || point_distance(point, *end) <= INTERSECT_EPSILON
            {
                return true;
            }
            let angle_eps = INTERSECT_EPSILON / (*radius).max(INTERSECT_EPSILON);
            let theta = (point[1] - center[1]).atan2(point[0] - center[0]);
            theta.is_finite()
                && angle_in_arc_span(*start_angle, *direction, *sweep, theta, angle_eps)
        }
        Edge2d::Line { .. } => false,
    }
}

/// Whether `point` lies on a full circle or an arc: within ε of the radius and
/// in the arc's closed span (or within ε of an arc endpoint).
fn point_on_circle_edge(point: [f64; 2], edge: &Edge2d) -> bool {
    match edge {
        Edge2d::FullCircle { center, radius } => on_circle(point, *center, *radius),
        Edge2d::Arc {
            center,
            radius,
            start,
            end,
            ..
        } => {
            if point_distance(point, *start) <= INTERSECT_EPSILON
                || point_distance(point, *end) <= INTERSECT_EPSILON
            {
                return true;
            }
            on_circle(point, *center, *radius) && point_in_arc_span(point, edge)
        }
        Edge2d::Line { .. } => false,
    }
}

fn point_on_edge(point: [f64; 2], edge: &Edge2d) -> bool {
    match edge {
        Edge2d::Line { start, end } => on_line_segment(point, *start, *end),
        Edge2d::FullCircle { .. } | Edge2d::Arc { .. } => point_on_circle_edge(point, edge),
    }
}

/// The two endpoints of a `Line` or `Arc`; a full circle has none.
fn edge_endpoints(edge: &Edge2d) -> Option<([f64; 2], [f64; 2])> {
    match edge {
        Edge2d::Line { start, end } | Edge2d::Arc { start, end, .. } => Some((*start, *end)),
        Edge2d::FullCircle { .. } => None,
    }
}

fn edge_endpoint_on_curve(first: &Edge2d, second: &Edge2d) -> bool {
    let Some((start, end)) = edge_endpoints(first) else {
        return false;
    };
    point_on_edge(start, second) || point_on_edge(end, second)
}

fn circular_parts(edge: &Edge2d) -> Option<([f64; 2], f64)> {
    match edge {
        Edge2d::FullCircle { center, radius } | Edge2d::Arc { center, radius, .. } => {
            Some((*center, *radius))
        }
        Edge2d::Line { .. } => None,
    }
}

fn arc_endpoints(edge: &Edge2d) -> Option<([f64; 2], [f64; 2])> {
    match edge {
        Edge2d::Arc { start, end, .. } => Some((*start, *end)),
        _ => None,
    }
}

/// Closed-segment intersection of two straight lines: proper crossings,
/// endpoint touches, T-junctions, collinear overlaps and near-touches within
/// `INTERSECT_EPSILON` all count.
fn segments_intersect_exact(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let r_len = (r[0] * r[0] + r[1] * r[1]).sqrt();
    let s_len = (s[0] * s[0] + s[1] * s[1]).sqrt();
    if r_len <= INTERSECT_EPSILON {
        return on_line_segment(a, c, d);
    }
    if s_len <= INTERSECT_EPSILON {
        return on_line_segment(c, a, b);
    }
    let ca = [c[0] - a[0], c[1] - a[1]];
    let det = r[0] * s[1] - r[1] * s[0];
    let scale = r_len * s_len;
    if det.abs() > INTERSECT_EPSILON * scale {
        let t = (ca[0] * s[1] - ca[1] * s[0]) / det;
        let u = (ca[0] * r[1] - ca[1] * r[0]) / det;
        let t_tol = INTERSECT_EPSILON / r_len;
        let u_tol = INTERSECT_EPSILON / s_len;
        return (-t_tol..=1.0 + t_tol).contains(&t) && (-u_tol..=1.0 + u_tol).contains(&u);
    }
    // Parallel: collinear when c and d both stay within ε of the line a..b;
    // overlap when the projected intervals share a point within ε.
    let db = [d[0] - a[0], d[1] - a[1]];
    let perp_c = (ca[0] * r[1] - ca[1] * r[0]).abs() / r_len;
    let perp_d = (db[0] * r[1] - db[1] * r[0]).abs() / r_len;
    if perp_c > INTERSECT_EPSILON || perp_d > INTERSECT_EPSILON {
        return false;
    }
    let t_c = (ca[0] * r[0] + ca[1] * r[1]) / r_len;
    let t_d = (db[0] * r[0] + db[1] * r[1]) / r_len;
    let low = t_c.min(t_d).max(0.0);
    let high = t_c.max(t_d).min(r_len);
    low <= high + INTERSECT_EPSILON
}

/// Intersection of the closed line segment `start..end` with a full circle or
/// an arc.
fn line_circle_intersects(start: [f64; 2], end: [f64; 2], edge: &Edge2d) -> bool {
    let Some((center, radius)) = circular_parts(edge) else {
        return false;
    };
    let direction = [end[0] - start[0], end[1] - start[1]];
    let length_squared = direction[0] * direction[0] + direction[1] * direction[1];
    if length_squared <= INTERSECT_EPSILON * INTERSECT_EPSILON {
        return point_on_circle_edge(start, edge);
    }
    let length = length_squared.sqrt();
    let offset = [center[0] - start[0], center[1] - start[1]];
    let foot = (offset[0] * direction[0] + offset[1] * direction[1]) / length_squared;
    let distance = (offset[0] * direction[1] - offset[1] * direction[0]).abs() / length;
    if distance > radius + INTERSECT_EPSILON {
        return false;
    }
    let half = (radius * radius - distance * distance).max(0.0).sqrt();
    let parameter_tolerance = INTERSECT_EPSILON / length;
    for sign in [-1.0, 1.0] {
        let t = foot + sign * half / length;
        if !(-parameter_tolerance..=1.0 + parameter_tolerance).contains(&t) {
            continue;
        }
        let point = [start[0] + t * direction[0], start[1] + t * direction[1]];
        if point_on_circle_edge(point, edge) {
            return true;
        }
    }
    false
}

/// `true` when two arcs on the same circle share at least one angle: one arc's
/// endpoint lies in the other's closed span (which covers containment and
/// partial overlap); a full circle overlaps any non-empty arc.
fn coincident_circle_overlap(first: &Edge2d, second: &Edge2d) -> bool {
    if matches!(first, Edge2d::FullCircle { .. }) || matches!(second, Edge2d::FullCircle { .. }) {
        return true;
    }
    let (Some((first_start, first_end)), Some((second_start, second_end))) =
        (arc_endpoints(first), arc_endpoints(second))
    else {
        return false;
    };
    point_in_arc_span(first_start, second)
        || point_in_arc_span(first_end, second)
        || point_in_arc_span(second_start, first)
        || point_in_arc_span(second_end, first)
}

/// Intersection of two full circles or arcs.
fn circle_circle_intersects(first: &Edge2d, second: &Edge2d) -> bool {
    let (Some((center_a, radius_a)), Some((center_b, radius_b))) =
        (circular_parts(first), circular_parts(second))
    else {
        return false;
    };
    let delta = [center_b[0] - center_a[0], center_b[1] - center_a[1]];
    let distance = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
    if distance > radius_a + radius_b + INTERSECT_EPSILON {
        return false;
    }
    if distance < (radius_a - radius_b).abs() - INTERSECT_EPSILON {
        return false;
    }
    if distance <= INTERSECT_EPSILON {
        if (radius_a - radius_b).abs() > INTERSECT_EPSILON {
            return false;
        }
        return coincident_circle_overlap(first, second);
    }
    let along =
        (radius_a * radius_a - radius_b * radius_b + distance * distance) / (2.0 * distance);
    let height_squared = radius_a * radius_a - along * along;
    let unit = [delta[0] / distance, delta[1] / distance];
    let base = [center_a[0] + along * unit[0], center_a[1] + along * unit[1]];
    if height_squared <= 0.0 {
        // Within `INTERSECT_EPSILON` of an external or internal tangency (the
        // separation checks above passed): the tangency point counts when it
        // lies in both angular spans (always true for a full circle).
        return point_in_arc_span(base, first) && point_in_arc_span(base, second);
    }
    let height = height_squared.sqrt();
    let offset = [-unit[1] * height, unit[0] * height];
    [
        [base[0] + offset[0], base[1] + offset[1]],
        [base[0] - offset[0], base[1] - offset[1]],
    ]
    .iter()
    .any(|point| point_on_circle_edge(*point, first) && point_on_circle_edge(*point, second))
}

/// Analytic intersection of one pair of edges (without the endpoint cover).
fn analytic_intersects(first: &Edge2d, second: &Edge2d) -> bool {
    match (first, second) {
        (
            Edge2d::Line {
                start: first_start,
                end: first_end,
            },
            Edge2d::Line {
                start: second_start,
                end: second_end,
            },
        ) => segments_intersect_exact(*first_start, *first_end, *second_start, *second_end),
        (Edge2d::Line { start, end }, second) => line_circle_intersects(*start, *end, second),
        (first, Edge2d::Line { start, end }) => line_circle_intersects(*start, *end, first),
        (first, second) => circle_circle_intersects(first, second),
    }
}

/// Whether one pair of edges intersects: the analytic solution or an endpoint
/// of a `Line`/`Arc` lying on the other curve (endpoint touch, T-junction).
fn edges_intersect(first: &Edge2d, second: &Edge2d) -> bool {
    analytic_intersects(first, second)
        || edge_endpoint_on_curve(first, second)
        || edge_endpoint_on_curve(second, first)
}

/// Whether any edge of the true curve `first` intersects any edge of the true
/// curve `second` in the face frame.
///
/// `Some(true)` when at least one pair of edges intersects (proper crossing,
/// endpoint touch, T-junction, collinear overlap, internal/external tangency or
/// coincident circle arcs), `Some(false)` when every pair is disjoint, and
/// `None` when either loop is empty or any edge has no exact 2D line/circle/arc
/// description (the caller then falls back to the sampled polygon
/// `rings_intersect`).
pub(crate) fn exact_rings_intersect(
    first: &BrepLoop,
    second: &BrepLoop,
    frame: FaceFrame,
) -> Option<bool> {
    if first.edges.is_empty() || second.edges.is_empty() {
        return None;
    }
    let mut first_shapes = Vec::with_capacity(first.edges.len());
    for curve in &first.edges {
        first_shapes.push(edge_to_2d(curve, frame)?);
    }
    let mut second_shapes = Vec::with_capacity(second.edges.len());
    for curve in &second.edges {
        second_shapes.push(edge_to_2d(curve, frame)?);
    }
    for first_shape in &first_shapes {
        for second_shape in &second_shapes {
            if edges_intersect(first_shape, second_shape) {
                return Some(true);
            }
        }
    }
    Some(false)
}

/// Push `point` unless a point within `INTERSECT_EPSILON` is already present.
fn push_unique(points: &mut Vec<[f64; 2]>, point: [f64; 2]) {
    if points
        .iter()
        .all(|existing| point_distance(*existing, point) > INTERSECT_EPSILON)
    {
        points.push(point);
    }
}

/// Intersection points of two closed segments: a proper crossing, a shared
/// endpoint, a degenerate segment's point on the other segment, or both
/// endpoints of a collinear overlap's interval.
fn segment_segment_points(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Vec<[f64; 2]> {
    let mut points = Vec::new();
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [d[0] - c[0], d[1] - c[1]];
    let r_len = (r[0] * r[0] + r[1] * r[1]).sqrt();
    let s_len = (s[0] * s[0] + s[1] * s[1]).sqrt();
    if r_len <= INTERSECT_EPSILON {
        if on_line_segment(a, c, d) {
            points.push(a);
        }
        return points;
    }
    if s_len <= INTERSECT_EPSILON {
        if on_line_segment(c, a, b) {
            points.push(c);
        }
        return points;
    }
    let ca = [c[0] - a[0], c[1] - a[1]];
    let det = r[0] * s[1] - r[1] * s[0];
    if det.abs() > INTERSECT_EPSILON * r_len * s_len {
        let t = (ca[0] * s[1] - ca[1] * s[0]) / det;
        let u = (ca[0] * r[1] - ca[1] * r[0]) / det;
        let t_tol = INTERSECT_EPSILON / r_len;
        let u_tol = INTERSECT_EPSILON / s_len;
        if (-t_tol..=1.0 + t_tol).contains(&t) && (-u_tol..=1.0 + u_tol).contains(&u) {
            points.push([a[0] + t * r[0], a[1] + t * r[1]]);
        }
        return points;
    }
    let db = [d[0] - a[0], d[1] - a[1]];
    let perp_c = (ca[0] * r[1] - ca[1] * r[0]).abs() / r_len;
    let perp_d = (db[0] * r[1] - db[1] * r[0]).abs() / r_len;
    if perp_c > INTERSECT_EPSILON || perp_d > INTERSECT_EPSILON {
        return points;
    }
    let t_c = (ca[0] * r[0] + ca[1] * r[1]) / r_len;
    let t_d = (db[0] * r[0] + db[1] * r[1]) / r_len;
    let low = t_c.min(t_d).max(0.0);
    let high = t_c.max(t_d).min(r_len);
    if low <= high + INTERSECT_EPSILON {
        let unit = [r[0] / r_len, r[1] / r_len];
        push_unique(&mut points, [a[0] + low * unit[0], a[1] + low * unit[1]]);
        push_unique(&mut points, [a[0] + high * unit[0], a[1] + high * unit[1]]);
    }
    points
}

/// Intersection points of the closed segment `start..end` with a full circle
/// or arc (the analytic branch of [`line_circle_intersects`]).
fn line_circle_points(start: [f64; 2], end: [f64; 2], edge: &Edge2d) -> Vec<[f64; 2]> {
    let mut points = Vec::new();
    let Some((center, radius)) = circular_parts(edge) else {
        return points;
    };
    let direction = [end[0] - start[0], end[1] - start[1]];
    let length_squared = direction[0] * direction[0] + direction[1] * direction[1];
    if length_squared <= INTERSECT_EPSILON * INTERSECT_EPSILON {
        if point_on_circle_edge(start, edge) {
            points.push(start);
        }
        return points;
    }
    let length = length_squared.sqrt();
    let offset = [center[0] - start[0], center[1] - start[1]];
    let foot = (offset[0] * direction[0] + offset[1] * direction[1]) / length_squared;
    let distance = (offset[0] * direction[1] - offset[1] * direction[0]).abs() / length;
    if distance > radius + INTERSECT_EPSILON {
        return points;
    }
    let half = (radius * radius - distance * distance).max(0.0).sqrt();
    let parameter_tolerance = INTERSECT_EPSILON / length;
    for sign in [-1.0, 1.0] {
        let t = foot + sign * half / length;
        if !(-parameter_tolerance..=1.0 + parameter_tolerance).contains(&t) {
            continue;
        }
        let point = [start[0] + t * direction[0], start[1] + t * direction[1]];
        if point_on_circle_edge(point, edge) {
            push_unique(&mut points, point);
        }
    }
    points
}

/// Intersection points of two full circles or arcs (the analytic branch of
/// [`circle_circle_intersects`]). Coincident circles are handled by
/// [`coincident_circles_overlap_beyond`].
fn circle_circle_points(first: &Edge2d, second: &Edge2d) -> Vec<[f64; 2]> {
    let mut points = Vec::new();
    let (Some((center_a, radius_a)), Some((center_b, radius_b))) =
        (circular_parts(first), circular_parts(second))
    else {
        return points;
    };
    let delta = [center_b[0] - center_a[0], center_b[1] - center_a[1]];
    let distance = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
    if distance > radius_a + radius_b + INTERSECT_EPSILON {
        return points;
    }
    if distance < (radius_a - radius_b).abs() - INTERSECT_EPSILON {
        return points;
    }
    if distance <= INTERSECT_EPSILON {
        return points;
    }
    let along =
        (radius_a * radius_a - radius_b * radius_b + distance * distance) / (2.0 * distance);
    let height_squared = radius_a * radius_a - along * along;
    let unit = [delta[0] / distance, delta[1] / distance];
    let base = [center_a[0] + along * unit[0], center_a[1] + along * unit[1]];
    if height_squared <= 0.0 {
        // Within `INTERSECT_EPSILON` of a tangency: the tangency point counts
        // when it lies in both angular spans (always true for a full circle).
        if point_in_arc_span(base, first) && point_in_arc_span(base, second) {
            points.push(base);
        }
        return points;
    }
    let height = height_squared.sqrt();
    let offset = [-unit[1] * height, unit[0] * height];
    for point in [
        [base[0] + offset[0], base[1] + offset[1]],
        [base[0] - offset[0], base[1] - offset[1]],
    ] {
        if point_on_circle_edge(point, first) && point_on_circle_edge(point, second) {
            push_unique(&mut points, point);
        }
    }
    points
}

/// Whether the angle `theta` lies strictly inside the arc's open span (not
/// within the angular tolerance of either endpoint).
fn angle_strictly_in_arc_span(
    start_angle: f64,
    direction: f64,
    sweep: f64,
    radius: f64,
    theta: f64,
) -> bool {
    let angle_eps = INTERSECT_EPSILON / radius.max(INTERSECT_EPSILON);
    let travel = if direction >= 0.0 {
        (theta - start_angle).rem_euclid(std::f64::consts::TAU)
    } else {
        (start_angle - theta).rem_euclid(std::f64::consts::TAU)
    };
    travel.is_finite() && travel > angle_eps && travel < sweep - angle_eps
}

/// Whether two coincident circles/arcs overlap along a positive-length arc (an
/// intersection beyond isolated points): a full circle overlaps anything on
/// its circle; two arcs overlap when an endpoint of one lies strictly inside
/// the other's span, or (identical spans) the midpoint of one lies inside the
/// other. Returns `false` when the two circles are not coincident.
fn coincident_circles_overlap_beyond(first: &Edge2d, second: &Edge2d) -> bool {
    let (Some((center_a, radius_a)), Some((center_b, radius_b))) =
        (circular_parts(first), circular_parts(second))
    else {
        return false;
    };
    if point_distance(center_a, center_b) > INTERSECT_EPSILON
        || (radius_a - radius_b).abs() > INTERSECT_EPSILON
    {
        return false;
    }
    if matches!(first, Edge2d::FullCircle { .. }) || matches!(second, Edge2d::FullCircle { .. }) {
        return true;
    }
    let (
        Edge2d::Arc {
            center: first_center,
            radius: first_radius,
            start_angle: first_start,
            direction: first_direction,
            sweep: first_sweep,
            start: first_start_point,
            end: first_end_point,
        },
        Edge2d::Arc {
            start_angle: second_start,
            direction: second_direction,
            sweep: second_sweep,
            start: second_start_point,
            end: second_end_point,
            ..
        },
    ) = (first, second)
    else {
        return false;
    };
    let first_center = *first_center;
    let first_radius = *first_radius;
    let first_start = *first_start;
    let first_direction = *first_direction;
    let first_sweep = *first_sweep;
    let first_start_point = *first_start_point;
    let first_end_point = *first_end_point;
    let second_start = *second_start;
    let second_direction = *second_direction;
    let second_sweep = *second_sweep;
    let second_start_point = *second_start_point;
    let second_end_point = *second_end_point;
    let theta_about =
        |point: [f64; 2]| (point[1] - first_center[1]).atan2(point[0] - first_center[0]);
    let endpoint_strictly_inside = |point: [f64; 2], start: f64, direction: f64, sweep: f64| {
        angle_strictly_in_arc_span(start, direction, sweep, first_radius, theta_about(point))
    };
    if endpoint_strictly_inside(
        first_start_point,
        second_start,
        second_direction,
        second_sweep,
    ) || endpoint_strictly_inside(
        first_end_point,
        second_start,
        second_direction,
        second_sweep,
    ) || endpoint_strictly_inside(
        second_start_point,
        first_start,
        first_direction,
        first_sweep,
    ) || endpoint_strictly_inside(second_end_point, first_start, first_direction, first_sweep)
    {
        return true;
    }
    let first_midpoint = first_start + first_direction * first_sweep / 2.0;
    let second_midpoint = second_start + second_direction * second_sweep / 2.0;
    angle_strictly_in_arc_span(
        second_start,
        second_direction,
        second_sweep,
        first_radius,
        first_midpoint,
    ) || angle_strictly_in_arc_span(
        first_start,
        first_direction,
        first_sweep,
        first_radius,
        second_midpoint,
    )
}

/// Analytic intersection points of one pair of edges (without the endpoint
/// cover).
fn analytic_intersection_points(first: &Edge2d, second: &Edge2d) -> Vec<[f64; 2]> {
    match (first, second) {
        (
            Edge2d::Line {
                start: first_start,
                end: first_end,
            },
            Edge2d::Line {
                start: second_start,
                end: second_end,
            },
        ) => segment_segment_points(*first_start, *first_end, *second_start, *second_end),
        (Edge2d::Line { start, end }, second) => line_circle_points(*start, *end, second),
        (first, Edge2d::Line { start, end }) => line_circle_points(*start, *end, first),
        (first, second) => circle_circle_points(first, second),
    }
}

/// The endpoints of both edges that coincide within `INTERSECT_EPSILON`: the
/// legal meeting points of two adjacent edges. A full circle has none.
fn common_endpoints(first: &Edge2d, second: &Edge2d) -> Vec<[f64; 2]> {
    let mut allowed = Vec::new();
    let (Some((first_start, first_end)), Some((second_start, second_end))) =
        (edge_endpoints(first), edge_endpoints(second))
    else {
        return allowed;
    };
    for a in [first_start, first_end] {
        for b in [second_start, second_end] {
            if point_distance(a, b) <= INTERSECT_EPSILON {
                push_unique(&mut allowed, a);
            }
        }
    }
    allowed
}

/// Whether two adjacent edges intersect anywhere other than their common
/// endpoints `allowed`: a second line–arc or arc–arc crossing, an endpoint of
/// one curve lying on the other's interior, a collinear overlap/fold-back, or
/// positive-length overlap of arcs on one circle.
fn edges_intersect_away_from(first: &Edge2d, second: &Edge2d, allowed: &[[f64; 2]]) -> bool {
    let outside = |point: [f64; 2]| {
        allowed
            .iter()
            .all(|allowed| point_distance(point, *allowed) > INTERSECT_EPSILON)
    };
    if let Some((first_start, first_end)) = edge_endpoints(first) {
        for endpoint in [first_start, first_end] {
            if point_on_edge(endpoint, second) && outside(endpoint) {
                return true;
            }
        }
    }
    if let Some((second_start, second_end)) = edge_endpoints(second) {
        for endpoint in [second_start, second_end] {
            if point_on_edge(endpoint, first) && outside(endpoint) {
                return true;
            }
        }
    }
    analytic_intersection_points(first, second)
        .into_iter()
        .any(outside)
        || coincident_circles_overlap_beyond(first, second)
}

/// Whether one loop's true curves self-intersect in the face frame.
///
/// `Some(true)` when two non-adjacent edges intersect (the same closed-curve
/// predicate as [`exact_rings_intersect`]: crossing, endpoint touch,
/// T-junction, collinear overlap, tangency, coincident circle arcs) or two
/// adjacent edges intersect anywhere beyond their common endpoint(s).
/// `Some(false)` when every pair is disjoint or only meets legally and the
/// loop has at least two edges, and for a single-edge loop (a full circle, a
/// proper arc or a line). `None` when the loop is empty or any edge has no
/// exact 2D line/circle/arc description (the caller then falls back to the
/// sampled `ring_is_simple`).
pub(crate) fn exact_ring_self_intersects(loop_: &BrepLoop, frame: &FaceFrame) -> Option<bool> {
    if loop_.edges.is_empty() {
        return None;
    }
    let mut shapes = Vec::with_capacity(loop_.edges.len());
    for curve in &loop_.edges {
        shapes.push(edge_to_2d(curve, *frame)?);
    }
    let count = shapes.len();
    if count == 1 {
        // A full circle and every proper arc (`arc_angles` keeps the sweep in
        // `(0, 2π)`, and rejects a full turn as `NotProper`) are simple.
        return Some(matches!(
            &shapes[0],
            Edge2d::Arc { sweep, .. } if *sweep > std::f64::consts::TAU + INTERSECT_EPSILON
        ));
    }
    for first in 0..count {
        for second in (first + 1)..count {
            let adjacent = second == first + 1 || (first == 0 && second == count - 1);
            if adjacent {
                let allowed = common_endpoints(&shapes[first], &shapes[second]);
                let intersects = if allowed.is_empty() {
                    edges_intersect(&shapes[first], &shapes[second])
                } else {
                    edges_intersect_away_from(&shapes[first], &shapes[second], &allowed)
                };
                if intersects {
                    return Some(true);
                }
            } else if edges_intersect(&shapes[first], &shapes[second]) {
                return Some(true);
            }
        }
    }
    Some(false)
}
