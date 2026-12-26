//! Exact Green-theorem area and centroid integrals for `HOLE FACE` boundary
//! loops.
//!
//! Each loop edge is integrated in the same 2D face frame the sampling code
//! uses: the placement is applied first, `origin` (the first sample point of
//! the first loop) is subtracted, then the point is projected onto the
//! orthonormal `(u, v)` plane frame. With
//!
//! ```text
//! A  = ½ ∮ (x dy − y dx)        (signed area)
//! Mx = ½ ∮ x² dy                (∫∫ x dA)
//! My = −½ ∮ y² dx               (∫∫ y dA)
//! Cx = Mx / A,  Cy = My / A
//! ```
//!
//! the centroid is orientation-independent and the loop's area is `|A|`.
//!
//! * `Line { start, end }`: `∮(x dy − y dx) += x0·y1 − x1·y0`,
//!   `∮x² dy += (y1 − y0)(x0² + x0·x1 + x1²)/3`,
//!   `∮y² dx += (x1 − x0)(y0² + y0·y1 + y1²)/3`. For a closed polygon this is
//!   algebraically the same area and centroid as the shoelace sums.
//! * `Circle` / `Arc`: with `x = cx + r cos θ`, `y = cy + r sin θ`, θ from
//!   `θ0` to `θ0 + Δθ` in the 2D frame,
//!
//!   ```text
//!   ∮(x dy − y dx) = cx·r(sinθ1 − sinθ0) − cy·r(cosθ1 − cosθ0) + r²Δθ
//!   ∮x² dy = r[cx²(sinθ1 − sinθ0)
//!              + 2·cx·r(Δθ/2 + (sin2θ1 − sin2θ0)/4)
//!              + r²((sinθ − sin³θ/3)|θ0→θ1)]
//!   ∮y² dx = −r[cy²(cosθ0 − cosθ1)
//!               + 2·cy·r(Δθ/2 − (sin2θ1 − sin2θ0)/4)
//!               + r²((−cosθ + cos³θ/3)|θ0→θ1)]
//!   ```
//!
//!   A full circle with `Δθ = ±2π` gives `A = ±πr²` and `C = (cx, cy)`.
//!
//! The arc sweep comes from [`super::arc_angles`], the same rule the chord
//! sampling uses (counter-clockwise from `start` to `end` about the curve
//! normal). The 2D traversal sign is the placement handedness times the
//! alignment of the mapped curve normal with the face outward normal, so a
//! reflected placement or a reversed face sense turns the 2D traversal the same
//! way the sampled points turn.
//!
//! A loop that mixes `Line`, `Circle` and `Arc` edges is integrated exactly
//! (each edge contributes its own closed form). A loop with an `Unsupported`
//! edge, or a curve the sampling order would have refused, has no exact
//! integral and falls back to the shoelace area and centroid of its sampled
//! polygon. `sample_loop` already refuses an `Unsupported` curve mixed with
//! sampled geometry, so the end-to-end `HOLE FACE` path reaches the fallback
//! only for a loop that is integrated by the helper directly.

use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::{add, arc_angles, dot, frame_from, polygon_area_centroid, scale, sub, AREA_EPSILON};

/// The three signed contour integrals of one loop.
#[derive(Debug, Clone, Copy, Default)]
struct LoopIntegrals {
    /// `∮ (x dy − y dx)`.
    circulation: f64,
    /// `∮ x² dy`.
    x2_dy: f64,
    /// `∮ y² dx`.
    y2_dx: f64,
}

impl LoopIntegrals {
    fn add(&mut self, [circulation, x2_dy, y2_dx]: [f64; 3]) {
        self.circulation += circulation;
        self.x2_dy += x2_dy;
        self.y2_dx += y2_dx;
    }
}

fn finite2(point: [f64; 2]) -> bool {
    point[0].is_finite() && point[1].is_finite()
}

/// Determinant of a row-major 3×3 placement matrix (the sign is the placement
/// handedness: `-1` for a reflection).
fn determinant(matrix: &[[f64; 3]; 3]) -> f64 {
    matrix[0][0] * (matrix[1][1] * matrix[2][2] - matrix[1][2] * matrix[2][1])
        - matrix[0][1] * (matrix[1][0] * matrix[2][2] - matrix[1][2] * matrix[2][0])
        + matrix[0][2] * (matrix[1][0] * matrix[2][1] - matrix[1][1] * matrix[2][0])
}

