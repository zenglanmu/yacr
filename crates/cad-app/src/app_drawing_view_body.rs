//! Exact `Body3d` sources for `DRAWVIEW`.
//!
//! A body has no flat curve of its own to copy, but an exact body carries a
//! neutral B-rep whose boundary loops are `Line`/`Circle`/`Arc` curves. This
//! module turns those edges into ordinary model entities (temporary
//! `AcDbLine`/`AcDbCircle`/`AcDbArc` rows on the body's own layer and with the
//! body's draw order) so the existing exact projection in
//! `app_drawing_view_curves` can copy them into a view. Only
//! `BodyExact::Exact` is a source:
//!
//! * `BodyExact::Unavailable` yields no edges — the display mesh and display
//!   `edges` polylines are never used as a fallback;
//! * `BrepCurve::Unsupported` edges are skipped (no sampling);
//! * there is no hidden-line removal: every exact edge is projected, visible or
//!   not, and the copies are static (no associativity to the source body).
//!
//! Both skips are reported to the caller: [`expand_source_with_stats`] and
//! [`view_source_entities_with_stats`] count unavailable bodies (one count per
//! body) and edges that failed conversion (one count per edge occurrence,
//! deduplicated shared edges excluded). [`push_source_expansion_diagnostics`]
//! turns non-zero counts into `drawing.view_body_unavailable` /
//! `drawing.view_body_edges_skipped` diagnostics; `DRAWVIEW` passes them once
//! per command (including `STANDARD`), `DETAILVIEW` after its own diagnostics.
//!
//! The B-rep placement, when present, maps shell coordinates to world first:
//! points through [`BrepPlacement::apply`], directions through
//! [`BrepPlacement::apply_direction`], and radii/lengths scale by
//! `placement.scale` (the placement is a similarity: orthogonal matrix and
//! uniform scale). A placement whose linear part is a reflection reverses the
//! arc orientation: the world normal is negated so the domain's positive sweep
//! (`SemanticGeometry::Arc` is always counter-clockwise about `normal`) still
//! traces the reflected arc from its mapped `start` to its mapped `end`.
//!
//! Conversion follows the domain conventions:
//!
//! * `Line { start, end }` → `SemanticGeometry::Line` (edges shorter than
//!   `1e-9` are skipped);
//! * `Circle { center, normal, .., radius }` → `SemanticGeometry::Circle` with
//!   world centre, placed normal and `radius * placement.scale` (non-positive,
//!   non-finite or `<= 1e-12` radii are skipped);
//! * `Arc { center, normal, radius, start, end, .. }` → `SemanticGeometry::Arc`
//!   with `start` = the start point's angle in `arbitrary_axis(normal)`'s
//!   `(u, v)` frame and `sweep` = the counter-clockwise turn from the mapped
//!   start to the mapped end about that normal in `(0, 2π)` (a zero turn or a
//!   sweep `<= 1e-12` is skipped). `u_dir` only fixes the source frame; the
//!   authoritative endpoints determine the world sweep.
//!
//! A shared B-rep edge appears in the boundary loop of each adjacent face,
//! usually with the opposite traversal. Edges are deduplicated in world space
//! with an absolute tolerance of `1e-6` by their point set:
//!
//! * `Line`: unordered endpoints;
//! * `Circle`: centre, radius and axis line (normal `±n` is the same circle);
//! * `Arc`: centre, radius, unordered endpoints and the arc midpoint (computed
//!   at half the sweep from `start`, so the complementary arc with the same
//!   endpoints is a different key while a reversed traversal of the same arc
//!   is the same key).
//!
//! Source order is shell → face → loop → edge with the first occurrence kept.

use cad_db::{DbEntity, DbObject, DrawingDatabase};
use cad_domain::{
    Body3d, BodyExact, BrepCurve, BrepPlacement, Diagnostic, EntityId, ObjectId, Point3, Revision,
    SemanticGeometry, SpaceId,
};

use crate::app_drawing_detail_curves::is_model_source_layer;

/// Edges shorter than this are skipped (zero-length LINE copies are invalid).
const MIN_LINE_LENGTH: f64 = 1e-9;

/// Smallest usable circle/arc radius after the placement scale.
const MIN_RADIUS: f64 = 1e-12;

/// Smallest usable arc sweep (radians).
const MIN_SWEEP: f64 = 1e-12;

