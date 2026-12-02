//! Exact extreme-fibre and plastic-modulus integration for HATCH boundary loops.
//!
//! Every boundary edge is a straight line, a circular arc, or an elliptical arc.
//! Splitting that boundary against the centroidal/equal-area line `q = split` and
//! integrating the kept halves analytically gives `A_above` and `∫ q dA` above the
//! line; the split segment itself contributes nothing because `q − split = 0` on
//! it. From those two quantities the plastic modulus is
//!
//! `Z = 2·M_above + split·(A_total − 2·A_above) − M_total`.
//!
//! The same boundary integrals give the exact area/first/second moments of the
//! loop (used when the source edges are analytic but the stored points were
//! sampled). Loops carry a `weight` (`+1` outer, `-1` hole, times the stored
//! winding sign) so a holed hatch subtracts its island exactly.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::BoundaryEdge;
use cad_geometry::{bulged_ring_moments, PlanarMoments};

/// One exact boundary loop (in whatever frame its segments were built).
pub(crate) struct ArcLoop {
    segments: Vec<Segment>,
    /// `+1` for an outer loop, `-1` for a hole, times the stored winding sign.
    weight: f64,
}

enum Segment {
    Line {
        a: [f64; 2],
        b: [f64; 2],
    },
    /// `p(θ) = center + a·cosθ + b·sinθ`, θ from `start` to `start + sweep`.
    Arc {
        center: [f64; 2],
        a: [f64; 2],
        b: [f64; 2],
        start: f64,
        sweep: f64,
    },
}

/// Build one exact loop from its frame points/bulges and parity weight.
///
/// Returns `None` for a degenerate chord or non-finite input (the caller then
/// keeps the sampled outline rather than guessing).
pub(crate) fn arc_loop(points: &[[f64; 2]], bulges: &[f64], parity: f64) -> Option<ArcLoop> {
    if points.len() < 3 || parity == 0.0 {
        return None;
    }
    let bulges_owned;
    let bulges = if bulges.is_empty() {
        bulges_owned = vec![0.0; points.len()];
        bulges_owned.as_slice()
    } else if bulges.len() == points.len() {
        bulges
    } else {
        return None;
    };
    if points
        .iter()
        .any(|point| !point[0].is_finite() || !point[1].is_finite())
        || bulges.iter().any(|bulge| !bulge.is_finite())
    {
        return None;
    }
    let moments = bulged_ring_moments(points, bulges)?;
    if !moments.area.is_finite() || moments.area == 0.0 {
        return None;
    }
    let mut segments = Vec::with_capacity(points.len());
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        let bulge = bulges[index];
        if bulge == 0.0 {
            if (a[0] - b[0]).hypot(a[1] - b[1]) <= 1e-12 {
                return None;
            }
            segments.push(Segment::Line { a, b });
            continue;
        }
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let chord = dx.hypot(dy);
        if !(chord.is_finite() && chord > 0.0) {
            return None;
        }
        let theta = 4.0 * bulge.atan();
        let half = theta * 0.5;
        let sagitta = bulge * chord * 0.5;
        let radius = (chord * chord * 0.25 + sagitta * sagitta) / (2.0 * sagitta.abs());
        if !(radius.is_finite() && radius > 0.0) {
            return None;
        }
        let direction = [dx / chord, dy / chord];
        let left = [-direction[1], direction[0]];
        let side = if bulge > 0.0 { 1.0 } else { -1.0 };
        let apex = [-left[0] * side, -left[1] * side];
        let center = [
            (a[0] + b[0]) * 0.5 - apex[0] * radius * half.cos(),
            (a[1] + b[1]) * 0.5 - apex[1] * radius * half.cos(),
        ];
        if !center[0].is_finite() || !center[1].is_finite() {
            return None;
        }
        let start = (a[1] - center[1]).atan2(a[0] - center[0]);
        segments.push(Segment::Arc {
            center,
            a: [radius, 0.0],
            b: [0.0, radius],
            start,
            sweep: theta,
        });
    }
    Some(ArcLoop {
        segments,
        weight: if moments.area < 0.0 { -parity } else { parity },
    })
}

