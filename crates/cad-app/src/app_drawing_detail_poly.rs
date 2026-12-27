//! Pure model-XY geometry helpers for the `DETAILVIEW POLY` boundary: simple
//! polygon validation and segment clipping against a simple polygon.
//!
//! The boundary is a closed vertex list in input order (edge `i` joins
//! `v[i]` to `v[(i + 1) % n]`). A polygon is accepted only when it has at least
//! three vertices, finite coordinates, no repeated adjacent vertex, non-zero
//! area, no overlapping/folding adjacent edges, and no non-adjacent pair of
//! edges that intersects (endpoint contacts and collinear overlaps count).

/// Tolerance on the signed area / repeated vertices (model units).
const AREA_EPS: f64 = 1e-9;
/// Tolerance on consecutive vertex distance (model units).
const VERTEX_EPS: f64 = 1e-9;
/// Tolerance used to merge segment/polygon edge intersection parameters.
const PARAM_EPS: f64 = 1e-12;
/// Tolerance on point-on-segment bounding boxes (model units).
const BBOX_EPS: f64 = 1e-9;

/// Validate a simple closed polygon and return a human-readable reason when it
/// is rejected.
pub(crate) fn validate_polygon(vertices: &[[f64; 2]]) -> Result<(), &'static str> {
    if vertices.len() < 3 {
        return Err("fewer than three vertices");
    }
    if vertices
        .iter()
        .any(|v| !v[0].is_finite() || !v[1].is_finite())
    {
        return Err("non-finite coordinates");
    }
    let n = vertices.len();
    for i in 0..n {
        let a = vertices[i];
        let b = vertices[(i + 1) % n];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        if !dx.is_finite() || !dy.is_finite() {
            return Err("non-finite coordinates");
        }
        if dx * dx + dy * dy <= VERTEX_EPS * VERTEX_EPS {
            return Err("repeated adjacent vertices");
        }
    }
    let area = doubled_area(vertices);
    if !area.is_finite() || area.abs() * 0.5 <= AREA_EPS {
        return Err("zero area (collinear or degenerate)");
    }
    // Adjacent edges may only share their common vertex: collinear adjacent
    // edges that point the same way from the shared vertex overlap/fold back.
    for i in 0..n {
        let prev = vertices[(i + n - 1) % n];
        let cur = vertices[i];
        let next = vertices[(i + 1) % n];
        let u = (prev[0] - cur[0], prev[1] - cur[1]);
        let v = (next[0] - cur[0], next[1] - cur[1]);
        if collinear(u, v) && u.0 * v.0 + u.1 * v.1 > 0.0 {
            return Err("adjacent edges overlap or fold back");
        }
    }
    // Non-adjacent edges must not meet at all (endpoint touches and collinear
    // overlaps included).
    for i in 0..n {
        let a1 = vertices[i];
        let a2 = vertices[(i + 1) % n];
        for j in (i + 2)..n {
            // Edge `n - 1` and edge `0` share `v[0]`, so they are adjacent.
            if i == 0 && j == n - 1 {
                continue;
            }
            let b1 = vertices[j];
            let b2 = vertices[(j + 1) % n];
            if segments_intersect(a1, a2, b1, b2) {
                return Err("self-intersection between non-adjacent edges");
            }
        }
    }
    Ok(())
}

/// The axis-aligned model bounding box of a vertex list.
pub(crate) fn polygon_bounds(vertices: &[[f64; 2]]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for v in vertices {
        min.0 = min.0.min(v[0]);
        min.1 = min.1.min(v[1]);
        max.0 = max.0.max(v[0]);
        max.1 = max.1.max(v[1]);
    }
    (min, max)
}

/// Whether the point lies inside or on the boundary of the simple polygon:
/// the strict ray-cast interior or any boundary edge within the
/// point-on-segment tolerance (`BBOX_EPS` and the cross-product scale).
pub(crate) fn point_in_or_on_polygon(p: (f64, f64), vertices: &[[f64; 2]]) -> bool {
    let n = vertices.len();
    (0..n).any(|i| point_on_segment(p, vertices[i], vertices[(i + 1) % n]))
        || point_strictly_inside(p, vertices)
}

