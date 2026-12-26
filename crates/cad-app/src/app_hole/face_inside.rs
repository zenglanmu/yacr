//! Exact point-in-loop membership for the `HOLE FACE` hole centre.
//!
//! Ring simplicity, inner-loop nesting and cross-ring edge intersection are
//! exact on the true curves in `face_intersect` when the loops are made of
//! `Line`/`Circle`/`Arc`; outer/inner classification and nesting are answered
//! by [`exact_point_strictly_inside_loop`] against the candidate ring's true
//! curves (for the other ring's sampled vertices, with the sampled fallback).
//! The membership question "does the hole centre belong
//! to the face material?" is answered exactly here for loops of
//! `Line`/`Circle`/`Arc` edges. [`exact_point_strictly_inside_loop`]
//! projects every edge into the same 2D face frame the sampler, the exact
//! area/centroid, the exact boundary distance and the exact cross-ring
//! intersection use, through the shared `Edge2d` conversion in
//! [`super::face_intersect`] (Line segment, full circle, arc with start angle
//! and 2D traversal direction).
//!
//! The point is first measured against the true boundary
//! (`face_distance::exact_distance_to_loop`): a point at most `1e-9` from the
//! loop boundary is `Some(false)` (strictly-inside excludes the boundary). A
//! loop with an `Unsupported` edge, a tilted circular edge, a degenerate frame
//! or a non-finite coordinate/result has no exact membership: the helper
//! returns `None` and the caller falls back to the sampled polygon.
//!
//! Membership is the even-odd parity of the intersections between a ray from
//! the point and the loop, counted in the 2D frame. The ray is the +X axis
//! after rotating the geometry by `−α` about the point. The candidate
//! directions are the fixed table `0.0, 0.1234567, 0.371, 0.613, 0.947`
//! radians; the first direction for which no edge is degenerate decides the
//! parity:
//!
//! * a line endpoint or an arc endpoint on the ray line (rotated `|y| <= 1e-9`,
//!   which also covers a line collinear with the ray) makes the direction
//!   degenerate;
//! * a circle/arc tangent to the ray line (`| |dy| − r | <= 1e-9`) makes the
//!   direction degenerate;
//! * if every candidate direction is degenerate the helper returns `None`
//!   (sampled fallback). The parity is independent of the ray direction, so
//!   the fixed table only picks which valid direction is used.
//!
//! For a valid direction the crossings are counted as follows:
//!
//! * line: the standard half-open rule `(y0 > 0) != (y1 > 0)` with the
//!   intersection `x > 0` (in the rotated frame); because a direction with an
//!   endpoint on the ray is rejected, a counted crossing lies strictly inside
//!   the edge (`t ∈ (0, 1)`);
//! * full circle: when `|dy| < r` the two intersection points
//!   `x = cx ± sqrt(r² − dy²)` each count when `x > 0`; `|dy| >= r` counts
//!   nothing;
//! * arc: the same two candidates, each counted when `x > 0` and its angle is
//!   inside the arc's sweep. The sweep parameter is half-open `[0, 1)` in the
//!   arc's traversal direction (`u ≈ 0` counts, `u ≈ 1` does not), so a shared
//!   endpoint of two consecutive edges is attributed once, to the edge that
//!   starts there. A full circle counts both candidates unconditionally.
//!
//! An odd crossing count is `Some(true)`; an even count is `Some(false)`.
//! The cost is `O(edges)` per candidate direction.

use cad_domain::BrepLoop;

use super::face_distance::{exact_distance_to_loop, FaceFrame};
use super::face_intersect::{edge_to_2d, Edge2d};

/// A point at most this close to the loop boundary is not strictly inside.
const BOUNDARY_EPSILON: f64 = 1e-9;
/// Rotated ray-frame coordinates within this of the ray line count as touching
/// it (a vertex on the ray, a tangent circle/arc, a collinear line).
const RAY_EPSILON: f64 = 1e-9;
/// Tolerance of the half-open arc parameter (`u ≈ 1` does not count).
const PARAM_EPSILON: f64 = 1e-12;
/// Deterministic candidate ray directions in radians from the 2D +X axis.
const RAY_ANGLES: [f64; 5] = [0.0, 0.1234567, 0.371, 0.613, 0.947];

fn finite2(point: [f64; 2]) -> bool {
    point[0].is_finite() && point[1].is_finite()
}

/// Rotate `point` by `−angle` about `origin` (the test point): the ray in
/// direction `angle` maps onto the rotated +X axis while `origin` maps onto
/// the rotated origin.
fn rotated(point: [f64; 2], origin: [f64; 2], cos: f64, sin: f64) -> [f64; 2] {
    let dx = point[0] - origin[0];
    let dy = point[1] - origin[1];
    [dx * cos + dy * sin, -dx * sin + dy * cos]
}