/// The sign of the 2D traversal of a circular curve in the face frame: the
/// curve runs counter-clockwise about its own `normal`; a reflection reverses
/// the placement handedness and a normal opposite to the face normal reverses
/// the 2D angle. `None` when the mapped normal is not perpendicular to the
/// face plane (the curve does not lie in this face) or the placement is
/// singular, in which case the caller falls back to the sampled polygon.
fn curve_direction_sign(
    normal: Point3,
    placement: BrepPlacement,
    face_normal: Point3,
) -> Option<f64> {
    let mapped = placement.apply_direction(normal);
    let alignment = dot(mapped, face_normal);
    if !alignment.is_finite() || alignment.abs() < 1e-9 {
        return None;
    }
    let det = determinant(&placement.matrix);
    if !det.is_finite() || det == 0.0 {
        return None;
    }
    let handedness = if det < 0.0 { -1.0 } else { 1.0 };
    let facing = if alignment < 0.0 { -1.0 } else { 1.0 };
    Some(handedness * facing)
}

/// One straight edge contribution `[∮(x dy − y dx), ∮x² dy, ∮y² dx]`.
fn line_integrals(p0: [f64; 2], p1: [f64; 2]) -> [f64; 3] {
    let [x0, y0] = p0;
    let [x1, y1] = p1;
    let circulation = x0 * y1 - x1 * y0;
    let x2_dy = (y1 - y0) * (x0 * x0 + x0 * x1 + x1 * x1) / 3.0;
    let y2_dx = (x1 - x0) * (y0 * y0 + y0 * y1 + y1 * y1) / 3.0;
    [circulation, x2_dy, y2_dx]
}

/// One circular edge contribution `[∮(x dy − y dx), ∮x² dy, ∮y² dx]` for
/// `x = cx + r cos θ`, `y = cy + r sin θ`, `θ` from `theta0` to
/// `theta0 + delta` (`delta` signed; `±2π` for a full circle).
fn circular_integrals([cx, cy]: [f64; 2], radius: f64, theta0: f64, delta: f64) -> [f64; 3] {
    let theta1 = theta0 + delta;
    let (sin0, cos0) = (theta0.sin(), theta0.cos());
    let (sin1, cos1) = (theta1.sin(), theta1.cos());
    let sin2_0 = (2.0 * theta0).sin();
    let sin2_1 = (2.0 * theta1).sin();
    let sin_minus_sin3 = |theta: f64| theta.sin() - theta.sin().powi(3) / 3.0;
    let minus_cos_plus_cos3 = |theta: f64| -theta.cos() + theta.cos().powi(3) / 3.0;

    let circulation =
        cx * radius * (sin1 - sin0) - cy * radius * (cos1 - cos0) + radius * radius * delta;
    let x2_dy = radius
        * (cx * cx * (sin1 - sin0)
            + 2.0 * cx * radius * (delta / 2.0 + (sin2_1 - sin2_0) / 4.0)
            + radius * radius * (sin_minus_sin3(theta1) - sin_minus_sin3(theta0)));
    let y2_dx = -radius
        * (cy * cy * (cos0 - cos1)
            + 2.0 * cy * radius * (delta / 2.0 - (sin2_1 - sin2_0) / 4.0)
            + radius * radius * (minus_cos_plus_cos3(theta1) - minus_cos_plus_cos3(theta0)));
    [circulation, x2_dy, y2_dx]
}

