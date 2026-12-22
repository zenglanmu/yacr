//! Bounded, read-only wireframe preview of one referenced drawing.
//!
//! The XREF Attach dialog shows a small line drawing of the source's model
//! space. It is derived from the **real geometry** the bounded importer
//! produces from the same source bytes the attach command reads: no thumbnail
//! is rendered, decoded or fabricated, and no guessed shape is ever added.
//!
//! The import is a temporary `ImportedDrawing` (dropped when this call returns)
//! with the same per-file byte limit and entity bound as a runtime xref load,
//! and nested external references are **not** followed (`ImportRequest::xref`
//! stays `None`; an xref block inside the source is simply not drawn). Nothing
//! is published to the open document, and no revision, undo entry or selection
//! is touched.
//!
//! # Supported geometry and ignored content
//!
//! Drawn (each becomes one path): `LINE`, `LWPOLYLINE`/`POLYLINE`
//! (`SemanticGeometry::Polyline`, including bulged segments sampled into short
//! chords), `CIRCLE` (64 segments), `ARC` and `ELLIPSE` (sampled chords), and
//! model-space `INSERT` references, which are expanded through the block table
//! with the instance transform (bounded depth and cycle cut).
//!
//! Ignored: text/MTEXT, points, hatches, dimensions, leaders, tables, meshes,
//! B-rep bodies, images, masks and every other non-linework entity; invisible
//! entities (source-baked invisible or an unloaded-xref instance) and entities
//! on off/frozen layers are skipped, as are zero-length lines, zero-radius
//! circles/arcs and degenerate polylines. `SPLINE` is not sampled in this
//! build and contributes nothing to the preview (it is reported as an explicit
//! divergence, not approximated or invented).
//!
//! # Bounds and caps
//!
//! At most [`XREF_PREVIEW_MAX_PATHS`] paths and [`XREF_PREVIEW_MAX_POINTS`]
//! total points are emitted. When the next drawable entity would exceed a cap,
//! it is dropped and `truncated` becomes `true`; the drawn count stays the real
//! number of entities represented. No drawable geometry answers `None` (the
//! dialog then shows its neutral "no preview" state).
//!
//! # Wire coordinates
//!
//! `bounds` is the real world-space `[minX, minY, maxX, maxY]` of the emitted
//! linework. Each point is normalized to `0..1` independently per axis:
//! `x = (worldX - minX) / (maxX - minX)` left to right and
//! `y = (worldY - minY) / (maxY - minY)` **bottom to top** (Y up, CAD
//! convention). The UI helper flips Y when building SVG paths. A zero-span axis
//! maps to `0.5`. Numbers are rounded to six decimal places and every emitted
//! value is finite.

use std::sync::Arc;

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    BlockId, DatabaseId, DocumentId, LayerId, Point3, SemanticGeometry, Transform3,
};

use crate::{AcadrustImporter, ImportLimits, ImportRequest, Importer, RUNTIME_XREF_MAX_ENTITIES};

/// Largest number of paths a preview may carry.
pub const XREF_PREVIEW_MAX_PATHS: usize = 256;
/// Largest total number of points across all preview paths.
pub const XREF_PREVIEW_MAX_POINTS: usize = 4096;
/// Segments used to sample a full circle (and the ceiling for every other
/// curved primitive).
pub const XREF_PREVIEW_CIRCLE_SEGMENTS: usize = 64;

/// Deepest `INSERT` expansion the preview follows before cutting the branch.
const XREF_PREVIEW_MAX_INSERT_DEPTH: usize = 16;
/// Tolerance for zero-length/degenerate checks and zero-span axes.
const XREF_PREVIEW_EPSILON: f64 = 1e-9;
/// Rounds emitted real and normalized numbers to six decimal places.
const XREF_PREVIEW_NUMBER_SCALE: f64 = 1_000_000.0;

/// One path of the source drawing's real linework in normalized preview space.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefAttachPreviewPath {
    /// Whether the path closes back to its first point (SVG `Z`).
    pub closed: bool,
    /// Normalized `[x, y]` points: X 0..1 left→right, Y 0..1 bottom→top.
    pub points: Vec<[f64; 2]>,
}

/// The bounded linework preview of one referenced drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct XrefAttachPreview {
    /// Number of drawn entities (one path each; an expanded `INSERT` counts
    /// each drawn member).
    pub entity_count: usize,
    /// Number of line segments in the emitted paths (closed paths include the
    /// closing segment).
    pub segment_count: usize,
    /// `true` when a drawable entity was dropped at a path/point cap.
    pub truncated: bool,
    /// Real world-space `[minX, minY, maxX, maxY]` of the emitted linework.
    pub bounds: [f64; 4],
    /// Normalized linework paths, in draw order.
    pub paths: Vec<XrefAttachPreviewPath>,
}