/// Build a loop from analytic HATCH source edges (line / circular / elliptical).
pub(crate) fn from_edges(edges: &[BoundaryEdge], parity: f64) -> Option<ArcLoop> {
    if edges.is_empty() || !parity.is_finite() || parity == 0.0 {
        return None;
    }
    let mut segments = Vec::with_capacity(edges.len());
    for edge in edges {
        match edge {
            BoundaryEdge::Line { start, end } => {
                if !start[0].is_finite()
                    || !start[1].is_finite()
                    || !end[0].is_finite()
                    || !end[1].is_finite()
                    || (start[0] - end[0]).hypot(start[1] - end[1]) <= 1e-12
                {
                    return None;
                }
                segments.push(Segment::Line { a: *start, b: *end });
            }
            BoundaryEdge::CircularArc {
                center,
                radius,
                start_angle,
                end_angle,
                ccw,
            } => {
                if !center[0].is_finite()
                    || !center[1].is_finite()
                    || !radius.is_finite()
                    || *radius <= 0.0
                    || !start_angle.is_finite()
                    || !end_angle.is_finite()
                {
                    return None;
                }
                let sweep = boundary_sweep(*start_angle, *end_angle);
                if sweep <= 1e-12 {
                    return None;
                }
                let (start, sweep) = if *ccw {
                    (*start_angle, sweep)
                } else {
                    (-*start_angle, -sweep)
                };
                segments.push(Segment::Arc {
                    center: *center,
                    a: [*radius, 0.0],
                    b: [0.0, *radius],
                    start,
                    sweep,
                });
            }
            BoundaryEdge::EllipticArc {
                center,
                major_axis,
                ratio,
                start_angle,
                end_angle,
                ccw,
            } => {
                if !center[0].is_finite()
                    || !center[1].is_finite()
                    || !major_axis[0].is_finite()
                    || !major_axis[1].is_finite()
                    || !ratio.is_finite()
                    || *ratio <= 0.0
                    || !start_angle.is_finite()
                    || !end_angle.is_finite()
                {
                    return None;
                }
                let major_len = major_axis[0].hypot(major_axis[1]);
                if !(major_len.is_finite() && major_len > 1e-12) {
                    return None;
                }
                let u = [major_axis[0] / major_len, major_axis[1] / major_len];
                let minor = [-u[1] * major_len * ratio, u[0] * major_len * ratio];
                let sweep = boundary_sweep(*start_angle, *end_angle);
                if sweep <= 1e-12 {
                    return None;
                }
                let (start, sweep) = if *ccw {
                    (*start_angle, sweep)
                } else {
                    (-*start_angle, -sweep)
                };
                segments.push(Segment::Arc {
                    center: *center,
                    a: *major_axis,
                    b: minor,
                    start,
                    sweep,
                });
            }
            BoundaryEdge::Spline { .. } => return None,
        }
    }
    let area = raw_signed_area(&segments);
    if !(area.is_finite() && area.abs() > 1e-12) {
        return None;
    }
    Some(ArcLoop {
        segments,
        weight: if area < 0.0 { -parity } else { parity },
    })
}

impl ArcLoop {
    /// Map every point and axis vector (e.g. hatch plane → selection frame).
    pub(crate) fn map(
        &mut self,
        point: impl Fn([f64; 2]) -> [f64; 2],
        vector: impl Fn([f64; 2]) -> [f64; 2],
    ) {
        for segment in &mut self.segments {
            match segment {
                Segment::Line { a, b } => {
                    *a = point(*a);
                    *b = point(*b);
                }
                Segment::Arc { center, a, b, .. } => {
                    *center = point(*center);
                    *a = vector(*a);
                    *b = vector(*b);
                }
            }
        }
    }

