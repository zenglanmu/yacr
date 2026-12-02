//! Exact SECTIONPROPS integration for closed, non-rational polynomial splines.
//!
//! A closed non-rational B-spline is piecewise polynomial. On each non-empty knot
//! span the curve and its derivative are polynomials, so the boundary integrals
//! for area / first / second moments and for the half-plane (`area_above`,
//! `moment_above`) are integrated with 16-point Gauss-Legendre quadrature —
//! mathematically exact for the polynomial degrees splines use here (the moment
//! integrands reach degree 4p−1; 16 points are exact through degree 31).
//!
//! Split intersections and derivative extrema are located by dense bracketing +
//! bisection on the exact curve; they are floating-point roots, not sampled
//! polygon vertices. Rational splines and degree-1 splines are not handled here
//! (the caller falls back / uses the polygon path).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_geometry::{NurbsCurve, PlanarMoments};

/// 16-point Gauss-Legendre nodes (positive half) and weights.
const GAUSS_X: [f64; 8] = [
    0.0950125098376374,
    0.2816035507792589,
    0.4580167776572274,
    0.6178762444026438,
    0.755404408355003,
    0.8656312023878318,
    0.9445750230732326,
    0.9894009349916499,
];
const GAUSS_W: [f64; 8] = [
    0.1894506104550685,
    0.1826034150449236,
    0.1691565193950025,
    0.1495959888165767,
    0.1246289712555339,
    0.0951585116824928,
    0.0622535239386479,
    0.0271524594117541,
];

pub(crate) struct SplineLoop {
    curve: NurbsCurve,
    derivative: NurbsCurve,
    spans: Vec<(f64, f64)>,
    /// Sign of the stored-orientation area (normalises half-plane integrals).
    orientation: f64,
}

pub(crate) fn spline_loop(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    frame: WorkPlane,
) -> Option<SplineLoop> {
    if !(2..=7).contains(&degree) {
        return None;
    }
    if control_points.len() != weights.len() || control_points.len() < degree as usize + 1 {
        return None;
    }
    if weights.iter().any(|weight| (weight - 1.0).abs() > 1e-12) {
        return None;
    }
    if knots.len() != control_points.len() + degree as usize + 1 {
        return None;
    }
    let flat: Vec<Point3> = control_points
        .iter()
        .map(|point| {
            let d = Point3 {
                x: point.x - frame.origin.x,
                y: point.y - frame.origin.y,
                z: point.z - frame.origin.z,
            };
            Point3 {
                x: dot3(d, frame.u),
                y: dot3(d, frame.v),
                z: 0.0,
            }
        })
        .collect();
    let curve = NurbsCurve::new(
        degree as usize,
        flat.clone(),
        knots.to_vec(),
        vec![1.0; flat.len()],
    )
    .ok()?;
    let (start, end) = curve.domain();
    if !(start.is_finite() && end.is_finite() && end > start) {
        return None;
    }
    let first = curve.evaluate(start);
    let last = curve.evaluate(end);
    if (first.x - last.x).hypot(first.y - last.y) > 1e-6 {
        return None;
    }
    let p = degree as f64;
    let n = flat.len();
    let mut derivative_points = Vec::with_capacity(n - 1);
    for index in 0..n - 1 {
        let denominator = knots[index + degree as usize + 1] - knots[index + 1];
        if denominator.abs() <= 1e-15 {
            derivative_points.push(Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            });
        } else {
            derivative_points.push(Point3 {
                x: p * (flat[index + 1].x - flat[index].x) / denominator,
                y: p * (flat[index + 1].y - flat[index].y) / denominator,
                z: 0.0,
            });
        }
    }
    let derivative = NurbsCurve::new(
        degree as usize - 1,
        derivative_points,
        knots[1..knots.len() - 1].to_vec(),
        vec![1.0; n - 1],
    )
    .ok()?;
    let mut spans = Vec::new();
    for pair in knots.windows(2) {
        let (a, b) = (pair[0].max(start), pair[1].min(end));
        if b > a + 1e-14 {
            spans.push((a, b));
        }
    }
    if spans.is_empty() {
        return None;
    }
    let mut loop_ = SplineLoop {
        curve,
        derivative,
        spans,
        orientation: 1.0,
    };
    let raw = loop_.raw_moments()?;
    if !(raw.area.is_finite() && raw.area.abs() > 1e-12) {
        return None;
    }
    loop_.orientation = if raw.area < 0.0 { -1.0 } else { 1.0 };
    Some(loop_)
}

