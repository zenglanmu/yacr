//! Model source expansion for `DETAILVIEW`: top-model entities outside the
//! drawing-copy layers, with `Body3d` sources expanded into exact B-rep edges.
//!
//! Body CIRCLE/ARC edges in the model XY plane (±Z normal) keep the exact /
//! sampled paths of `Copies::add`; a −Z ARC is re-expressed in the +Z frame.
//! Body CIRCLE/ARC edges in other planes are projected onto model XY: the
//! world circle/arc is sampled in `arbitrary_axis(normal)`'s `(u, v)` frame
//! and the `(x, y)` samples become a polyline clipped by the detail boundary
//! (`Copies::add_sampled_curve`, counted once by `drawing.detail_approx` when
//! any chord survives). An edge-on circle/arc projects to a line; it is still
//! sampled and counted. Body LINE edges clip by their XY projection.

use cad_db::DrawingDatabase;
use cad_domain::{Point3, SemanticGeometry, SpaceId};

use crate::app_drawing_detail::Boundary;
use crate::app_drawing_detail_curves::{
    is_model_source_layer, Copies, ARC_SEGMENT_CAP, CIRCLE_SEGMENTS,
};
use crate::app_drawing_view_body::{expand_source_with_stats, SourceExpansionStats};

/// Normal tolerance for the model XY plane (the same value `DETAILVIEW` uses
/// for its ellipse/spline source checks).
const XY_TOLERANCE: f64 = 1e-9;

/// Smallest usable edge normal length for projection (same guard as the
/// B-rep edge conversion in `app_drawing_view_body`).
const MIN_NORMAL_LENGTH: f64 = 1e-12;

/// Full-turn threshold for projected body arcs (same `1e-9` rule as the
/// XY-plane `arc_segments`).
const FULL_TURN_MARGIN: f64 = 1e-9;

/// Add every top-model `DETAILVIEW` source: model-space entities outside the
/// drawing-copy layers, with `Body3d` sources expanded into exact B-rep edges.
/// Returns the expansion counts (unavailable bodies, skipped exact edges) so
/// the caller can diagnose what was not projected.
pub(crate) fn add_model_sources(
    drawing: &DrawingDatabase,
    boundary: &Boundary,
    copies: &mut Copies,
) -> SourceExpansionStats {
    let mut stats = SourceExpansionStats::default();
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model || !is_model_source_layer(drawing, entity.layer) {
            continue;
        }
        let body = matches!(entity.geometry, SemanticGeometry::Body3d(_));
        let (expanded_rows, entity_stats) = expand_source_with_stats(entity);
        stats.accumulate(entity_stats);
        for expanded in expanded_rows {
            let geometry = &expanded.geometry;
            if let Some(xy_geometry) = body_edge_geometry(geometry, body) {
                copies.add(&xy_geometry, boundary);
            } else if let Some(points) = projected_body_curve(geometry) {
                copies.add_sampled_curve(&points, boundary);
            }
        }
    }
    stats
}

/// The model-XY geometry of one `expand_source_with_stats` row, or `None` when a body
/// CIRCLE/ARC leaves the model XY plane (normal not ±Z within
/// `XY_TOLERANCE`); the caller then projects it with
/// `projected_body_curve`. A −Z ARC uses `arbitrary_axis(−Z) = (−X, +Y, −Z)`,
/// so it is re-expressed in `Copies::add`'s +Z frame: `start' = π − start`,
/// `sweep' = −sweep`.
fn body_edge_geometry(geometry: &SemanticGeometry, body: bool) -> Option<SemanticGeometry> {
    if !body {
        return Some(geometry.clone());
    }
    let xy = |n: &Point3| {
        n.x.abs() <= XY_TOLERANCE
            && n.y.abs() <= XY_TOLERANCE
            && (n.z.abs() - 1.0).abs() <= XY_TOLERANCE
    };
    match geometry {
        SemanticGeometry::Circle { normal, .. } | SemanticGeometry::Arc { normal, .. }
            if !xy(normal) =>
        {
            None
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } if normal.z < 0.0 => Some(SemanticGeometry::Arc {
            center: *center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: *radius,
            start: std::f64::consts::PI - *start,
            sweep: -*sweep,
        }),
        _ => Some(geometry.clone()),
    }
}

