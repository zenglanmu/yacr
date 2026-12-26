//! Exact point-to-boundary distance for the `HOLE FACE` hole-circle fit.
//!
//! Ring simplicity, inner-loop nesting, outer/inner classification, point
//! containment and cross-ring edge intersection are exact on the true curves
//! in `face_intersect`/`face_inside` with a sampled-polygon fallback; the
//! distance from the hole centre to the boundary is refined here. For every
//! `Line`/`Circle`/`Arc` edge the true curve distance is used:
//!
//! * `Line { start, end }`: the exact 2D point-to-segment distance (identical
//!   to the sampled polygon edge distance for a straight edge);
//! * `Circle { center, radius, .. }`: the projected circle centre and radius
//!   (`radius × placement.scale`), distance `| |p − c| − r |`;
//! * `Arc { center, normal, u_dir, radius, start, end }`: the angular range is
//!   the same one `sample_loop` and the exact area integral use
//!   ([`super::arc_angles`] for the sweep in the curve frame and
//!   [`super::face_area::curve_direction_sign`] for the 2D traversal sign). A
//!   point whose 2D angle falls inside the sweep is measured radially as
//!   `| |p − c| − r |`; a point outside the sweep is measured to the nearer arc
//!   endpoint. A point at the arc centre is `r` from the whole arc.
//!
//! The 2D face frame is the one `face_region` and `face_area` share: apply the
//! placement, subtract `origin` and project onto the orthonormal `(u, v)`
//! plane frame.
//!
//! A loop containing an `Unsupported` edge, a circle/arc whose mapped normal is
//! not aligned with the face normal (the projection is not a circle), a
//! degenerate placement/radius/arc, or a non-finite result has no exact
//! distance: `exact_distance_to_loop` returns `None` and the whole loop falls
//! back to its sampled polygon edge distance ([`loop_clearance`]), matching
//! the area/centroid fallback in `face_area`.

use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::face_area::curve_direction_sign;
use super::{arc_angles, dot, frame_from, point_to_segment, sub};

/// One 2D face frame: the placement, the projection origin and the orthonormal
/// `(u, v)` in-plane axes (with `normal` the face outward normal).
#[derive(Debug, Clone, Copy)]
pub(crate) struct FaceFrame {
    pub(crate) placement: BrepPlacement,
    pub(crate) origin: Point3,
    pub(crate) u: Point3,
    pub(crate) v: Point3,
    pub(crate) normal: Point3,
}

fn finite2(point: [f64; 2]) -> bool {
    point[0].is_finite() && point[1].is_finite()
}

/// Map one 3D point into the face's 2D frame (also used by `face_inside`).
pub(crate) fn map_point(point: Point3, frame: FaceFrame) -> [f64; 2] {
    let world = frame.placement.apply(point);
    let d = sub(world, frame.origin);
    [dot(d, frame.u), dot(d, frame.v)]
}

/// The radius after the placement's uniform scale, or `None` when it is not a
/// usable positive finite radius (also used by `face_inside`).
pub(crate) fn map_radius(radius: f64, frame: FaceFrame) -> Option<f64> {
    let mapped = radius * frame.placement.scale;
    (mapped.is_finite() && mapped > 0.0).then_some(mapped)
}