impl SplineLoop {
    /// Exact geometric planar moments (positive area; the caller applies parity).
    pub(crate) fn planar_moments(&self) -> Option<PlanarMoments> {
        let raw = self.raw_moments()?;
        Some(PlanarMoments {
            area: raw.area * self.orientation,
            first_x: raw.first_x * self.orientation,
            first_y: raw.first_y * self.orientation,
            second_x: raw.second_x * self.orientation,
            second_y: raw.second_y * self.orientation,
            second_xy: raw.second_xy * self.orientation,
        })
    }

    pub(crate) fn area_above(&self, direction: [f64; 2], split: f64) -> f64 {
        self.orientation * self.half_plane(direction, split).0
    }

    pub(crate) fn moment_above(&self, direction: [f64; 2], split: f64) -> f64 {
        self.orientation * self.half_plane(direction, split).1
    }

    pub(crate) fn extreme(&self, direction: [f64; 2], centroid: [f64; 2]) -> f64 {
        let centroid_d = centroid[0] * direction[0] + centroid[1] * direction[1];
        let mut extreme = 0.0f64;
        for &(a, b) in &self.spans {
            for value in self.span_critical(a, b, direction) {
                extreme = extreme.max((value - centroid_d).abs());
            }
        }
        extreme
    }

    pub(crate) fn bounds(&self, direction: [f64; 2]) -> (f64, f64) {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for &(a, b) in &self.spans {
            for value in self.span_critical(a, b, direction) {
                low = low.min(value);
                high = high.max(value);
            }
        }
        (low, high)
    }

    fn raw_moments(&self) -> Option<PlanarMoments> {
        let mut x_dy = 0.0;
        let mut y_dx = 0.0;
        let mut x2_dy = 0.0;
        let mut y2_dx = 0.0;
        let mut x3_dy = 0.0;
        let mut y3_dx = 0.0;
        let mut x2y_dy = 0.0;
        for &(a, b) in &self.spans {
            let quad = self.integrate_span(a, b, |t| {
                let point = self.curve.evaluate(t);
                let tangent = self.derivative.evaluate(t);
                [
                    point.x * tangent.y,
                    point.y * tangent.x,
                    point.x * point.x * tangent.y,
                    point.y * point.y * tangent.x,
                    point.x * point.x * point.x * tangent.y,
                    point.y * point.y * point.y * tangent.x,
                    point.x * point.x * point.y * tangent.y,
                ]
            });
            x_dy += quad[0];
            y_dx += quad[1];
            x2_dy += quad[2];
            y2_dx += quad[3];
            x3_dy += quad[4];
            y3_dx += quad[5];
            x2y_dy += quad[6];
        }
        Some(PlanarMoments {
            area: 0.5 * (x_dy - y_dx),
            first_x: 0.5 * x2_dy,
            first_y: -0.5 * y2_dx,
            second_x: x3_dy / 3.0,
            second_y: -y3_dx / 3.0,
            second_xy: 0.5 * x2y_dy,
        })
    }

