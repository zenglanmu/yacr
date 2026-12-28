#![allow(unused_imports, unused_macros)]
use super::*;

/// `CENTERLINE` geometry between two selected LINEs.
///
/// Parallel (including anti-parallel and collinear) pairs keep the historical
/// `midway_parallel_line` path and its errors verbatim. The parallel decision
/// reuses the same `|u1 × u2| <= PARALLEL_TOLERANCE` test the old helper used.
///
/// Non-parallel pairs produce the deterministic angle bisector through the
/// intersection `P` of the two infinite XY lines (2D determinant): with unit
/// directions `u1`/`u2` taken from each LINE's stored start→end orientation,
/// the centreline direction is `bis = normalize(u1 + u2)`. The span covers the
/// projections of all four LINE endpoints onto `bis` (`[min, max]`, relative
/// to `P`), so the new LINE starts at `P + bis*min` and ends at `P + bis*max`.
/// The stored `EXTENSION`/`GAP` adjustment then runs through the same
/// `extend_centerline` helper as the parallel branch.
pub(crate) fn centerline_between(
    a: (Point3, Point3),
    b: (Point3, Point3),
) -> CadResult<SemanticGeometry> {
    let da = sub(a.1, a.0);
    let db = sub(b.1, b.0);
    let la = length(da);
    let lb = length(db);
    if la <= PARALLEL_TOLERANCE || lb <= PARALLEL_TOLERANCE {
        return midway_parallel_line(a, b);
    }
    let ua = scale(da, 1.0 / la);
    let ub = scale(db, 1.0 / lb);
    if length(cross(ua, ub)) <= PARALLEL_TOLERANCE {
        return midway_parallel_line(a, b);
    }
    angle_bisector_line(a, b)
}

/// The angle bisector of two non-parallel LINEs.
///
/// The intersection is solved in the XY drawing plane with a 2D determinant;
/// its height is taken from line A at that parameter so a shared horizontal
/// plane (and the paper plane, z = 0) is preserved. Directions are the LINEs'
/// 3D start→end unit vectors; for planar LINEs the construction is the plain
/// 2D angle bisector.
fn angle_bisector_line(
    a: (Point3, Point3),
    b: (Point3, Point3),
) -> CadResult<SemanticGeometry> {
    let (a0, a1) = a;
    let (b0, b1) = b;
    let da = sub(a1, a0);
    let db = sub(b1, b0);
    let la = length(da);
    let lb = length(db);
    let u1 = scale(da, 1.0 / la);
    let u2 = scale(db, 1.0 / lb);
    let sum = point_add(u1, u2);
    let sum_len = length(sum);
    if sum_len <= PARALLEL_TOLERANCE {
        // u1 + u2 vanishes only for anti-parallel directions, which the
        // parallel test above already routes; keep the old path as a guard.
        return midway_parallel_line(a, b);
    }
    let bis = scale(sum, 1.0 / sum_len);

    let la_xy = (da.x * da.x + da.y * da.y).sqrt();
    let lb_xy = (db.x * db.x + db.y * db.y).sqrt();
    let det = da.x * db.y - da.y * db.x;
    if la_xy <= PARALLEL_TOLERANCE
        || lb_xy <= PARALLEL_TOLERANCE
        || det.abs() <= PARALLEL_TOLERANCE * la_xy * lb_xy
    {
        return Err(invalid(
            "centerline",
            "degenerate",
            "the two selected LINEs have no unique 2D intersection",
        ));
    }
    let t = ((b0.x - a0.x) * db.y - (b0.y - a0.y) * db.x) / det;
    let p = Point3 {
        x: a0.x + t * da.x,
        y: a0.y + t * da.y,
        z: a0.z + t * da.z,
    };
    if !t.is_finite() || !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() {
        return Err(invalid(
            "centerline",
            "degenerate",
            "the two selected LINEs do not meet at a finite point",
        ));
    }
    let mut min_t = f64::INFINITY;
    let mut max_t = f64::NEG_INFINITY;
    for endpoint in [a0, a1, b0, b1] {
        let projection = dot(sub(endpoint, p), bis);
        if !projection.is_finite() {
            return Err(invalid(
                "centerline",
                "degenerate",
                "the angle bisector span is not finite",
            ));
        }
        min_t = min_t.min(projection);
        max_t = max_t.max(projection);
    }
    if max_t - min_t <= PARALLEL_TOLERANCE {
        return Err(invalid(
            "centerline",
            "degenerate",
            "the angle bisector has zero length",
        ));
    }
    let start = point_add(p, scale(bis, min_t));
    let end = point_add(p, scale(bis, max_t));
    Ok(SemanticGeometry::Line { start, end })
}
