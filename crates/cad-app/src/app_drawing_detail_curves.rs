//! Model-XY helpers for the `DETAILVIEW` copies of model CIRCLE, ARC and POINT
//! geometry.
//!
//! A CIRCLE is sampled as a closed polyline of `CIRCLE_SEGMENTS` (64) chords:
//! point `k` sits at angle `2π k / 64` and the last chord closes exactly back
//! to point `0`. An ARC is sampled along its signed `sweep` (radians,
//! counter-clockwise for a positive sweep, the same angle convention as the
//! loft/sweep arc sampling `center + r (cos, sin)`) with
//! `ceil(|sweep| / 2π * 64)` segments clamped to `2..=256`; a sweep of one full
//! turn (or more) is the same 64-segment closed loop. Every sampled chord is
//! clipped by the boundary's `clip_segment`, so only the pieces inside the
//! boundary become copies. The copies are ordinary LINE entities: the curve is
//! a line-segment approximation, reported by `drawing.detail_approx`.
//!
//! A POINT is copied as an `AcDbPoint` when it lies inside or on the boundary
//! (`Boundary::contains_point`). Curves use the model XY plane: the center's
//! `(x, y)` and the radius (the entity `normal` is not projected).

use cad_db::DbEntity;
use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};

use super::app_drawing_detail::{point_at, Boundary};

/// Segments of one full sampled circle (and the per-turn density of an arc).
pub(crate) const CIRCLE_SEGMENTS: usize = 64;
/// Upper bound on the segments sampled for one ARC (`2..=256`).
const ARC_SEGMENT_CAP: usize = 256;

/// The copies one `DETAILVIEW` collects from the top-model geometry.
#[derive(Default)]
pub(crate) struct Copies {
    /// Clipped model-XY line segments copied as LINE entities.
    pub(crate) segments: Vec<((f64, f64), (f64, f64))>,
    /// Model-XY positions copied as POINT entities.
    pub(crate) points: Vec<(f64, f64)>,
    /// How many CIRCLE/ARC curves contributed at least one line segment.
    pub(crate) curves: usize,
}

impl Copies {
    /// Add one model entity's clipped copies. LINE/POLYLINE keep their
    /// historical segment-by-segment clipping; CIRCLE/ARC are sampled into
    /// line segments and clipped the same way; POINT is kept when it lies
    /// inside or on the boundary; every other geometry is ignored.
    pub(crate) fn add(&mut self, geometry: &SemanticGeometry, boundary: &Boundary) {
        match geometry {
            SemanticGeometry::Line { start, end } => {
                self.add_segment((start.x, start.y), (end.x, end.y), boundary);
            }
            SemanticGeometry::Polyline { points, .. } => {
                for pair in points.windows(2) {
                    self.add_segment((pair[0].x, pair[0].y), (pair[1].x, pair[1].y), boundary);
                }
            }
            SemanticGeometry::Circle { center, radius, .. } => {
                if !(center.x.is_finite()
                    && center.y.is_finite()
                    && radius.is_finite()
                    && *radius > 0.0)
                {
                    return;
                }
                let segments = circle_segments((center.x, center.y), *radius);
                self.add_curve(&segments, boundary);
            }
            SemanticGeometry::Arc {
                center,
                radius,
                start,
                sweep,
                ..
            } => {
                if !(center.x.is_finite()
                    && center.y.is_finite()
                    && radius.is_finite()
                    && *radius > 0.0)
                    || !start.is_finite()
                    || !sweep.is_finite()
                    || sweep.abs() <= 1e-9
                {
                    return;
                }
                let segments = arc_segments((center.x, center.y), *radius, *start, *sweep);
                self.add_curve(&segments, boundary);
            }
            SemanticGeometry::Point(position) => {
                let point = (position.x, position.y);
                if point.0.is_finite() && point.1.is_finite() && boundary.contains_point(point) {
                    self.points.push(point);
                }
            }
            _ => {}
        }
    }

    /// Whether no LINE/POLYLINE segment and no POINT was copied.
    pub(crate) fn is_empty(&self) -> bool {
        self.segments.is_empty() && self.points.is_empty()
    }

    fn add_segment(&mut self, a: (f64, f64), b: (f64, f64), boundary: &Boundary) {
        for (lo, hi) in boundary.clip_segment(a, b) {
            if hi - lo > 1e-9 {
                self.segments.push((point_at(a, b, lo), point_at(a, b, hi)));
            }
        }
    }

    fn add_curve(&mut self, segments: &[((f64, f64), (f64, f64))], boundary: &Boundary) {
        let before = self.segments.len();
        for (a, b) in segments {
            self.add_segment(*a, *b, boundary);
        }
        if self.segments.len() > before {
            self.curves += 1;
        }
    }
}

fn circle_point(center: (f64, f64), radius: f64, angle: f64) -> (f64, f64) {
    (
        center.0 + radius * angle.cos(),
        center.1 + radius * angle.sin(),
    )
}

/// The closed `CIRCLE_SEGMENTS`-chord polyline of a full circle, with the last
/// chord closing exactly back to the first sampled point.
fn circle_segments(center: (f64, f64), radius: f64) -> Vec<((f64, f64), (f64, f64))> {
    let count = CIRCLE_SEGMENTS;
    let points: Vec<(f64, f64)> = (0..count)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / count as f64;
            circle_point(center, radius, angle)
        })
        .collect();
    (0..count)
        .map(|index| (points[index], points[(index + 1) % count]))
        .collect()
}

/// The sampled chords of an arbitrary arc (signed sweep in radians). A full
/// turn or more becomes the 64-chord closed loop; a shorter arc gets
/// `ceil(|sweep| / 2π * 64)` chords, at least 2 and at most 256.
fn arc_segments(
    center: (f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> Vec<((f64, f64), (f64, f64))> {
    let full_turn = std::f64::consts::TAU;
    if sweep.abs() >= full_turn - 1e-9 {
        // Close the loop exactly on the first sampled point instead of the
        // floating `start + sweep` endpoint.
        let count = CIRCLE_SEGMENTS;
        let points: Vec<(f64, f64)> = (0..count)
            .map(|index| {
                let angle = start + full_turn * index as f64 / count as f64;
                circle_point(center, radius, angle)
            })
            .collect();
        return (0..count)
            .map(|index| (points[index], points[(index + 1) % count]))
            .collect();
    }
    let count = ((sweep.abs() / full_turn * CIRCLE_SEGMENTS as f64).ceil() as usize)
        .clamp(2, ARC_SEGMENT_CAP);
    let points: Vec<(f64, f64)> = (0..=count)
        .map(|index| {
            let angle = start + sweep * index as f64 / count as f64;
            circle_point(center, radius, angle)
        })
        .collect();
    points.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

/// One copied model POINT: an `AcDbPoint` on the detail layer in model space
/// with the depth dropped (`z = 0`), like the clipped LINE copies.
pub(crate) fn point_entity(id: EntityId, layer: LayerId, position: (f64, f64)) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 {
            x: position.0,
            y: position.1,
            z: 0.0,
        }),
        draw_order: 0,
    }
}