    /// Recompute the winding weight after mapping (a frame reflection flips it).
    pub(crate) fn set_parity(&mut self, parity: f64) -> Option<()> {
        let area = raw_signed_area(&self.segments);
        if !(area.is_finite() && area.abs() > 1e-12) || !parity.is_finite() || parity == 0.0 {
            return None;
        }
        self.weight = if area < 0.0 { -parity } else { parity };
        Some(())
    }

    /// Exact planar moments of the region (parity-signed, in loop coordinates).
    pub(crate) fn planar_moments(&self) -> Option<PlanarMoments> {
        let raw = raw_moments(&self.segments)?;
        Some(PlanarMoments {
            area: self.weight * raw.area,
            first_x: self.weight * raw.first_x,
            first_y: self.weight * raw.first_y,
            second_x: self.weight * raw.second_x,
            second_y: self.weight * raw.second_y,
            second_xy: self.weight * raw.second_xy,
        })
    }

    /// Exact area above `split` along `direction`, signed by the loop weight.
    pub(crate) fn area_above(&self, direction: [f64; 2], split: f64) -> f64 {
        self.weight * above_integrals(self, direction, split).0
    }

    /// Exact `∫ q dA` above `split` along `direction`, signed by the loop weight.
    pub(crate) fn moment_above(&self, direction: [f64; 2], split: f64) -> f64 {
        let (area, local) = above_integrals(self, direction, split);
        self.weight * (local + split * area)
    }

    /// Largest `|(p − centroid)·direction|` over this loop boundary.
    pub(crate) fn extreme(&self, direction: [f64; 2], centroid: [f64; 2]) -> f64 {
        self.segments
            .iter()
            .map(|segment| segment_extreme(segment, direction, centroid))
            .fold(0.0f64, f64::max)
    }

    /// Projection bounds of this loop boundary along `direction`.
    pub(crate) fn bounds(&self, direction: [f64; 2]) -> (f64, f64) {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for segment in &self.segments {
            let (min, max) = segment_bounds(segment, direction);
            low = low.min(min);
            high = high.max(max);
        }
        (low, high)
    }
}

fn boundary_sweep(start: f64, end: f64) -> f64 {
    let raw = end - start;
    let mut sweep = raw.rem_euclid(std::f64::consts::TAU);
    if sweep.abs() <= 1e-9 && raw.abs() > 1e-9 {
        sweep = std::f64::consts::TAU;
    }
    sweep
}

fn segment_extreme(segment: &Segment, direction: [f64; 2], centroid: [f64; 2]) -> f64 {
    match segment {
        Segment::Line { a, b } => {
            let qa = dot2(*a, direction) - dot2(centroid, direction);
            let qb = dot2(*b, direction) - dot2(centroid, direction);
            qa.abs().max(qb.abs())
        }
        Segment::Arc {
            center,
            a,
            b,
            start,
            sweep,
        } => {
            let au = dot2(*a, direction);
            let bu = dot2(*b, direction);
            let support = au.hypot(bu);
            let phi = bu.atan2(au);
            let center_q = dot2(*center, direction) - dot2(centroid, direction);
            let mut extreme = 0.0f64;
            let mut consider = |angle: f64| {
                let q = center_q + support * (angle - phi).cos();
                extreme = extreme.max(q.abs());
            };
            consider(*start);
            consider(start + sweep);
            if angle_inside(phi, *start, *sweep) {
                consider(phi);
            }
            if angle_inside(phi + std::f64::consts::PI, *start, *sweep) {
                consider(phi + std::f64::consts::PI);
            }
            extreme
        }
    }
}