/// Derive the bounded linework preview from one source drawing's bytes.
///
/// Returns `None` when the bytes cannot be imported within the runtime bounds,
/// when the import hit the entity limit, or when the source has no drawable
/// model-space linework. Any such case is the dialog's neutral "no preview"
/// state — never an invented sketch.
pub fn preview_source_drawing(bytes: &[u8]) -> Option<XrefAttachPreview> {
    if bytes.is_empty() {
        return None;
    }
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes),
        limits: ImportLimits {
            max_file_bytes: bytes.len(),
            max_entities: RUNTIME_XREF_MAX_ENTITIES,
            ..ImportLimits::default()
        },
        generation: 0,
        // The preview never follows nested external references: it shows the
        // source file's own model-space linework only.
        xref: None,
    };
    let drawing = AcadrustImporter::new().import(&request, &|| false).ok()?;
    if drawing
        .report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "import.entity_limit")
    {
        return None;
    }
    extract_preview(&drawing.database)
}

fn extract_preview(database: &DrawingDatabase) -> Option<XrefAttachPreview> {
    let mut collector = PreviewCollector::default();
    let mut stack: Vec<BlockId> = Vec::new();
    for entity in database.model_space() {
        collector.add_entity(
            database,
            entity,
            &Transform3::identity(),
            0,
            &mut stack,
        );
        if collector.truncated {
            break;
        }
    }
    collector.finish()
}

struct RawPath {
    closed: bool,
    points: Vec<Point3>,
}

#[derive(Default)]
struct PreviewCollector {
    paths: Vec<RawPath>,
    point_total: usize,
    entity_count: usize,
    segment_count: usize,
    truncated: bool,
}

impl PreviewCollector {
    fn add_entity(
        &mut self,
        database: &DrawingDatabase,
        entity: &DbEntity,
        transform: &Transform3,
        depth: usize,
        stack: &mut Vec<BlockId>,
    ) {
        if self.truncated {
            return;
        }
        if database.entity_hidden(entity.id) {
            return;
        }
        if !layer_visible(database, entity.layer) {
            return;
        }
        if let SemanticGeometry::Insert {
            block, transform: insert, ..
        } = &entity.geometry
        {
            if depth >= XREF_PREVIEW_MAX_INSERT_DEPTH || stack.contains(block) {
                return;
            }
            if database.block(*block).is_none() {
                return;
            }
            let composed = transform.matrix_mul(insert);
            stack.push(*block);
            for member in database.block_entities(*block) {
                self.add_entity(database, member, &composed, depth + 1, stack);
                if self.truncated {
                    break;
                }
            }
            stack.pop();
            return;
        }
        let Some(path) = geometry_path(&entity.geometry, transform) else {
            return;
        };
        self.add_path(path);
    }

    fn add_path(&mut self, path: RawPath) {
        let points = path.points.len();
        if points < 2 {
            return;
        }
        if self.paths.len() >= XREF_PREVIEW_MAX_PATHS
            || self.point_total + points > XREF_PREVIEW_MAX_POINTS
        {
            self.truncated = true;
            return;
        }
        self.point_total += points;
        self.segment_count += if path.closed { points } else { points - 1 };
        self.entity_count += 1;
        self.paths.push(path);
    }

