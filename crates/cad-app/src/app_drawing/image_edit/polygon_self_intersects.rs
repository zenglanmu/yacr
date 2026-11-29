#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether the open pixel-space ring has at least one crossing edge pair.
///
/// Adjacent edges share an endpoint by construction and are skipped (the shared
/// closing edge between the last and the first is skipped too); collinear
/// overlap counts as a crossing, which is the honest answer for a degenerate
/// boundary. The ring is validated to be non-degenerate before this runs.
pub(crate) fn polygon_self_intersects(points: &[[f64; 2]]) -> bool {
    let count = points.len();
    if count < 4 {
        return false;
    }
    for first in 0..count {
        let a = points[first];
        let b = points[(first + 1) % count];
        for second in (first + 1)..count {
            // Skip the edge itself, its immediate neighbour and the wrap pair.
            if second == first || second == (first + 1) % count || (second + 1) % count == first {
                continue;
            }
            let c = points[second];
            let d = points[(second + 1) % count];
            if segments_cross(a, b, c, d) {
                return true;
            }
        }
    }
    false
}
/// Whether two 2D segments cross (proper crossing or collinear overlap).
pub(crate) fn segments_cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let o1 = orientation(a, b, c);
    let o2 = orientation(a, b, d);
    let o3 = orientation(c, d, a);
    let o4 = orientation(c, d, b);
    if o1 * o2 < 0.0 && o3 * o4 < 0.0 {
        return true;
    }
    (o1 == 0.0 && on_segment(a, b, c))
        || (o2 == 0.0 && on_segment(a, b, d))
        || (o3 == 0.0 && on_segment(c, d, a))
        || (o4 == 0.0 && on_segment(c, d, b))
}
/// The signed 2D orientation of `c` relative to the direction `a → b`.
pub(crate) fn orientation(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
/// Whether `p` lies inside the axis-aligned box of a collinear segment `a → b`.
pub(crate) fn on_segment(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> bool {
    p[0] >= a[0].min(b[0])
        && p[0] <= a[0].max(b[0])
        && p[1] >= a[1].min(b[1])
        && p[1] <= a[1].max(b[1])
}