fn segment_bounds(segment: &Segment, direction: [f64; 2]) -> (f64, f64) {
    match segment {
        Segment::Line { a, b } => {
            let qa = dot2(*a, direction);
            let qb = dot2(*b, direction);
            (qa.min(qb), qa.max(qb))
        }
        Segment::Arc {
            center,
            a,
            b,
            start,
            sweep,
        } => {
            let au = dot2(*a, direction);
            let bu = dot2(*b, direction);
            let support = au.hypot(bu);
            let phi = bu.atan2(au);
            let center_q = dot2(*center, direction);
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            let mut consider = |angle: f64| {
                let q = center_q + support * (angle - phi).cos();
                min = min.min(q);
                max = max.max(q);
            };
            consider(*start);
            consider(start + sweep);
            if angle_inside(phi, *start, *sweep) {
                consider(phi);
            }
            if angle_inside(phi + std::f64::consts::PI, *start, *sweep) {
                consider(phi + std::f64::consts::PI);
            }
            (min, max)
        }
    }
}

/// Raw `(area, ∫(q−split) dA)` above `split`, in the loop's stored orientation.
fn above_integrals(loop_: &ArcLoop, direction: [f64; 2], split: f64) -> (f64, f64) {
    let mut area = 0.0;
    let mut local = 0.0;
    for segment in &loop_.segments {
        let (a, l) = match segment {
            Segment::Line { a, b } => line_above(*a, *b, direction, split),
            Segment::Arc {
                center,
                a,
                b,
                start,
                sweep,
            } => arc_above(*center, *a, *b, *start, *sweep, direction, split),
        };
        area += a;
        local += l;
    }
    (area, local)
}