/// Integrate every edge of `loop_` exactly in the 2D face frame.
///
/// `None` when any edge cannot be integrated exactly (`Unsupported`, a
/// non-finite placement/point, or a curve that is not a valid circle/arc in
/// this face) or when the accumulated integrals are not finite.
fn exact_integrals(
    loop_: &BrepLoop,
    placement: BrepPlacement,
    origin: Point3,
    u: Point3,
    v: Point3,
    face_normal: Point3,
) -> Option<LoopIntegrals> {
    let map_point = |point: Point3| -> [f64; 2] {
        let world = placement.apply(point);
        let d = sub(world, origin);
        [dot(d, u), dot(d, v)]
    };
    let radius_of = |radius: f64| -> Option<f64> {
        let mapped = radius * placement.scale;
        if mapped.is_finite() && mapped > 0.0 {
            Some(mapped)
        } else {
            None
        }
    };
    let mut integrals = LoopIntegrals::default();
    for curve in &loop_.edges {
        match curve {
            BrepCurve::Line { start, end } => {
                let p0 = map_point(*start);
                let p1 = map_point(*end);
                if !finite2(p0) || !finite2(p1) {
                    return None;
                }
                integrals.add(line_integrals(p0, p1));
            }
            BrepCurve::Circle {
                center,
                normal,
                u_dir,
                radius,
            } => {
                let radius_2d = radius_of(*radius)?;
                let Some(sign) = curve_direction_sign(*normal, placement, face_normal) else {
                    return None;
                };
                let Some((u_c, _v_c, _)) = frame_from(*normal, *u_dir) else {
                    return None;
                };
                let center_2d = map_point(*center);
                let start_2d = map_point(add(*center, scale(u_c, *radius)));
                if !finite2(center_2d) || !finite2(start_2d) {
                    return None;
                }
                let theta0 = (start_2d[1] - center_2d[1]).atan2(start_2d[0] - center_2d[0]);
                let delta = sign * std::f64::consts::TAU;
                if !(theta0.is_finite() && delta.is_finite()) {
                    return None;
                }
                integrals.add(circular_integrals(center_2d, radius_2d, theta0, delta));
            }
            BrepCurve::Arc {
                center,
                normal,
                u_dir,
                radius,
                start,
                end,
            } => {
                let radius_2d = radius_of(*radius)?;
                let Some((u_c, v_c, _)) = frame_from(*normal, *u_dir) else {
                    return None;
                };
                // Same sweep rule as `sample_loop` (counter-clockwise about the
                // curve normal); a failed arc falls back to the sampled polygon.
                let Ok((_from, sweep)) = arc_angles(*center, u_c, v_c, *start, *end) else {
                    return None;
                };
                let Some(sign) = curve_direction_sign(*normal, placement, face_normal) else {
                    return None;
                };
                let center_2d = map_point(*center);
                let start_2d = map_point(*start);
                if !finite2(center_2d) || !finite2(start_2d) {
                    return None;
                }
                let theta0 = (start_2d[1] - center_2d[1]).atan2(start_2d[0] - center_2d[0]);
                let delta = sign * sweep;
                if !(theta0.is_finite() && delta.is_finite()) {
                    return None;
                }
                integrals.add(circular_integrals(center_2d, radius_2d, theta0, delta));
            }
            BrepCurve::Unsupported { .. } => return None,
        }
        if !(integrals.circulation.is_finite()
            && integrals.x2_dy.is_finite()
            && integrals.y2_dx.is_finite())
        {
            return None;
        }
    }
    Some(integrals)
}

/// The orientation-independent area and area centroid of one boundary loop.
///
/// Supported loops (`Line`, `Circle`, `Arc` edges only) use the exact Green
/// theorem integrals. A loop that cannot be integrated exactly falls back to
/// the shoelace area and centroid of the `sampled` 2D polygon. `None` for a
/// zero/degenerate or non-finite area (and for a non-finite centroid), the
/// same refusal contract as [`polygon_area_centroid`].
pub(crate) fn loop_area_centroid(
    loop_: &BrepLoop,
    placement: BrepPlacement,
    origin: Point3,
    u: Point3,
    v: Point3,
    face_normal: Point3,
    sampled: &[[f64; 2]],
) -> Option<(f64, [f64; 2])> {
    let Some(integrals) = exact_integrals(loop_, placement, origin, u, v, face_normal) else {
        return polygon_area_centroid(sampled).map(|(area, centroid)| (area.abs(), centroid));
    };
    let signed_area = 0.5 * integrals.circulation;
    let first_moment_x = 0.5 * integrals.x2_dy;
    let first_moment_y = -0.5 * integrals.y2_dx;
    if !(signed_area.is_finite() && first_moment_x.is_finite() && first_moment_y.is_finite()) {
        return None;
    }
    if signed_area.abs() <= AREA_EPSILON {
        return None;
    }
    let centroid = [first_moment_x / signed_area, first_moment_y / signed_area];
    if !(centroid[0].is_finite() && centroid[1].is_finite()) {
        return None;
    }
    Some((signed_area.abs(), centroid))
}