/// Sample one non-XY body CIRCLE/ARC onto the model XY plane, or `None` for
/// non-finite/non-positive parameters, a degenerate normal, a degenerate arc
/// sweep, or a non-finite projected sample.
///
/// The world curve is parameterised in the right-handed
/// `cad_geometry::arbitrary_axis(normal)` frame: `center + radius * (cos θ u +
/// sin θ v)`, and only `(x, y)` is kept. A CIRCLE is the closed
/// `CIRCLE_SEGMENTS` (64) chord loop (`θ = 2π i / 64`, 65 points with the last
/// point set exactly to the first). An ARC starts at its stored `start` angle
/// (already in that frame) and follows the signed `sweep`: a full turn
/// (`|sweep| >= 2π − 1e-9`) is the 64-chord closed loop, otherwise
/// `ceil(|sweep| / 2π * 64)` chords clamped to `2..=256` (same rule as the
/// XY-plane `arc_segments`). An edge-on circle/arc projects to a line; the
/// points are kept as-is and the boundary clipping decides what survives.
fn projected_body_curve(geometry: &SemanticGeometry) -> Option<Vec<(f64, f64)>> {
    let full_turn = std::f64::consts::TAU;
    match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            let frame = projected_curve_frame(center, normal, *radius)?;
            sample_projected_points(
                center,
                frame,
                *radius,
                0.0,
                full_turn,
                CIRCLE_SEGMENTS,
                true,
            )
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let frame = projected_curve_frame(center, normal, *radius)?;
            if !start.is_finite() || !sweep.is_finite() || sweep.abs() <= 1e-9 {
                return None;
            }
            if sweep.abs() >= full_turn - FULL_TURN_MARGIN {
                return sample_projected_points(
                    center,
                    frame,
                    *radius,
                    *start,
                    full_turn,
                    CIRCLE_SEGMENTS,
                    true,
                );
            }
            let segments = ((sweep.abs() / full_turn * CIRCLE_SEGMENTS as f64).ceil() as usize)
                .clamp(2, ARC_SEGMENT_CAP);
            sample_projected_points(center, frame, *radius, *start, *sweep, segments, false)
        }
        _ => None,
    }
}

/// The finite, positive-radius, non-degenerate-normal `(u, v)` plane frame of a
/// projected body curve, or `None` when the curve must be skipped.
fn projected_curve_frame(
    center: &Point3,
    normal: &Point3,
    radius: f64,
) -> Option<(Point3, Point3)> {
    let finite = |p: &Point3| p.x.is_finite() && p.y.is_finite() && p.z.is_finite();
    if !finite(center)
        || !finite(normal)
        || !radius.is_finite()
        || radius <= 0.0
        || cad_geometry::length(*normal) < MIN_NORMAL_LENGTH
    {
        return None;
    }
    let (u, v, _) = cad_geometry::arbitrary_axis(*normal);
    Some((u, v))
}

/// The `(x, y)` projection of `segments + 1` samples of the world circle/arc
/// `center + radius * (cos θ u + sin θ v)`, with `θ = start + turn * i /
/// segments`. `closed` forces the last point exactly onto the first. Returns
/// `None` when any projected sample is non-finite.
fn sample_projected_points(
    center: &Point3,
    frame: (Point3, Point3),
    radius: f64,
    start: f64,
    turn: f64,
    segments: usize,
    closed: bool,
) -> Option<Vec<(f64, f64)>> {
    let (u, v) = frame;
    let mut points = Vec::with_capacity(segments + 1);
    for index in 0..=segments {
        let angle = start + turn * index as f64 / segments as f64;
        let (sin, cos) = angle.sin_cos();
        let x = center.x + radius * (cos * u.x + sin * v.x);
        let y = center.y + radius * (cos * u.y + sin * v.y);
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        points.push((x, y));
    }
    if closed {
        let first = *points.first()?;
        *points.last_mut()? = first;
    }
    Some(points)
}