fn line_above(a: [f64; 2], b: [f64; 2], direction: [f64; 2], split: f64) -> (f64, f64) {
    let u0 = dot2(a, direction) - split;
    let u1 = dot2(b, direction) - split;
    let v0 = dot2(a, perp(direction));
    let v1 = dot2(b, perp(direction));
    let du = u1 - u0;
    let dv = v1 - v0;
    let mut cuts = vec![0.0f64, 1.0];
    if du.abs() > 1e-15 {
        let t = -u0 / du;
        if t > 0.0 && t < 1.0 {
            cuts.push(t);
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() <= 1e-15);
    let mut area = 0.0;
    let mut local = 0.0;
    for pair in cuts.windows(2) {
        let (ta, tb) = (pair[0], pair[1]);
        let mid = 0.5 * (ta + tb);
        if u0 + du * mid < 0.0 {
            continue;
        }
        area += 0.5 * (u0 * dv - v0 * du) * (tb - ta);
        local += 0.5
            * dv
            * (u0 * u0 * (tb - ta)
                + u0 * du * (tb * tb - ta * ta)
                + du * du * (tb * tb * tb - ta * ta * ta) / 3.0);
    }
    (area, local)
}

#[allow(clippy::too_many_arguments)]
fn arc_above(
    center: [f64; 2],
    a: [f64; 2],
    b: [f64; 2],
    start: f64,
    sweep: f64,
    direction: [f64; 2],
    split: f64,
) -> (f64, f64) {
    let au = dot2(a, direction);
    let bu = dot2(b, direction);
    let av = dot2(a, perp(direction));
    let bv = dot2(b, perp(direction));
    let cu = dot2(center, direction) - split;
    let cv = dot2(center, perp(direction));
    let support = au.hypot(bu);
    if support <= 1e-15 {
        return (0.0, 0.0);
    }
    let phi = bu.atan2(au);
    let ratio = (-cu / support).clamp(-1.0, 1.0);
    let base = ratio.acos();
    let mut cuts = vec![0.0f64, 1.0];
    for candidate in [phi + base, phi - base] {
        for k in -2..=2 {
            let angle = candidate + k as f64 * std::f64::consts::TAU;
            let t = (angle - start) / sweep;
            if t > 1e-12 && t < 1.0 - 1e-12 {
                cuts.push(t);
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
    let a1 = cu * bv - cv * bu;
    let a2 = -cu * av + cv * au;
    let d = au * bv - av * bu;
    let u_poly = poly_linear(cu, au, bu);
    let u2 = poly_mul(&u_poly, &u_poly);
    let dv_poly = poly_linear(0.0, bv, -av);
    let u2_dv = poly_mul(&u2, &dv_poly);
    let mut area = 0.0;
    let mut local = 0.0;
    for pair in cuts.windows(2) {
        let (ta, tb) = (pair[0], pair[1]);
        let mid = 0.5 * (ta + tb);
        let mid_angle = start + sweep * mid;
        if cu + support * (mid_angle - phi).cos() < 0.0 {
            continue;
        }
        let theta_a = start + sweep * ta;
        let theta_b = start + sweep * tb;
        let delta = theta_b - theta_a;
        area += 0.5
            * (a1 * (theta_b.sin() - theta_a.sin()) - a2 * (theta_b.cos() - theta_a.cos())
                + d * delta);
        local += 0.5 * integrate_poly(&u2_dv, theta_a, theta_b);
    }
    (area, local)
}

// --- exact boundary moments -------------------------------------------------

/// Raw (stored-orientation) signed area of the segments.
fn raw_signed_area(segments: &[Segment]) -> f64 {
    let mut area = 0.0;
    for segment in segments {
        match segment {
            Segment::Line { a, b } => {
                area += 0.5 * (a[0] * b[1] - b[0] * a[1]);
            }
            Segment::Arc {
                center,
                a,
                b,
                start,
                sweep,
            } => {
                let a1 = center[0] * b[1] - center[1] * b[0];
                let a2 = -center[0] * a[1] + center[1] * a[0];
                let d = a[0] * b[1] - a[1] * b[0];
                let theta_b = start + sweep;
                area += 0.5
                    * (a1 * (theta_b.sin() - start.sin()) - a2 * (theta_b.cos() - start.cos())
                        + d * sweep);
            }
        }
    }
    area
}

/// Raw boundary integrals for line/arc segments in their stored orientation.
fn raw_moments(segments: &[Segment]) -> Option<PlanarMoments> {
    let mut x_dy = 0.0;
    let mut y_dx = 0.0;
    let mut x2_dy = 0.0;
    let mut y2_dx = 0.0;
    let mut x3_dy = 0.0;
    let mut y3_dx = 0.0;
    let mut x2y_dy = 0.0;
    for segment in segments {
        match segment {
            Segment::Line { a, b } => {
                let x0 = a[0];
                let y0 = a[1];
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                x_dy += dy * (x0 + dx * 0.5);
                x2_dy += dy * (x0 * x0 + x0 * dx + dx * dx / 3.0);
                x3_dy +=
                    dy * (x0 * x0 * x0 + 1.5 * x0 * x0 * dx + x0 * dx * dx + dx * dx * dx / 4.0);
                y_dx += dx * (y0 + dy * 0.5);
                y2_dx += dx * (y0 * y0 + y0 * dy + dy * dy / 3.0);
                y3_dx +=
                    dx * (y0 * y0 * y0 + 1.5 * y0 * y0 * dy + y0 * dy * dy + dy * dy * dy / 4.0);
                x2y_dy += dy
                    * (x0 * x0 * y0
                        + (x0 * x0 * dy + 2.0 * x0 * dx * y0) / 2.0
                        + (2.0 * x0 * dx * dy + dx * dx * y0) / 3.0
                        + dx * dx * dy / 4.0);
            }
            Segment::Arc {
                center,
                a,
                b,
                start,
                sweep,
            } => {
                let x = poly_linear(center[0], a[0], b[0]);
                let y = poly_linear(center[1], a[1], b[1]);
                let dx = poly_linear(0.0, b[0], -a[0]);
                let dy = poly_linear(0.0, b[1], -a[1]);
                let x2 = poly_mul(&x, &x);
                let y2 = poly_mul(&y, &y);
                let x3 = poly_mul(&x2, &x);
                let y3 = poly_mul(&y2, &y);
                let theta_a = *start;
                let theta_b = start + sweep;
                x_dy += integrate_poly(&poly_mul(&x, &dy), theta_a, theta_b);
                y_dx += integrate_poly(&poly_mul(&y, &dx), theta_a, theta_b);
                x2_dy += integrate_poly(&poly_mul(&x2, &dy), theta_a, theta_b);
                y2_dx += integrate_poly(&poly_mul(&y2, &dx), theta_a, theta_b);
                x3_dy += integrate_poly(&poly_mul(&x3, &dy), theta_a, theta_b);
                y3_dx += integrate_poly(&poly_mul(&y3, &dx), theta_a, theta_b);
                x2y_dy += integrate_poly(&poly_mul(&poly_mul(&x2, &y), &dy), theta_a, theta_b);
            }
        }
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

// --- trigonometric polynomial integration ----------------------------------

type Poly = Vec<(u8, u8, f64)>;

fn poly_linear(c: f64, a: f64, b: f64) -> Poly {
    vec![(0, 0, c), (1, 0, a), (0, 1, b)]
}

fn poly_mul(left: &Poly, right: &Poly) -> Poly {
    let mut terms: Vec<(u8, u8, f64)> = Vec::new();
    for &(i, j, ci) in left {
        for &(k, l, ck) in right {
            let (ii, jj) = (i + k, j + l);
            if let Some(entry) = terms.iter_mut().find(|(ei, ej, _)| *ei == ii && *ej == jj) {
                entry.2 += ci * ck;
            } else {
                terms.push((ii, jj, ci * ck));
            }
        }
    }
    terms
}

fn integrate_poly(poly: &Poly, a: f64, b: f64) -> f64 {
    poly.iter()
        .map(|&(i, j, c)| c * (trig_antiderivative(i, j, b) - trig_antiderivative(i, j, a)))
        .sum()
}

fn trig_antiderivative(i: u8, j: u8, t: f64) -> f64 {
    match (i, j) {
        (0, 0) => t,
        (1, 0) => t.sin(),
        (0, 1) => -t.cos(),
        (2, 0) => t * 0.5 + (2.0 * t).sin() * 0.25,
        (1, 1) => t.sin().powi(2) * 0.5,
        (0, 2) => t * 0.5 - (2.0 * t).sin() * 0.25,
        (3, 0) => t.sin() - t.sin().powi(3) / 3.0,
        (2, 1) => -t.cos().powi(3) / 3.0,
        (1, 2) => t.sin().powi(3) / 3.0,
        (0, 3) => -t.cos() + t.cos().powi(3) / 3.0,
        (4, 0) => 3.0 * t / 8.0 + (2.0 * t).sin() / 4.0 + (4.0 * t).sin() / 32.0,
        (3, 1) => -t.cos().powi(4) / 4.0,
        (2, 2) => t / 8.0 - (4.0 * t).sin() / 32.0,
        (1, 3) => t.sin().powi(4) / 4.0,
        (0, 4) => 3.0 * t / 8.0 - (2.0 * t).sin() / 4.0 + (4.0 * t).sin() / 32.0,
        _ => 0.0,
    }
}

fn angle_inside(angle: f64, start: f64, sweep: f64) -> bool {
    if sweep == 0.0 {
        return false;
    }
    let mut delta = (angle - start) % std::f64::consts::TAU;
    if sweep >= 0.0 {
        if delta < 0.0 {
            delta += std::f64::consts::TAU;
        }
        delta <= sweep + 1e-12
    } else {
        delta = (start - angle) % std::f64::consts::TAU;
        if delta < 0.0 {
            delta += std::f64::consts::TAU;
        }
        delta <= -sweep + 1e-12
    }
}

fn dot2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn perp(direction: [f64; 2]) -> [f64; 2] {
    [-direction[1], direction[0]]
}