    fn finish(self) -> Option<XrefAttachPreview> {
        if self.paths.is_empty() || self.entity_count == 0 {
            return None;
        }
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for path in &self.paths {
            for point in &path.points {
                if !finite_point(*point) {
                    return None;
                }
                min_x = min_x.min(point.x);
                min_y = min_y.min(point.y);
                max_x = max_x.max(point.x);
                max_y = max_y.max(point.y);
            }
        }
        if !min_x.is_finite() || !min_y.is_finite() || !max_x.is_finite() || !max_y.is_finite() {
            return None;
        }
        let bounds = [
            round_preview(min_x),
            round_preview(min_y),
            round_preview(max_x),
            round_preview(max_y),
        ];
        let span_x = bounds[2] - bounds[0];
        let span_y = bounds[3] - bounds[1];
        let mut paths = Vec::with_capacity(self.paths.len());
        for path in &self.paths {
            let mut points = Vec::with_capacity(path.points.len());
            for point in &path.points {
                let x = if span_x > 0.0 {
                    ((point.x - bounds[0]) / span_x).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                let y = if span_y > 0.0 {
                    ((point.y - bounds[1]) / span_y).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                let x = round_preview(x);
                let y = round_preview(y);
                if !x.is_finite() || !y.is_finite() {
                    return None;
                }
                points.push([x, y]);
            }
            paths.push(XrefAttachPreviewPath {
                closed: path.closed,
                points,
            });
        }
        Some(XrefAttachPreview {
            entity_count: self.entity_count,
            segment_count: self.segment_count,
            truncated: self.truncated,
            bounds,
            paths,
        })
    }
}

fn layer_visible(database: &DrawingDatabase, id: LayerId) -> bool {
    if database.layer(id).is_some_and(|layer| !layer.visible) {
        return false;
    }
    let attributes = database.layer_attributes(id);
    !attributes.off && !attributes.frozen
}

/// Geometry in its own coordinates; the caller applies the entity/instance
/// transform afterwards so curved primitives stay attached to a transformed
/// `INSERT`.
fn local_geometry(geometry: &SemanticGeometry) -> Option<(bool, Vec<Point3>)> {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            if !finite_point(*start)
                || !finite_point(*end)
                || distance_squared(*start, *end) <= XREF_PREVIEW_EPSILON * XREF_PREVIEW_EPSILON
            {
                return None;
            }
            Some((false, vec![*start, *end]))
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => sample_polyline(points, bulges, *closed),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            if !finite_point(*center)
                || !finite_point(*normal)
                || !radius.is_finite()
                || *radius <= XREF_PREVIEW_EPSILON
            {
                return None;
            }
            let (u, v) = ocs_basis(*normal)?;
            let mut points = Vec::with_capacity(XREF_PREVIEW_CIRCLE_SEGMENTS);
            for index in 0..XREF_PREVIEW_CIRCLE_SEGMENTS {
                let angle = std::f64::consts::TAU * (index as f64)
                    / (XREF_PREVIEW_CIRCLE_SEGMENTS as f64);
                points.push(orbit_point(*center, *radius, u, v, angle));
            }
            Some((true, points))
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            if !finite_point(*center)
                || !finite_point(*normal)
                || !radius.is_finite()
                || *radius <= XREF_PREVIEW_EPSILON
                || !start.is_finite()
                || !sweep.is_finite()
                || sweep.abs() <= XREF_PREVIEW_EPSILON
            {
                return None;
            }
            let (u, v) = ocs_basis(*normal)?;
            let steps = arc_segments(sweep.abs());
            let mut points = Vec::with_capacity(steps + 1);
            for index in 0..=steps {
                let t = index as f64 / steps as f64;
                points.push(orbit_point(*center, *radius, u, v, start + sweep * t));
            }
            Some((false, points))
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            if !finite_point(*center)
                || !finite_point(*normal)
                || !finite_point(*major_axis)
                || !ratio.is_finite()
                || *ratio <= XREF_PREVIEW_EPSILON
                || !start.is_finite()
                || !sweep.is_finite()
                || sweep.abs() <= XREF_PREVIEW_EPSILON
            {
                return None;
            }
            let major = [major_axis.x, major_axis.y, major_axis.z];
            let major_length = vector_length(major);
            if !major_length.is_finite() || major_length <= XREF_PREVIEW_EPSILON {
                return None;
            }
            let unit_normal = normalize([normal.x, normal.y, normal.z])?;
            let minor_direction = normalize(cross(unit_normal, major))?;
            let minor_length = major_length * ratio;
            let minor = [
                minor_direction[0] * minor_length,
                minor_direction[1] * minor_length,
                minor_direction[2] * minor_length,
            ];
            let full = sweep.abs() >= std::f64::consts::TAU - 1e-6;
            let steps = arc_segments(sweep.abs());
            let count = if full { steps } else { steps + 1 };
            let mut points = Vec::with_capacity(count);
            for index in 0..count {
                let t = index as f64 / steps as f64;
                let angle = start + sweep * t;
                let (sin, cos) = angle.sin_cos();
                points.push(Point3 {
                    x: center.x + major[0] * cos + minor[0] * sin,
                    y: center.y + major[1] * cos + minor[1] * sin,
                    z: center.z + major[2] * cos + minor[2] * sin,
                });
            }
            Some((full, points))
        }
        _ => None,
    }
}

fn geometry_path(geometry: &SemanticGeometry, transform: &Transform3) -> Option<RawPath> {
    let (closed, local) = local_geometry(geometry)?;
    let mut points: Vec<Point3> = Vec::with_capacity(local.len());
    for point in local {
        let transformed = transform.apply_point(point);
        if !finite_point(transformed) {
            return None;
        }
        points.push(transformed);
    }
    if points.len() < 2 || !has_non_zero_segment(&points, closed) {
        return None;
    }
    Some(RawPath { closed, points })
}