/// Whether `theta` lies in the half-open `[start, start + sweep)` arc interval
/// traversed in `direction`, with the `u ≈ 1` end excluded.
fn arc_contains(start_angle: f64, direction: f64, sweep: f64, theta: f64) -> bool {
    let travel = if direction >= 0.0 {
        (theta - start_angle).rem_euclid(std::f64::consts::TAU)
    } else {
        (start_angle - theta).rem_euclid(std::f64::consts::TAU)
    };
    if !travel.is_finite() {
        return false;
    }
    travel / sweep < 1.0 - PARAM_EPSILON
}

/// Count the ray crossings for one candidate direction, or `None` when the
/// direction is degenerate (an endpoint on the ray line, a collinear line, a
/// tangent circle/arc).
fn count_ray_crossings(shapes: &[Edge2d], point: [f64; 2], angle: f64) -> Option<usize> {
    let cos = angle.cos();
    let sin = angle.sin();
    let mut crossings = 0usize;
    for shape in shapes {
        match shape {
            Edge2d::Line { start, end } => {
                let a = rotated(*start, point, cos, sin);
                let b = rotated(*end, point, cos, sin);
                if a[1].abs() <= RAY_EPSILON || b[1].abs() <= RAY_EPSILON {
                    // An endpoint on the ray line (which includes a line
                    // collinear with the ray): ambiguous direction.
                    return None;
                }
                // Standard half-open crossing rule: the edge crosses the ray
                // line when its endpoints are on opposite sides of it.
                if (a[1] > 0.0) != (b[1] > 0.0) {
                    let t = -a[1] / (b[1] - a[1]);
                    let x = a[0] + t * (b[0] - a[0]);
                    if x > 0.0 {
                        crossings += 1;
                    }
                }
            }
            Edge2d::FullCircle { center, radius } => {
                let c = rotated(*center, point, cos, sin);
                let dy = -c[1];
                if (dy.abs() - radius).abs() <= RAY_EPSILON {
                    // Tangent to the ray line (or the point on the boundary,
                    // already excluded): ambiguous.
                    return None;
                }
                if dy.abs() < *radius {
                    let half = (radius * radius - dy * dy).sqrt();
                    if c[0] - half > 0.0 {
                        crossings += 1;
                    }
                    if c[0] + half > 0.0 {
                        crossings += 1;
                    }
                }
            }
            Edge2d::Arc {
                center,
                radius,
                start_angle,
                direction,
                sweep,
                start,
                end,
            } => {
                let s = rotated(*start, point, cos, sin);
                let e = rotated(*end, point, cos, sin);
                if s[1].abs() <= RAY_EPSILON || e[1].abs() <= RAY_EPSILON {
                    // An arc endpoint on the ray line: ambiguous direction.
                    return None;
                }
                let c = rotated(*center, point, cos, sin);
                let dy = -c[1];
                if (dy.abs() - radius).abs() <= RAY_EPSILON {
                    // Tangent to the ray line: ambiguous.
                    return None;
                }
                if dy.abs() >= *radius {
                    continue;
                }
                let half = (radius * radius - dy * dy).sqrt();
                for (x, local_x) in [(c[0] - half, -half), (c[0] + half, half)] {
                    if x <= 0.0 {
                        continue;
                    }
                    // Angle in the rotated frame from the exact intersection
                    // point, shifted back to the unrotated 2D face frame.
                    let theta_rot = dy.atan2(local_x).rem_euclid(std::f64::consts::TAU);
                    let theta = (theta_rot + angle).rem_euclid(std::f64::consts::TAU);
                    if arc_contains(*start_angle, *direction, *sweep, theta) {
                        crossings += 1;
                    }
                }
            }
        }
    }
    Some(crossings)
}

/// Exact strictly-inside test of `point` against the boundary `loop_` in the
/// face frame.
///
/// Returns `Some(true)` when the point is strictly inside, `Some(false)` when
/// it is strictly outside or within `BOUNDARY_EPSILON` of the loop boundary,
/// and `None` when the loop has no exact 2D line/circle/arc description or
/// every candidate ray direction is degenerate (the caller falls back to the
/// sampled polygon).
pub(crate) fn exact_point_strictly_inside_loop(
    loop_: &BrepLoop,
    frame: FaceFrame,
    point: [f64; 2],
) -> Option<bool> {
    if !finite2(point) {
        return None;
    }
    let distance = exact_distance_to_loop(loop_, frame, point)?;
    if !distance.is_finite() {
        return None;
    }
    if distance <= BOUNDARY_EPSILON {
        return Some(false);
    }
    if loop_.edges.is_empty() {
        return None;
    }
    let mut shapes = Vec::with_capacity(loop_.edges.len());
    for curve in &loop_.edges {
        shapes.push(edge_to_2d(curve, frame)?);
    }
    for angle in RAY_ANGLES {
        if let Some(crossings) = count_ray_crossings(&shapes, point, angle) {
            return Some(crossings % 2 == 1);
        }
    }
    None
}