/// The distance from `point` to one curve in the face frame.
///
/// `None` when the curve cannot be measured exactly in this face (see the
/// module docs); the caller then falls back to the sampled polygon for the
/// whole loop.
fn distance_to_curve(curve: &BrepCurve, frame: FaceFrame, point: [f64; 2]) -> Option<f64> {
    match curve {
        BrepCurve::Line { start, end } => {
            let start_2d = map_point(*start, frame);
            let end_2d = map_point(*end, frame);
            if !finite2(start_2d) || !finite2(end_2d) {
                return None;
            }
            let distance = point_to_segment(point, start_2d, end_2d);
            distance.is_finite().then_some(distance)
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
            // exact area integral).
            curve_direction_sign(*normal, frame.placement, frame.normal)?;
            let center_2d = map_point(*center, frame);
            if !finite2(center_2d) {
                return None;
            }
            let dx = point[0] - center_2d[0];
            let dy = point[1] - center_2d[1];
            let rho = (dx * dx + dy * dy).sqrt();
            // A point at the centre gives |0 − r| = r naturally.
            let distance = (rho - radius_2d).abs();
            distance.is_finite().then_some(distance)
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
            // Same sweep rule as chord sampling and the exact area integral.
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
            let dx = point[0] - center_2d[0];
            let dy = point[1] - center_2d[1];
            let rho = (dx * dx + dy * dy).sqrt();
            if !rho.is_finite() {
                return None;
            }
            if rho == 0.0 {
                // Every point of the arc is `radius` from its centre.
                return Some(radius_2d);
            }
            let theta0 = (start_2d[1] - center_2d[1]).atan2(start_2d[0] - center_2d[0]);
            let theta = dy.atan2(dx);
            if !(theta0.is_finite() && theta.is_finite()) {
                return None;
            }
            let delta = sign * sweep;
            // Angular travel from the arc start to `point` in the arc's 2D
            // traversal direction, normalized into [0, 2π).
            let progress = if delta >= 0.0 {
                (theta - theta0).rem_euclid(std::f64::consts::TAU)
            } else {
                (theta0 - theta).rem_euclid(std::f64::consts::TAU)
            };
            let distance = if progress <= sweep {
                (rho - radius_2d).abs()
            } else {
                let start_distance =
                    ((point[0] - start_2d[0]).powi(2) + (point[1] - start_2d[1]).powi(2)).sqrt();
                let end_distance =
                    ((point[0] - end_2d[0]).powi(2) + (point[1] - end_2d[1]).powi(2)).sqrt();
                start_distance.min(end_distance)
            };
            distance.is_finite().then_some(distance)
        }
        BrepCurve::Unsupported { .. } => None,
    }
}

/// The exact distance from `point` to every edge of `loop_`.
///
/// `None` when the loop is empty or any edge cannot be measured exactly in
/// this face (`Unsupported`, a curve whose projection is not a circle in the
/// face plane, a degenerate placement/radius/arc, or a non-finite result).
/// The caller then falls back to the sampled polygon distance for the whole
/// loop.
pub(crate) fn exact_distance_to_loop(
    loop_: &BrepLoop,
    frame: FaceFrame,
    point: [f64; 2],
) -> Option<f64> {
    if loop_.edges.is_empty() {
        return None;
    }
    let mut nearest = f64::INFINITY;
    for curve in &loop_.edges {
        let distance = distance_to_curve(curve, frame, point)?;
        if distance < nearest {
            nearest = distance;
        }
    }
    nearest.is_finite().then_some(nearest)
}

/// The distance from `point` to the edges of one sampled polygon ring (the
/// pre-existing sampled-polygon fit rule; also the fallback for a loop without
/// an exact distance).
pub(crate) fn sampled_distance_to_loop(point: [f64; 2], ring: &[[f64; 2]]) -> f64 {
    if ring.is_empty() {
        return f64::INFINITY;
    }
    let mut nearest = f64::INFINITY;
    for index in 0..ring.len() {
        let distance = point_to_segment(point, ring[index], ring[(index + 1) % ring.len()]);
        if distance < nearest {
            nearest = distance;
        }
    }
    nearest
}

/// The clearance used by the hole-circle fit: the exact curve distance when
/// the loop can be measured exactly in the face, otherwise the distance to its
/// sampled polygon edges.
pub(crate) fn loop_clearance(
    loop_: &BrepLoop,
    frame: FaceFrame,
    point: [f64; 2],
    sampled: &[[f64; 2]],
) -> f64 {
    exact_distance_to_loop(loop_, frame, point)
        .unwrap_or_else(|| sampled_distance_to_loop(point, sampled))
}