/// Absolute world-space tolerance of the shared-edge deduplication.
const DEDUPE_TOLERANCE: f64 = 1e-6;

/// Whether `geometry` is a direct `DRAWVIEW` source kind. Bodies are not copied
/// directly; [`expand_source_with_stats`] expands them into their exact B-rep
/// edge curves first.
pub(crate) fn copyable(geometry: &SemanticGeometry) -> bool {
    // LINE/POLYLINE/POINT project directly; CIRCLE/ARC/ELLIPSE/SPLINE are
    // projected exactly by `app_drawing_view_curves` (circle/arc/ellipse,
    // edge-on line or tilt ellipse; SPLINE via NURBS affine invariance: rotated
    // and z-flattened control points with degree/knots/weights/closed kept).
    matches!(
        geometry,
        SemanticGeometry::Line { .. }
            | SemanticGeometry::Polyline { .. }
            | SemanticGeometry::Circle { .. }
            | SemanticGeometry::Arc { .. }
            | SemanticGeometry::Ellipse { .. }
            | SemanticGeometry::Spline { .. }
            | SemanticGeometry::Point(_)
    )
}

/// Counts of model sources that produced no exact B-rep edge. Unsupported or
/// unavailable non-body source kinds are not counted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SourceExpansionStats {
    /// Model-source `Body3d` rows whose `exact` is not `BodyExact::Exact` (one
    /// count per body, never per edge).
    pub(crate) unavailable_bodies: usize,
    /// Exact B-rep edge occurrences whose conversion returned `None`
    /// (unsupported curve or degenerate after placement). Edges dropped by the
    /// shared-edge dedupe are not counted.
    pub(crate) skipped_edges: usize,
}

impl SourceExpansionStats {
    /// Add `other`'s counts into `self`.
    pub(crate) fn accumulate(&mut self, other: SourceExpansionStats) {
        self.unavailable_bodies += other.unavailable_bodies;
        self.skipped_edges += other.skipped_edges;
    }
}

/// Append the user-visible source-expansion diagnostics of one command, in a
/// fixed order: unavailable bodies first, skipped exact edges second. Nothing
/// is appended when both counts are zero, so clean views keep their exact old
/// diagnostic list. `command` is the message prefix (`DRAWVIEW`,
/// `DRAWVIEW STANDARD` or `DETAILVIEW`).
pub(crate) fn push_source_expansion_diagnostics(
    diagnostics: &mut Vec<Diagnostic>,
    command: &str,
    stats: SourceExpansionStats,
) {
    if stats.unavailable_bodies > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "drawing.view_body_unavailable".into(),
            message: format!(
                "{command}: {} body(ies) without exact B-rep edges were not projected; \
                 the view does not fall back to display mesh geometry",
                stats.unavailable_bodies
            ),
        });
    }
    if stats.skipped_edges > 0 {
        diagnostics.push(Diagnostic {
            object: None,
            code: "drawing.view_body_edges_skipped".into(),
            message: format!(
                "{command}: {} exact B-rep edge(s) were skipped \
                 (unsupported curve or degenerate after placement)",
                stats.skipped_edges
            ),
        });
    }
}

/// Expand one model entity into the entities `DRAWVIEW` projects: a `Body3d`
/// becomes its deduplicated exact B-rep edge rows, a copyable curve is kept as
/// is, and anything else contributes nothing. The returned stats count an
/// unavailable body or a skipped exact edge when they occur.
pub(crate) fn expand_source_with_stats(entity: &DbEntity) -> (Vec<DbEntity>, SourceExpansionStats) {
    match &entity.geometry {
        SemanticGeometry::Body3d(body) => body_source_edges_with_stats(entity, body),
        geometry if copyable(geometry) => (vec![entity.clone()], SourceExpansionStats::default()),
        _ => (Vec::new(), SourceExpansionStats::default()),
    }
}

/// Every top-model `DRAWVIEW` source in document order: model-space entities
/// outside the drawing-copy layers (`VIEW_*`/`SECTION_*`/`DETAIL_*`/
/// `DETAILMARK_*`/`CUTMARK_*`), with exact bodies expanded into their edge
/// rows. Filtering happens before expansion so a body on a copy layer is
/// excluded as a whole (and not counted by the stats).
pub(crate) fn view_source_entities_with_stats(
    drawing: &DrawingDatabase,
) -> (Vec<DbEntity>, SourceExpansionStats) {
    let mut sources: Vec<DbEntity> = Vec::new();
    let mut stats = SourceExpansionStats::default();
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model || !is_model_source_layer(drawing, entity.layer) {
            continue;
        }
        let (expanded, entity_stats) = expand_source_with_stats(entity);
        sources.extend(expanded);
        stats.accumulate(entity_stats);
    }
    (sources, stats)
}