/// The parameter intervals of `a + t(b - a)`, `t` in `0..=1`, whose midpoint
/// lies strictly inside the polygon (a midpoint on the boundary is not kept).
/// A segment degenerate to a point yields no interval (zero-length copies are
/// skipped).
pub(crate) fn clip_to_polygon(
    a: (f64, f64),
    b: (f64, f64),
    vertices: &[[f64; 2]],
) -> Vec<(f64, f64)> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    if dx * dx + dy * dy <= 1e-18 {
        return Vec::new();
    }
    let mut ts = vec![0.0_f64, 1.0_f64];
    let n = vertices.len();
    for i in 0..n {
        let p = (vertices[i][0], vertices[i][1]);
        let q = (vertices[(i + 1) % n][0], vertices[(i + 1) % n][1]);
        collect_edge_intersections(a, b, p, q, &mut ts);
    }
    ts.sort_by(|left, right| left.total_cmp(right));
    let mut unique: Vec<f64> = Vec::new();
    for t in ts {
        let t = t.clamp(0.0, 1.0);
        if unique
            .last()
            .is_none_or(|last| (t - last).abs() > PARAM_EPS)
        {
            unique.push(t);
        }
    }
    let mut intervals = Vec::new();
    for pair in unique.windows(2) {
        let lo = pair[0];
        let hi = pair[1];
        if hi - lo <= PARAM_EPS {
            continue;
        }
        let mid = (lo + hi) * 0.5;
        let probe = (a.0 + dx * mid, a.1 + dy * mid);
        if point_strictly_inside(probe, vertices) {
            intervals.push((lo, hi));
        }
    }
    intervals
}

/// Add every parameter `t` where the segment `a + t(b - a)` meets (crosses,
/// touches, or overlaps) the edge `p + s(q - p)`. Parallel collinear edges add
/// the projected edge endpoints, so a segment that runs along the boundary is
/// split into the exact sub-intervals that are later classified by their
/// midpoints.
fn collect_edge_intersections(
    a: (f64, f64),
    b: (f64, f64),
    p: (f64, f64),
    q: (f64, f64),
    ts: &mut Vec<f64>,
) {
    let d = (b.0 - a.0, b.1 - a.1);
    let e = (q.0 - p.0, q.1 - p.1);
    let pa = (p.0 - a.0, p.1 - a.1);
    let denom = d.0 * e.1 - d.1 * e.0;
    let denom_scale = d.0.abs() * e.1.abs() + d.1.abs() * e.0.abs() + 1.0;
    if denom.abs() <= 1e-12 * denom_scale {
        // Parallel: only a collinear edge can contribute split parameters.
        let cross = pa.0 * d.1 - pa.1 * d.0;
        let cross_scale = pa.0.abs() * d.1.abs() + pa.1.abs() * d.0.abs() + 1.0;
        if cross.abs() <= 1e-12 * cross_scale {
            let dd = d.0 * d.0 + d.1 * d.1;
            let t0 = (pa.0 * d.0 + pa.1 * d.1) / dd;
            let qa = (q.0 - a.0, q.1 - a.1);
            let t1 = (qa.0 * d.0 + qa.1 * d.1) / dd;
            for t in [t0, t1] {
                if t.is_finite() && (0.0..1.0).contains(&t) {
                    ts.push(t);
                }
            }
        }
        return;
    }
    let t = (pa.0 * e.1 - pa.1 * e.0) / denom;
    let s = (pa.0 * d.1 - pa.1 * d.0) / denom;
    if (-PARAM_EPS..=1.0 + PARAM_EPS).contains(&t)
        && (-1e-9..=1.0 + 1e-9).contains(&s)
        && t.is_finite()
    {
        ts.push(t.clamp(0.0, 1.0));
    }
}

