#![allow(unused_imports, unused_macros)]
use super::*;

/// Ear-clip a counter-clockwise simple pixel-space ring into triangles.
///
/// This is the same ear-clipping algorithm the paper clip boundary uses
/// (`cad_representation::layout::polygon`, which is module-private and therefore
/// not reachable here): every convex vertex whose triangle contains no other
/// vertex is an ear, and removing `n - 3` ears leaves the final triangle. A
/// validated simple ring always has an ear, so `None` means the ring is
/// numerically unusable — the caller refuses by name instead of dropping
/// vertices and silently losing area.
pub(crate) fn triangulate_ring(ring: &[[f64; 2]]) -> Option<Vec<[[f64; 2]; 3]>> {
    let count = ring.len();
    if count < 3 {
        return None;
    }
    if count == 3 {
        return Some(vec![[ring[0], ring[1], ring[2]]]);
    }
    let mut indices: Vec<usize> = (0..count).collect();
    let mut triangles = Vec::with_capacity(count - 2);
    while indices.len() > 3 {
        let remaining = indices.len();
        let mut ear = None;
        for k in 0..remaining {
            let (previous, current, next) = (
                indices[(k + remaining - 1) % remaining],
                indices[k],
                indices[(k + 1) % remaining],
            );
            let (a, b, c) = (ring[previous], ring[current], ring[next]);
            // A reflex or collinear vertex is never an ear of a CCW ring.
            if turn(a, b, c) <= 0.0 {
                continue;
            }
            let blocked = indices.iter().any(|index| {
                *index != previous
                    && *index != current
                    && *index != next
                    && point_in_triangle(ring[*index], a, b, c)
            });
            if blocked {
                continue;
            }
            ear = Some((k, [a, b, c]));
            break;
        }
        let (k, triangle) = ear?;
        triangles.push(triangle);
        indices.remove(k);
    }
    triangles.push([ring[indices[0]], ring[indices[1]], ring[indices[2]]]);
    Some(triangles)
}
/// Intersect a pixel-space convex polygon with the image rectangle `[0,pixels]`.
///
/// Sutherland–Hodgman against the four axis-aligned edges, in order. The result
/// is open (not closed) and duplicates consecutive/coincident vertices are
/// dropped. `None` when fewer than three distinct vertices or an effectively
/// zero area survive, so a fully-outside or edge-only clip is refused rather
/// than emitting a degenerate primitive.
pub(crate) fn clip_polygon_to_image(
    points: &[[f64; 2]],
    pixels: [f64; 2],
) -> Option<Vec<[f64; 2]>> {
    let mut polygon = points.to_vec();
    for (axis, bound, keep_greater) in [
        (0usize, 0.0, true),
        (0, pixels[0], false),
        (1usize, 0.0, true),
        (1, pixels[1], false),
    ] {
        polygon = clip_half_plane(&polygon, axis, bound, keep_greater);
        if polygon.len() < 3 {
            return None;
        }
    }
    let mut deduped: Vec<[f64; 2]> = Vec::with_capacity(polygon.len());
    for point in polygon {
        if !point[0].is_finite() || !point[1].is_finite() {
            return None;
        }
        if deduped
            .last()
            .is_none_or(|last| last[0] != point[0] || last[1] != point[1])
        {
            deduped.push(point);
        }
    }
    if deduped.len() > 2 && deduped.first() == deduped.last() {
        deduped.pop();
    }
    if deduped.len() < 3 || polygon_area(&deduped).abs() <= 1e-12 {
        return None;
    }
    Some(deduped)
}
/// Keep the half-plane `coordinate[axis] >= bound` (or `<=` when
/// `keep_greater` is false) of an open polygon.
pub(crate) fn clip_half_plane(
    polygon: &[[f64; 2]],
    axis: usize,
    bound: f64,
    keep_greater: bool,
) -> Vec<[f64; 2]> {
    let inside = |point: [f64; 2]| {
        if keep_greater {
            point[axis] >= bound
        } else {
            point[axis] <= bound
        }
    };
    let mut out = Vec::with_capacity(polygon.len() + 1);
    for index in 0..polygon.len() {
        let current = polygon[index];
        let previous = polygon[(index + polygon.len() - 1) % polygon.len()];
        let current_inside = inside(current);
        let previous_inside = inside(previous);
        if current_inside {
            if !previous_inside {
                out.push(edge_intersection(previous, current, axis, bound));
            }
            out.push(current);
        } else if previous_inside {
            out.push(edge_intersection(previous, current, axis, bound));
        }
    }
    out
}
/// The point where segment `a→b` crosses `coordinate[axis] == bound`.
pub(crate) fn edge_intersection(a: [f64; 2], b: [f64; 2], axis: usize, bound: f64) -> [f64; 2] {
    let denominator = b[axis] - a[axis];
    if denominator == 0.0 {
        // The edge is parallel to the clip line; the crossing point is the
        // current endpoint projected onto the bound.
        let mut point = b;
        point[axis] = bound;
        return point;
    }
    let t = (bound - a[axis]) / denominator;
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
}
/// Twice the signed area of an open pixel-space polygon.
pub(crate) fn polygon_area(points: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum / 2.0
}
/// Whether a pixel-space polygon is convex.
///
/// `points` is the open polygon (a repeated closing vertex already dropped).
/// Consecutive collinear edges are allowed — a zero cross product does not fix a
/// turn direction — but any sign change between consecutive edge cross products
/// is a reflex vertex, i.e. non-convex. Fewer than three points is trivially
/// convex.
///
/// This selects the clip's **fast path**, not a refusal: a convex ring is one
/// half-plane intersection (byte-identical to the behaviour before concave clips
/// were supported), while a non-convex ring is ear-clipped into convex pieces.
/// It is not a simplicity test — a pentagram has a consistent turn sign and is
/// classified convex, which is why [`ring_is_simple`] runs first.
pub(crate) fn polygon_is_convex(points: &[[f64; 2]]) -> bool {
    let n = points.len();
    if n < 3 {
        return true;
    }
    let mut sign = 0i8;
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        let c = points[(i + 2) % n];
        let e1 = (b[0] - a[0], b[1] - a[1]);
        let e2 = (c[0] - b[0], c[1] - b[1]);
        let len = e1.0.hypot(e1.1) * e2.0.hypot(e2.1);
        if len <= 0.0 {
            // A zero-length edge is a repeated vertex: no turn to classify.
            continue;
        }
        let cross = e1.0 * e2.1 - e1.1 * e2.0;
        if cross.abs() <= 1e-9 * len {
            // Collinear: allowed, does not fix the winding sign.
            continue;
        }
        let s = if cross > 0.0 { 1 } else { -1 };
        if sign == 0 {
            sign = s;
        } else if sign != s {
            return false;
        }
    }
    true
}