    /// `(area_above, moment_above)` in the curve's stored orientation.
    fn half_plane(&self, direction: [f64; 2], split: f64) -> (f64, f64) {
        let perpendicular = [-direction[1], direction[0]];
        let mut area = 0.0;
        let mut local = 0.0;
        for &(a, b) in &self.spans {
            let mut cuts = vec![a, b];
            let samples = 64;
            let mut previous = self.q(a, direction) - split;
            for index in 1..=samples {
                let t = a + (b - a) * index as f64 / samples as f64;
                let value = self.q(t, direction) - split;
                if previous == 0.0 {
                    cuts.push(t - (b - a) / samples as f64);
                }
                if previous * value < 0.0 {
                    cuts.push(self.root_between(direction, split, t - (b - a) / samples as f64, t));
                }
                previous = value;
            }
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|x, y| (*x - *y).abs() <= 1e-13);
            for pair in cuts.windows(2) {
                let (t0, t1) = (pair[0], pair[1]);
                if t1 <= t0 {
                    continue;
                }
                let mid = 0.5 * (t0 + t1);
                if self.q(mid, direction) - split < 0.0 {
                    continue;
                }
                let quad = self.integrate_span(t0, t1, |t| {
                    let point = self.curve.evaluate(t);
                    let tangent = self.derivative.evaluate(t);
                    let u = point.x * direction[0] + point.y * direction[1] - split;
                    let v = point.x * perpendicular[0] + point.y * perpendicular[1];
                    let du = tangent.x * direction[0] + tangent.y * direction[1];
                    let dv = tangent.x * perpendicular[0] + tangent.y * perpendicular[1];
                    [0.5 * (u * dv - v * du), 0.5 * u * u * dv]
                });
                area += quad[0];
                local += quad[1];
            }
        }
        (area, local + split * area)
    }

    fn q(&self, t: f64, direction: [f64; 2]) -> f64 {
        let point = self.curve.evaluate(t);
        point.x * direction[0] + point.y * direction[1]
    }

    fn root_between(&self, direction: [f64; 2], split: f64, mut low: f64, mut high: f64) -> f64 {
        let mut f_low = self.q(low, direction) - split;
        for _ in 0..80 {
            let mid = 0.5 * (low + high);
            let f_mid = self.q(mid, direction) - split;
            if f_low * f_mid <= 0.0 {
                high = mid;
            } else {
                low = mid;
                f_low = f_mid;
            }
        }
        0.5 * (low + high)
    }

    /// Values at a span's endpoints and at every derivative zero.
    fn span_critical(&self, a: f64, b: f64, direction: [f64; 2]) -> Vec<f64> {
        let mut values = vec![self.q(a, direction), self.q(b, direction)];
        let samples = 48;
        let mut previous = self.q_derivative(a, direction);
        let mut previous_t = a;
        for index in 1..=samples {
            let t = a + (b - a) * index as f64 / samples as f64;
            let value = self.q_derivative(t, direction);
            if previous * value < 0.0 {
                let root = self.root_derivative_between(direction, previous_t, t);
                values.push(self.q(root, direction));
            } else if value.abs() <= 1e-12 {
                values.push(self.q(t, direction));
            }
            previous = value;
            previous_t = t;
        }
        values
    }

    fn q_derivative(&self, t: f64, direction: [f64; 2]) -> f64 {
        let tangent = self.derivative.evaluate(t);
        tangent.x * direction[0] + tangent.y * direction[1]
    }

    fn root_derivative_between(&self, direction: [f64; 2], mut low: f64, mut high: f64) -> f64 {
        let mut f_low = self.q_derivative(low, direction);
        for _ in 0..60 {
            let mid = 0.5 * (low + high);
            let f_mid = self.q_derivative(mid, direction);
            if f_low * f_mid <= 0.0 {
                high = mid;
            } else {
                low = mid;
                f_low = f_mid;
            }
        }
        0.5 * (low + high)
    }

    fn integrate_span<const N: usize>(
        &self,
        a: f64,
        b: f64,
        f: impl Fn(f64) -> [f64; N],
    ) -> [f64; N] {
        let mid = 0.5 * (a + b);
        let half = 0.5 * (b - a);
        let mut total = [0.0f64; N];
        for index in 0..8 {
            let x = GAUSS_X[index];
            let w = GAUSS_W[index];
            let left = f(mid - half * x);
            let right = f(mid + half * x);
            for component in 0..N {
                total[component] += half * w * (left[component] + right[component]);
            }
        }
        total
    }
}

fn dot3(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