/// Whether the point is strictly inside the polygon: ray casting to +x with a
/// half-open vertical rule (`(a.y > p.y) != (b.y > p.y)`) so a ray through a
/// vertex is counted once; a point on any boundary edge is not inside.
pub(crate) fn point_strictly_inside(p: (f64, f64), vertices: &[[f64; 2]]) -> bool {
    let n = vertices.len();
    let mut inside = false;
    for i in 0..n {
        let a = vertices[i];
        let b = vertices[(i + 1) % n];
        if point_on_segment(p, a, b) {
            return false;
        }
        let ay = a[1];
        let by = b[1];
        if (ay > p.1) != (by > p.1) {
            let x = a[0] + (p.1 - ay) * (b[0] - a[0]) / (by - ay);
            if x > p.0 {
                inside = !inside;
            }
        }
    }
    inside
}

fn point_on_segment(p: (f64, f64), a: [f64; 2], b: [f64; 2]) -> bool {
    let ux = b[0] - a[0];
    let uy = b[1] - a[1];
    let vx = p.0 - a[0];
    let vy = p.1 - a[1];
    let cross = ux * vy - uy * vx;
    let scale = ux.abs() * vy.abs() + uy.abs() * vx.abs() + 1.0;
    if cross.abs() > 1e-12 * scale {
        return false;
    }
    let min_x = a[0].min(b[0]) - BBOX_EPS;
    let max_x = a[0].max(b[0]) + BBOX_EPS;
    let min_y = a[1].min(b[1]) - BBOX_EPS;
    let max_y = a[1].max(b[1]) + BBOX_EPS;
    (min_x..=max_x).contains(&p.0) && (min_y..=max_y).contains(&p.1)
}

fn doubled_area(vertices: &[[f64; 2]]) -> f64 {
    let n = vertices.len();
    let mut sum = 0.0;
    for i in 0..n {
        let a = vertices[i];
        let b = vertices[(i + 1) % n];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum
}

fn collinear(u: (f64, f64), v: (f64, f64)) -> bool {
    let cross = u.0 * v.1 - u.1 * v.0;
    let scale = u.0.abs() * v.1.abs() + u.1.abs() * v.0.abs() + 1.0;
    cross.abs() <= 1e-12 * scale
}

fn orient(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> i8 {
    let ux = b[0] - a[0];
    let uy = b[1] - a[1];
    let vx = c[0] - a[0];
    let vy = c[1] - a[1];
    let cross = ux * vy - uy * vx;
    let scale = ux.abs() * vy.abs() + uy.abs() * vx.abs() + 1.0;
    if cross > 1e-12 * scale {
        1
    } else if cross < -1e-12 * scale {
        -1
    } else {
        0
    }
}

/// Closed-segment intersection: proper crossings plus any endpoint touching or
/// collinear overlap.
fn segments_intersect(p1: [f64; 2], p2: [f64; 2], q1: [f64; 2], q2: [f64; 2]) -> bool {
    let o1 = orient(p1, p2, q1);
    let o2 = orient(p1, p2, q2);
    let o3 = orient(q1, q2, p1);
    let o4 = orient(q1, q2, p2);
    if o1 * o2 < 0 && o3 * o4 < 0 {
        return true;
    }
    (o1 == 0 && on_segment(p1, p2, q1))
        || (o2 == 0 && on_segment(p1, p2, q2))
        || (o3 == 0 && on_segment(q1, q2, p1))
        || (o4 == 0 && on_segment(q1, q2, p2))
}

fn on_segment(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> bool {
    let min_x = a[0].min(b[0]) - BBOX_EPS;
    let max_x = a[0].max(b[0]) + BBOX_EPS;
    let min_y = a[1].min(b[1]) - BBOX_EPS;
    let max_y = a[1].max(b[1]) + BBOX_EPS;
    (min_x..=max_x).contains(&p[0]) && (min_y..=max_y).contains(&p[1])
}