fn has_non_zero_segment(points: &[Point3], closed: bool) -> bool {
    let limit = XREF_PREVIEW_EPSILON * XREF_PREVIEW_EPSILON;
    for pair in points.windows(2) {
        if distance_squared(pair[0], pair[1]) > limit {
            return true;
        }
    }
    if closed && points.len() >= 2 {
        let first = points[0];
        let last = points[points.len() - 1];
        if distance_squared(first, last) > limit {
            return true;
        }
    }
    false
}

fn sample_polyline(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
) -> Option<(bool, Vec<Point3>)> {
    let count = points.len();
    if count < 2 {
        return None;
    }
    if points.iter().any(|point| !finite_point(*point)) {
        return None;
    }
    let segment_total = if closed { count } else { count - 1 };
    let mut output: Vec<Point3> = Vec::with_capacity(count + segment_total);
    output.push(points[0]);
    for index in 0..segment_total {
        let start = points[index];
        let end = points[(index + 1) % count];
        let closing = closed && index + 1 == count;
        let bulge = bulges.get(index).copied().unwrap_or(0.0);
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let chord = (dx * dx + dy * dy).sqrt();
        if !bulge.is_finite()
            || bulge.abs() <= 1e-12
            || chord <= XREF_PREVIEW_EPSILON
        {
            if !closing {
                output.push(end);
            }
            continue;
        }
        let theta = 4.0 * bulge.atan();
        let half = theta / 2.0;
        let sin_half = half.sin();
        if sin_half.abs() <= 1e-12 || theta.abs() >= std::f64::consts::TAU - 1e-9 {
            // A degenerate/over-full bulge is not approximated with an invented
            // loop: fall back to the real straight chord.
            if !closing {
                output.push(end);
            }
            continue;
        }
        let radius = chord / (2.0 * sin_half.abs());
        let offset = (chord / 2.0) / half.tan();
        let left_x = -dy / chord;
        let left_y = dx / chord;
        let center_x = (start.x + end.x) / 2.0 + left_x * offset;
        let center_y = (start.y + end.y) / 2.0 + left_y * offset;
        let start_angle = (start.y - center_y).atan2(start.x - center_x);
        let steps = arc_segments(theta.abs()).max(2);
        for step in 1..=steps {
            if closing && step == steps {
                break;
            }
            let t = step as f64 / steps as f64;
            let angle = start_angle + theta * t;
            output.push(Point3 {
                x: center_x + radius * angle.cos(),
                y: center_y + radius * angle.sin(),
                z: start.z + (end.z - start.z) * t,
            });
        }
    }
    if output.len() < 2 || !has_non_zero_segment(&output, closed) {
        return None;
    }
    Some((closed, output))
}

fn arc_segments(sweep: f64) -> usize {
    let raw = (sweep.abs() / std::f64::consts::TAU * XREF_PREVIEW_CIRCLE_SEGMENTS as f64).ceil();
    if !raw.is_finite() || raw < 2.0 {
        2
    } else {
        (raw as usize).min(XREF_PREVIEW_CIRCLE_SEGMENTS)
    }
}

type Vec3 = [f64; 3];

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn vector_length(v: Vec3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn normalize(v: Vec3) -> Option<Vec3> {
    let length = vector_length(v);
    if !length.is_finite() || length <= 1e-24 {
        return None;
    }
    Some([v[0] / length, v[1] / length, v[2] / length])
}

/// The arbitrary-axis OCS frame for an extrusion normal, so an arc/circle on a
/// tilted plane keeps its measured start/sweep orientation.
fn ocs_basis(normal: Point3) -> Option<(Vec3, Vec3)> {
    let n = normalize([normal.x, normal.y, normal.z])?;
    let x_axis = if n[0].abs() < 1.0 / 64.0 && n[1].abs() < 1.0 / 64.0 {
        normalize(cross([0.0, 1.0, 0.0], n))?
    } else {
        normalize(cross([0.0, 0.0, 1.0], n))?
    };
    let y_axis = cross(n, x_axis);
    Some((x_axis, y_axis))
}

fn orbit_point(center: Point3, radius: f64, u: Vec3, v: Vec3, angle: f64) -> Point3 {
    let (sin, cos) = angle.sin_cos();
    Point3 {
        x: center.x + radius * (cos * u[0] + sin * v[0]),
        y: center.y + radius * (cos * u[1] + sin * v[1]),
        z: center.z + radius * (cos * u[2] + sin * v[2]),
    }
}

fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn distance_squared(a: Point3, b: Point3) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let dz = b.z - a.z;
    dx * dx + dy * dy + dz * dz
}

fn round_preview(value: f64) -> f64 {
    let rounded = (value * XREF_PREVIEW_NUMBER_SCALE).round() / XREF_PREVIEW_NUMBER_SCALE;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}