/// The exact B-rep edge rows of `body` (in shell → face → loop → edge order,
/// first occurrence of each geometric edge kept). `Unavailable` bodies produce
/// no rows. Kept for the source-expansion tests; the commands use
/// [`expand_source_with_stats`].
#[cfg(test)]
pub(crate) fn body_source_edges(entity: &DbEntity, body: &Body3d) -> Vec<DbEntity> {
    body_source_edges_with_stats(entity, body).0
}

/// `body_source_edges` plus the skip counts: one `unavailable_bodies` count
/// for a non-`Exact` body, or one `skipped_edges` count per edge that
/// `convert_edge` could not convert.
fn body_source_edges_with_stats(
    entity: &DbEntity,
    body: &Body3d,
) -> (Vec<DbEntity>, SourceExpansionStats) {
    let mut stats = SourceExpansionStats::default();
    let BodyExact::Exact(brep) = &body.exact else {
        stats.unavailable_bodies += 1;
        return (Vec::new(), stats);
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let mut keys: Vec<EdgeKey> = Vec::new();
    let mut rows: Vec<DbEntity> = Vec::new();
    for shell in &brep.shells {
        for face in &shell.faces {
            for loop_ in &face.loops {
                for curve in &loop_.edges {
                    let Some((geometry, key)) = convert_edge(curve, &placement) else {
                        stats.skipped_edges += 1;
                        continue;
                    };
                    if keys.iter().any(|seen| seen.same(&key)) {
                        continue;
                    }
                    keys.push(key);
                    rows.push(edge_entity(entity, geometry));
                }
            }
        }
    }
    (rows, stats)
}

/// A world-space deduplication key for one exact edge (see the module docs for
/// the comparison rule of each kind).
#[derive(Debug, Clone, Copy)]
enum EdgeKey {
    Line {
        a: Point3,
        b: Point3,
    },
    Circle {
        center: Point3,
        radius: f64,
        axis: Point3,
    },
    Arc {
        center: Point3,
        radius: f64,
        a: Point3,
        b: Point3,
        mid: Point3,
    },
}

impl EdgeKey {
    fn same(&self, other: &EdgeKey) -> bool {
        match (self, other) {
            (EdgeKey::Line { a, b }, EdgeKey::Line { a: a2, b: b2 }) => {
                (near(*a, *a2) && near(*b, *b2)) || (near(*a, *b2) && near(*b, *a2))
            }
            (
                EdgeKey::Circle {
                    center,
                    radius,
                    axis,
                },
                EdgeKey::Circle {
                    center: c2,
                    radius: r2,
                    axis: axis2,
                },
            ) => {
                near(*center, *c2)
                    && near_scalar(*radius, *r2)
                    && (near(*axis, *axis2) || near(*axis, negate(*axis2)))
            }
            (
                EdgeKey::Arc {
                    center,
                    radius,
                    a,
                    b,
                    mid,
                },
                EdgeKey::Arc {
                    center: c2,
                    radius: r2,
                    a: a2,
                    b: b2,
                    mid: m2,
                },
            ) => {
                near(*center, *c2)
                    && near_scalar(*radius, *r2)
                    && near(*mid, *m2)
                    && ((near(*a, *a2) && near(*b, *b2)) || (near(*a, *b2) && near(*b, *a2)))
            }
            _ => false,
        }
    }
}

/// Convert one B-rep curve to world semantic geometry and its dedupe key, or
/// `None` for an unsupported/degenerate curve that is skipped.
fn convert_edge(
    curve: &BrepCurve,
    placement: &BrepPlacement,
) -> Option<(SemanticGeometry, EdgeKey)> {
    match curve {
        BrepCurve::Line { start, end } => {
            let start = placement.apply(*start);
            let end = placement.apply(*end);
            if !finite(start) || !finite(end) {
                return None;
            }
            if cad_geometry::length(sub(end, start)) <= MIN_LINE_LENGTH {
                return None;
            }
            Some((
                SemanticGeometry::Line { start, end },
                EdgeKey::Line { a: start, b: end },
            ))
        }
        BrepCurve::Circle {
            center,
            normal,
            u_dir: _,
            radius,
        } => {
            let center = placement.apply(*center);
            let radius = radius * placement.scale;
            let normal = placement.apply_direction(*normal);
            if !finite(center)
                || !radius.is_finite()
                || radius <= MIN_RADIUS
                || cad_geometry::length(normal) < 1e-12
            {
                return None;
            }
            Some((
                SemanticGeometry::Circle {
                    center,
                    normal,
                    radius,
                },
                EdgeKey::Circle {
                    center,
                    radius,
                    axis: normal,
                },
            ))
        }
        BrepCurve::Arc {
            center,
            normal,
            u_dir: _,
            radius,
            start,
            end,
        } => {
            let center = placement.apply(*center);
            let radius = radius * placement.scale;
            if !finite(center) || !radius.is_finite() || radius <= MIN_RADIUS {
                return None;
            }
            let start = placement.apply(*start);
            let end = placement.apply(*end);
            if !finite(start) || !finite(end) {
                return None;
            }
            let mut normal = placement.apply_direction(*normal);
            if cad_geometry::length(normal) < 1e-12 {
                return None;
            }
            if placement_reflects(placement) {
                normal = negate(normal);
            }
            let (u, v, _) = cad_geometry::arbitrary_axis(normal);
            let start_angle = plane_angle(start, center, u, v);
            let end_angle = plane_angle(end, center, u, v);
            if !start_angle.is_finite() || !end_angle.is_finite() {
                return None;
            }
            let delta = end_angle - start_angle;
            if delta == 0.0 {
                return None;
            }
            let sweep = if delta > 0.0 {
                delta
            } else {
                delta + std::f64::consts::TAU
            };
            if sweep <= MIN_SWEEP {
                return None;
            }
            let mid_angle = start_angle + 0.5 * sweep;
            let mid = add(
                center,
                add(
                    cad_geometry::scale(u, radius * mid_angle.cos()),
                    cad_geometry::scale(v, radius * mid_angle.sin()),
                ),
            );
            if !finite(mid) {
                return None;
            }
            Some((
                SemanticGeometry::Arc {
                    center,
                    normal,
                    radius,
                    start: start_angle,
                    sweep,
                },
                EdgeKey::Arc {
                    center,
                    radius,
                    a: start,
                    b: end,
                    mid,
                },
            ))
        }
        BrepCurve::Unsupported { .. } => None,
    }
}

/// The temporary model row for one projected-source edge: the body's layer and
/// draw order, model space, and the class key of the converted curve.
fn edge_entity(entity: &DbEntity, geometry: SemanticGeometry) -> DbEntity {
    let type_key = match &geometry {
        SemanticGeometry::Line { .. } => "AcDbLine",
        SemanticGeometry::Circle { .. } => "AcDbCircle",
        SemanticGeometry::Arc { .. } => "AcDbArc",
        _ => "AcDbEntity",
    };
    DbEntity {
        object: DbObject {
            id: ObjectId(0),
            type_key: type_key.to_owned(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(0),
        layer: entity.layer,
        space: SpaceId::Model,
        geometry,
        draw_order: entity.draw_order,
    }
}

/// Whether the placement's linear part reverses orientation (`det < 0`). The
/// world map is `world = scale * (p · matrix) + translation`, so the sign of
/// the determinant is `sign(scale * det(matrix))`.
fn placement_reflects(placement: &BrepPlacement) -> bool {
    let m = &placement.matrix;
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    det * placement.scale < 0.0
}

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn negate(point: Point3) -> Point3 {
    Point3 {
        x: -point.x,
        y: -point.y,
        z: -point.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

/// The angle of `point` about `center` in the orthonormal plane frame `(u, v)`.
fn plane_angle(point: Point3, center: Point3, u: Point3, v: Point3) -> f64 {
    let d = sub(point, center);
    cad_geometry::dot(d, v).atan2(cad_geometry::dot(d, u))
}

fn near(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= DEDUPE_TOLERANCE
        && (a.y - b.y).abs() <= DEDUPE_TOLERANCE
        && (a.z - b.z).abs() <= DEDUPE_TOLERANCE
}

fn near_scalar(a: f64, b: f64) -> bool {
    (a - b).abs() <= DEDUPE_TOLERANCE
}
