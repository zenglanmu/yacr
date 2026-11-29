#![allow(unused_imports, unused_macros)]
use super::*;

/// Tessellate a clamped uniform B-spline from control points.
///
/// Convenience wrapper used by hatch boundaries that carry no source knots;
/// it synthesises clamped uniform knots. Source splines with explicit knots or
/// weights go through [`tessellate_spline`] instead (audit B23).
pub fn tessellate_bspline(
    control: &[Point3],
    degree: u32,
    params: TessellationParams,
) -> Vec<Point3> {
    let n = control.len();
    if n == 0 {
        return Vec::new();
    }
    let k = (degree as usize).max(1).min(n.saturating_sub(1));
    let knots = clamped_uniform_knots(n, k);
    let weights = vec![1.0; n];
    tessellate_spline(control, &knots, &weights, degree, params)
}
/// Tessellate a rational B-spline using its source knots and weights.
///
/// The source knot vector and weights are authoritative: uniform/periodic/
/// clamped and rational arcs all keep their true shape, and the sampling is
/// adaptive to the chord tolerance. Malformed input (wrong-length or
/// non-monotone knots, bad degree) falls back to the clamped-uniform
/// convention rather than silently producing a garbled curve (audit B23).
pub fn tessellate_spline(
    control: &[Point3],
    knots: &[f64],
    weights: &[f64],
    degree: u32,
    params: TessellationParams,
) -> Vec<Point3> {
    let n = control.len();
    if n == 0 {
        return Vec::new();
    }
    let k = (degree as usize).max(1);
    if n <= k {
        return control.to_vec();
    }
    let curve =
        NurbsCurve::new(k, control.to_vec(), knots.to_vec(), weights.to_vec()).or_else(|_| {
            NurbsCurve::new(
                k.min(n - 1),
                control.to_vec(),
                clamped_uniform_knots(n, k.min(n - 1)),
                if weights.len() == n {
                    weights.to_vec()
                } else {
                    Vec::new()
                },
            )
        });
    match curve {
        Ok(curve) => curve.discretize(params.tolerance, &params),
        Err(_) => control.to_vec(),
    }
}
/// The AutoCAD arbitrary axis algorithm.
pub fn arbitrary_axis(normal: Point3) -> (Point3, Point3, Point3) {
    let n = if length(normal) < 1e-24 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    } else {
        normalize(normal)
    };
    const ONE_64TH: f64 = 1.0 / 64.0;
    let ax = if n.x.abs() < ONE_64TH && n.y.abs() < ONE_64TH {
        cross(
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            n,
        )
    } else {
        cross(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            n,
        )
    };
    let ax = if length(ax) < 1e-24 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        normalize(ax)
    };
    let ay = normalize(cross(n, ax));
    (ax, ay, n)
}
