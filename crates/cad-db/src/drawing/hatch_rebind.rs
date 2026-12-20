//! Associative HATCH rebuild / degradation on boundary edits (S5 P0).
//!
//! [`append_hatch_updates`] is called by the single validated new-write path
//! (`apply_drawing_changes_combined` with `EntityGeometryCheck::NewWrite`)
//! **before** validation, so every
//! command that edits, moves, trims, deletes or explodes a boundary entity
//! through the shared transaction/write path gets the same dependent update —
//! no command carries its own hatch logic. The two parametric write paths that
//! rewrite bound element geometry directly (not through
//! `apply_drawing_changes_combined`), `apply_parametric_update` and
//! `set_active_configuration`, stage their derived geometry updates and call
//! this same hook before mutating, so a parameter/binding/config-driven
//! boundary change rebuilds or degrades an associated hatch in that same
//! revision and `ChangeSet`.
//!
//! The rules implemented here:
//!
//! * a hatch whose stored [`HatchAssociativity`] names a boundary entity whose
//!   geometry changed (or which disappeared) in this batch is rebuilt from the
//!   **post-batch** boundary entities. The rebuilt loops, plane, display and
//!   associativity are written as an ordinary `Update` of the same hatch entity
//!   in the **same transaction / revision / ChangeSet**;
//! * a boundary that is missing, no longer closed, or a rebuilt loop set the
//!   domain constructor rejects degrades the hatch: only the association record
//!   is cleared (`HatchAssociativity` = `None`) and the previously stored loops,
//!   plane, fill and display are kept verbatim — never a partial loop set;
//! * a hatch on a **locked or frozen** layer is skipped entirely and keeps its
//!   association; a boundary on an `off`/`frozen` layer is still rebuilt (the
//!   boundary layer's visibility does not break associativity);
//! * a hatch that is itself part of the batch (HATCHEDIT / ADDBOUNDARIES /
//!   ASSOCIATE / DISASSOCIATE / creation / deletion) is skipped: those paths
//!   already own the hatch row, so there is no duplicate write or recursion;
//! * a non-associative hatch (`assoc == None`) is never touched.
//!
//! Entity-row history replay uses `EntityGeometryCheck::RestoreStored` and is
//! therefore **not** run through the combined-write hook: undo/redo restore the
//! exact stored hatch before/after rows (the app layer records them in the same
//! undo step). Parametric replay swaps the parameter/binding patches and
//! replays through `apply_parametric_update`, whose derived geometry calls the
//! hook again; the rebuilt hatch is therefore derived from the restored rows
//! in the same undo step.
//!
//! Geometry conversion / stitching mirrors the HATCH creation path
//! (`cad-app::app_drawing::hatch_boundary`): a closed `Polyline`/`Circle`/full
//! `Ellipse` is one loop; `LINE`/`ARC` edges are stitched into one closed loop
//! within their association path by the same absolute `1e-6` world-unit
//! endpoint tolerance, with exact arc bulges `tan(sweep/4)`.

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::*;

use super::DrawingDatabase;
use crate::entity::DbEntity;
use crate::math::{add, arbitrary_axis, cross, dot, length, scale, sub};

/// Endpoint chaining tolerance in world units (same as the creation path).
const STITCH_TOLERANCE: f64 = 1e-6;
/// A sweep at or below this magnitude is no arc at all (same as creation).
const DEGENERATE_SWEEP: f64 = 1e-12;
/// Chords a full selected ellipse is sampled into (same as creation).
const ELLIPSE_SEGMENTS: usize = 64;
/// Relative-plane tolerance factor (same as creation).
const PLANE_TOLERANCE: f64 = 1e-9;

/// Append dependent hatch updates for the given new-write entity batch.
///
/// Called once by `apply_drawing_changes_combined` when the batch is a real
/// write (`EntityGeometryCheck::NewWrite`). The batch is not mutated until the
/// apply path validates it, so every refusal stays all-or-nothing.
pub(crate) fn append_hatch_updates(
    database: &DrawingDatabase,
    changes: &mut Vec<(EntityId, Option<DbEntity>)>,
) {
    if changes.is_empty() {
        return;
    }
    // Boundary ids whose geometry changed or which were deleted in this batch.
    // A pure metadata/layer/draw-order update or an insertion does not trigger
    // a rebuild.
    let changed: BTreeSet<EntityId> = changes
        .iter()
        .filter_map(|(id, change)| match (database.entity(*id), change) {
            (Some(_), None) => Some(*id),
            (Some(before), Some(after)) => (before.geometry != after.geometry).then_some(*id),
            _ => None,
        })
        .collect();
    if changed.is_empty() {
        return;
    }
    let staged: BTreeMap<EntityId, Option<DbEntity>> = changes
        .iter()
        .map(|(id, change)| (*id, change.clone()))
        .collect();
    let staged_ids: BTreeSet<EntityId> = staged.keys().copied().collect();

    let mut updates: Vec<(EntityId, DbEntity)> = Vec::new();
    for entity in database.entities() {
        if staged_ids.contains(&entity.id) {
            continue;
        }
        let SemanticGeometry::Hatch(hatch) = &entity.geometry else {
            continue;
        };
        let Some(assoc) = hatch.assoc() else {
            continue;
        };
        let affects = assoc
            .paths()
            .iter()
            .any(|path| path.boundaries().iter().any(|id| changed.contains(id)));
        if !affects {
            continue;
        }
        let attributes = database.layer_attributes(entity.layer);
        if attributes.locked || attributes.frozen {
            // The hatch's own layer is locked/frozen: skip the update and keep
            // the stored association/geometry untouched.
            continue;
        }
        let outcome = rebuild(database, &staged, entity, hatch.as_ref(), assoc);
        let mut after = entity.clone();
        match outcome {
            Rebuild::Updated(rebuilt) => {
                after.geometry = SemanticGeometry::Hatch(Box::new(rebuilt));
            }
            Rebuild::Lost => {
                let Ok(cleared) = hatch.with_associativity(None) else {
                    continue;
                };
                after.geometry = SemanticGeometry::Hatch(Box::new(cleared));
            }
            Rebuild::Unchanged => continue,
        }
        if after != *entity {
            updates.push((entity.id, after));
        }
    }
    updates.sort_by_key(|(id, _)| id.0);
    for (id, entity) in updates {
        changes.push((id, Some(entity)));
    }
}

/// Post-state lookup for one entity id (the staged batch wins over the stored
/// row; `None` means the entity is absent after the batch).
fn resolve<'a>(
    database: &'a DrawingDatabase,
    staged: &'a BTreeMap<EntityId, Option<DbEntity>>,
    id: EntityId,
) -> Option<&'a DbEntity> {
    match staged.get(&id) {
        Some(change) => change.as_ref(),
        None => database.entity(id),
    }
}

enum Rebuild {
    Updated(HatchGeometry),
    Lost,
    Unchanged,
}

fn rebuild(
    database: &DrawingDatabase,
    staged: &BTreeMap<EntityId, Option<DbEntity>>,
    hatch_entity: &DbEntity,
    hatch: &HatchGeometry,
    assoc: &HatchAssociativity,
) -> Rebuild {
    match try_rebuild(database, staged, hatch_entity, hatch, assoc) {
        Some(rebuilt) if rebuilt == *hatch => Rebuild::Unchanged,
        Some(rebuilt) => Rebuild::Updated(rebuilt),
        None => Rebuild::Lost,
    }
}

/// Rebuilt hatch or `None` when the boundary set no longer supports an
/// associative rebuild (caller degrades by clearing the association only).
fn try_rebuild(
    database: &DrawingDatabase,
    staged: &BTreeMap<EntityId, Option<DbEntity>>,
    hatch_entity: &DbEntity,
    hatch: &HatchGeometry,
    assoc: &HatchAssociativity,
) -> Option<HatchGeometry> {
    let mut prepared: Vec<PreparedPath> = Vec::with_capacity(assoc.paths().len());
    for path in assoc.paths() {
        let loop_index = path.loop_index();
        if loop_index >= hatch.loops().len() {
            return None;
        }
        let mut entities: Vec<&DbEntity> = Vec::with_capacity(path.boundaries().len());
        for id in path.boundaries() {
            let entity = resolve(database, staged, *id)?;
            if entity.space != hatch_entity.space {
                return None;
            }
            entities.push(entity);
        }
        if entities.is_empty() {
            return None;
        }
        let shapes = classify_entities(&entities)?;
        let is_stitch = shapes.iter().any(Shape::is_stitch_edge);
        let (edge_shape, stitched) = if is_stitch {
            if !shapes.iter().all(Shape::is_stitch_edge) {
                return None;
            }
            let (edge_shape, loops) = stitch_shapes(&shapes)?;
            if loops.len() != 1 {
                return None;
            }
            (edge_shape, loops)
        } else {
            if shapes.len() != 1 {
                return None;
            }
            (Vec::new(), Vec::new())
        };
        prepared.push(PreparedPath {
            loop_index,
            shapes,
            is_stitch,
            edge_shape,
            stitched,
        });
    }

    let all_shapes: Vec<Shape> = prepared
        .iter()
        .flat_map(|path| path.shapes.iter().cloned())
        .collect();
    let all_stitched: Vec<StitchedLoop> = prepared
        .iter()
        .flat_map(|path| path.stitched.iter().cloned())
        .collect();
    let plane = if assoc.paths().len() == hatch.loops().len() {
        // Every loop is associated: resolve the plane exactly like creation, so
        // a boundary moved in Z/out of plane carries the hatch with it.
        resolve_plane(&all_shapes, &all_stitched)?
    } else {
        // Some stored loops are not associated: keep the stored plane and
        // require every associated boundary to stay on it (never flatten an
        // off-plane boundary without a declared change).
        let stored = hatch.plane();
        if !boundaries_on_plane(&stored, &all_shapes, &all_stitched) {
            return None;
        }
        stored
    };

    let mut loops = hatch.loops().to_vec();
    for path in &prepared {
        loops[path.loop_index] = loop_from_path(path, &plane)?;
    }
    let rebuilt = HatchGeometry::new(
        loops,
        plane,
        hatch.style(),
        hatch.fill().clone(),
        hatch.seeds().to_vec(),
        hatch.pixel_size(),
        hatch.pattern_type(),
    )
    .ok()?
    .with_pattern_origin(hatch.pattern_origin())
    .with_associativity(Some(assoc.clone()))
    .ok()?;
    Some(rebuilt)
}

struct PreparedPath {
    loop_index: usize,
    shapes: Vec<Shape>,
    is_stitch: bool,
    /// `edge_shape[i]` is the index in `shapes` of stitched edge `i`.
    edge_shape: Vec<usize>,
    /// Exactly one stitched loop when `is_stitch`.
    stitched: Vec<StitchedLoop>,
}

/// One accepted boundary entity, classified from its post-batch geometry.
///
/// The field names and roles mirror the HATCH creation boundary classifier.
#[derive(Clone)]
enum Shape {
    Circle {
        center: Point3,
        normal: Point3,
        radius: f64,
    },
    Ellipse {
        center: Point3,
        normal: Point3,
        major_axis: Point3,
        ratio: f64,
        start: f64,
        sweep: f64,
    },
    Polyline {
        points: Vec<Point3>,
        bulges: Vec<f64>,
    },
    Line {
        start: Point3,
        end: Point3,
    },
    Arc {
        center: Point3,
        normal: Point3,
        sweep: f64,
        start_point: Point3,
        end_point: Point3,
    },
}

impl Shape {
    fn is_stitch_edge(&self) -> bool {
        matches!(self, Self::Line { .. } | Self::Arc { .. })
    }

    fn reference_point(&self) -> Point3 {
        match self {
            Self::Circle { center, .. }
            | Self::Ellipse { center, .. }
            | Self::Arc { center, .. } => *center,
            Self::Polyline { points, .. } => points[0],
            Self::Line { start, .. } => *start,
        }
    }

    fn plane_points(&self) -> Vec<Point3> {
        match self {
            Self::Circle { center, .. } | Self::Ellipse { center, .. } => vec![*center],
            Self::Polyline { points, .. } => points.clone(),
            Self::Line { start, end, .. } => vec![*start, *end],
            Self::Arc {
                center,
                start_point,
                end_point,
                ..
            } => vec![*center, *start_point, *end_point],
        }
    }

    fn declared_normal(&self) -> Option<Point3> {
        match self {
            Self::Circle { normal, .. }
            | Self::Ellipse { normal, .. }
            | Self::Arc { normal, .. } => Some(*normal),
            Self::Polyline { .. } | Self::Line { .. } => None,
        }
    }
}

/// Classify every boundary entity of one association path; any unsupported or
/// degenerate entity fails the path (the hatch then degrades to unassociated).
fn classify_entities(entities: &[&DbEntity]) -> Option<Vec<Shape>> {
    let mut shapes = Vec::with_capacity(entities.len());
    for entity in entities {
        match &entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                if !finite_point(*center) || !finite_point(*normal) {
                    return None;
                }
                if !radius.is_finite() || *radius <= 0.0 || unit_vec(*normal).is_none() {
                    return None;
                }
                shapes.push(Shape::Circle {
                    center: *center,
                    normal: *normal,
                    radius: *radius,
                });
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
                    || !start.is_finite()
                    || !sweep.is_finite()
                    || !ratio.is_finite()
                {
                    return None;
                }
                if unit_vec(*normal).is_none() || unit_vec(*major_axis).is_none() {
                    return None;
                }
                if sweep.abs() < std::f64::consts::TAU - 1e-9 || ratio.abs() <= 0.0 {
                    return None;
                }
                shapes.push(Shape::Ellipse {
                    center: *center,
                    normal: *normal,
                    major_axis: *major_axis,
                    ratio: *ratio,
                    start: *start,
                    sweep: *sweep,
                });
            }
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                if !*closed || points.len() < 3 {
                    return None;
                }
                if !points.iter().all(|point| finite_point(*point))
                    || !bulges.iter().all(|bulge| bulge.is_finite())
                {
                    return None;
                }
                if !bulges.is_empty() && bulges.len() != points.len() {
                    return None;
                }
                shapes.push(Shape::Polyline {
                    points: points.clone(),
                    bulges: bulges.clone(),
                });
            }
            SemanticGeometry::Line { start, end } => {
                if !finite_point(*start) || !finite_point(*end) {
                    return None;
                }
                if length(sub(*start, *end)) <= STITCH_TOLERANCE {
                    return None;
                }
                shapes.push(Shape::Line {
                    start: *start,
                    end: *end,
                });
            }
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                if !finite_point(*center) || !finite_point(*normal) {
                    return None;
                }
                if !start.is_finite() || !sweep.is_finite() {
                    return None;
                }
                if !radius.is_finite() || *radius <= 0.0 || unit_vec(*normal).is_none() {
                    return None;
                }
                if sweep.abs() <= DEGENERATE_SWEEP {
                    return None;
                }
                let (axis_x, axis_y, _) = arbitrary_axis(*normal);
                let point_at = |angle: f64| {
                    add(
                        *center,
                        add(
                            scale(axis_x, *radius * angle.cos()),
                            scale(axis_y, *radius * angle.sin()),
                        ),
                    )
                };
                let closes = sweep.abs() >= std::f64::consts::TAU - 1e-9
                    || length(sub(point_at(*start), point_at(*start + *sweep))) <= STITCH_TOLERANCE;
                let pieces = if closes { 4 } else { 1 };
                let step = *sweep / pieces as f64;
                for index in 0..pieces {
                    let from = *start + step * index as f64;
                    let to = from + step;
                    shapes.push(Shape::Arc {
                        center: *center,
                        normal: *normal,
                        sweep: step,
                        start_point: point_at(from),
                        end_point: point_at(to),
                    });
                }
            }
            _ => return None,
        }
    }
    if shapes.is_empty() {
        return None;
    }
    Some(shapes)
}

#[derive(Clone, Copy)]
struct StitchEdge {
    start: Point3,
    end: Point3,
}

#[derive(Clone)]
struct StitchSegment {
    edge: usize,
    reversed: bool,
}

#[derive(Clone)]
struct StitchedLoop {
    points: Vec<Point3>,
    segments: Vec<StitchSegment>,
}

/// Stitch the `LINE`/`ARC` shapes of one path into closed loops.
///
/// `edge_shape[i]` maps stitcher edge `i` back to the index in `shapes`.
fn stitch_shapes(shapes: &[Shape]) -> Option<(Vec<usize>, Vec<StitchedLoop>)> {
    let mut edge_shape = Vec::new();
    let mut edges = Vec::new();
    for (index, shape) in shapes.iter().enumerate() {
        if !shape.is_stitch_edge() {
            continue;
        }
        let (start, end) = match shape {
            Shape::Line { start, end } => (*start, *end),
            Shape::Arc {
                start_point,
                end_point,
                ..
            } => (*start_point, *end_point),
            _ => return None,
        };
        edge_shape.push(index);
        edges.push(StitchEdge { start, end });
    }
    let loops = stitch_edges(&edges)?;
    Some((edge_shape, loops))
}

fn stitch_edges(edges: &[StitchEdge]) -> Option<Vec<StitchedLoop>> {
    if edges.is_empty() {
        return None;
    }
    let mut nodes: Vec<Point3> = Vec::new();
    let mut ends: Vec<(usize, usize)> = Vec::with_capacity(edges.len());
    for edge in edges {
        let start = node_index(&mut nodes, edge.start);
        let end = node_index(&mut nodes, edge.end);
        ends.push((start, end));
    }
    let mut degree = vec![0usize; nodes.len()];
    for (start, end) in &ends {
        degree[*start] += 1;
        degree[*end] += 1;
    }
    if degree.iter().any(|count| *count > 2) {
        return None;
    }
    let mut incident: Vec<Vec<(usize, bool)>> = vec![Vec::new(); nodes.len()];
    for (index, (start, end)) in ends.iter().enumerate() {
        incident[*start].push((index, true));
        incident[*end].push((index, false));
    }
    let mut used = vec![false; edges.len()];
    let mut loops = Vec::new();
    for seed in 0..edges.len() {
        if used[seed] {
            continue;
        }
        let (segments, closed) = walk_component(seed, &ends, &incident, &mut used);
        if !closed {
            return None;
        }
        let points = segments
            .iter()
            .map(|segment| {
                let (start, end) = ends[segment.edge];
                nodes[if segment.reversed { end } else { start }]
            })
            .collect();
        loops.push(StitchedLoop { points, segments });
    }
    Some(loops)
}

fn node_index(nodes: &mut Vec<Point3>, point: Point3) -> usize {
    for (index, existing) in nodes.iter().enumerate() {
        if length(sub(*existing, point)) <= STITCH_TOLERANCE {
            return index;
        }
    }
    nodes.push(point);
    nodes.len() - 1
}

fn walk_component(
    seed: usize,
    ends: &[(usize, usize)],
    incident: &[Vec<(usize, bool)>],
    used: &mut [bool],
) -> (Vec<StitchSegment>, bool) {
    used[seed] = true;
    let start_node = ends[seed].0;
    let mut segments = vec![StitchSegment {
        edge: seed,
        reversed: false,
    }];
    let mut node = ends[seed].1;
    let mut closed = false;
    loop {
        if node == start_node {
            closed = true;
            break;
        }
        let Some(&(edge, at_start)) = incident[node].iter().find(|(edge, _)| !used[*edge]) else {
            break;
        };
        used[edge] = true;
        segments.push(StitchSegment {
            edge,
            reversed: !at_start,
        });
        node = if at_start { ends[edge].1 } else { ends[edge].0 };
    }
    if !closed {
        let mut head = Vec::new();
        let mut node = start_node;
        while let Some(&(edge, at_start)) = incident[node].iter().find(|(edge, _)| !used[*edge]) {
            used[edge] = true;
            head.push(StitchSegment {
                edge,
                reversed: at_start,
            });
            node = if at_start { ends[edge].1 } else { ends[edge].0 };
        }
        head.reverse();
        head.extend(segments);
        segments = head;
    }
    (segments, closed)
}

/// Resolve the single hatch plane from the classified shapes and stitched
/// loops (same rule as the HATCH creation path).
fn resolve_plane(shapes: &[Shape], stitched: &[StitchedLoop]) -> Option<HatchPlane> {
    let first = shapes.first()?;

    let mut normal: Option<Point3> = None;
    for shape in shapes {
        let Some(declared) = shape.declared_normal() else {
            continue;
        };
        let unit = unit_vec(declared)?;
        match normal {
            None => normal = Some(unit),
            Some(existing) => {
                if dot(existing, unit) < 1.0 - 1e-9 {
                    return None;
                }
            }
        }
    }
    let normal = match normal {
        Some(normal) => normal,
        None => {
            let mut found = None;
            for shape in shapes {
                if let Shape::Polyline { points, .. } = shape {
                    found = Some(newell_normal(points)?);
                    break;
                }
            }
            if found.is_none() {
                if let Some(loop_) = stitched.first() {
                    found = Some(newell_normal(&loop_.points)?);
                }
            }
            found?
        }
    };
    let elevation = dot(first.reference_point(), normal);
    if !elevation.is_finite() {
        return None;
    }
    let plane = HatchPlane::new(normal, elevation);
    if !boundaries_on_plane(&plane, shapes, stitched) {
        return None;
    }
    Some(plane)
}

/// Whether every shape plane point and every stitched-loop vertex lies on
/// `plane` within the creation path's relative tolerance.
fn boundaries_on_plane(plane: &HatchPlane, shapes: &[Shape], stitched: &[StitchedLoop]) -> bool {
    let Some(normal) = unit_vec(plane.normal) else {
        return false;
    };
    if !plane.elevation.is_finite() {
        return false;
    }
    let magnitude = plane_magnitude(shapes, stitched);
    let tolerance = PLANE_TOLERANCE * (1.0 + magnitude);
    let on_plane = |point: Point3| (dot(point, normal) - plane.elevation).abs() <= tolerance;
    for shape in shapes {
        if !shape
            .plane_points()
            .into_iter()
            .all(|point| on_plane(point))
        {
            return false;
        }
    }
    for loop_ in stitched {
        if !loop_.points.iter().all(|point| on_plane(*point)) {
            return false;
        }
    }
    true
}

fn plane_magnitude(shapes: &[Shape], stitched: &[StitchedLoop]) -> f64 {
    let mut magnitude = 0.0f64;
    for point in shapes.iter().flat_map(Shape::plane_points).chain(
        stitched
            .iter()
            .flat_map(|loop_| loop_.points.iter().copied()),
    ) {
        magnitude = magnitude
            .max(point.x.abs())
            .max(point.y.abs())
            .max(point.z.abs());
    }
    magnitude
}

fn newell_normal(points: &[Point3]) -> Option<Point3> {
    if points.len() < 3 {
        return None;
    }
    let mut normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        normal.x += (a.y - b.y) * (a.z + b.z);
        normal.y += (a.z - b.z) * (a.x + b.x);
        normal.z += (a.x - b.x) * (a.y + b.y);
    }
    let mut min = points[0];
    let mut max = points[0];
    for point in points {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    let span = (max.x - min.x).hypot(max.y - min.y).hypot(max.z - min.z);
    let length = normal.x.hypot(normal.y).hypot(normal.z);
    if !length.is_finite() || !span.is_finite() || length <= 1e-12 * (span * span).max(1e-24) {
        return None;
    }
    if is_xy_parallel(points) {
        return Some(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
    }
    unit_vec(normal)
}

fn is_xy_parallel(points: &[Point3]) -> bool {
    let Some(first) = points.first() else {
        return true;
    };
    let magnitude = points.iter().fold(1.0f64, |m, p| {
        m.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    points
        .iter()
        .all(|p| (p.z - first.z).abs() <= 1e-9 * magnitude)
}

/// Build the OCS-2D loop of one association path on `plane`.
fn loop_from_path(path: &PreparedPath, plane: &HatchPlane) -> Option<HatchLoop> {
    let to_2d = plane_projection(plane);
    let flags = HatchLoopFlags(HatchLoopFlags::POLYLINE);
    if path.is_stitch {
        let loop_ = path.stitched.first()?;
        let mut points = Vec::with_capacity(loop_.segments.len());
        let mut bulges = Vec::with_capacity(loop_.segments.len());
        for (index, segment) in loop_.segments.iter().enumerate() {
            points.push(to_2d(loop_.points[index]));
            let shape = &path.shapes[*path.edge_shape.get(segment.edge)?];
            bulges.push(segment_bulge(shape, segment.reversed, plane)?);
        }
        return Some(HatchLoop::new(points, bulges, flags));
    }
    let shape = path.shapes.first()?;
    match shape {
        Shape::Circle { center, radius, .. } => {
            let center = to_2d(*center);
            let bulge = std::f64::consts::FRAC_PI_8.tan();
            let points = (0..4)
                .map(|index| {
                    let angle = index as f64 * std::f64::consts::FRAC_PI_2;
                    let (sin, cos) = angle.sin_cos();
                    [center[0] + radius * cos, center[1] + radius * sin]
                })
                .collect();
            Some(HatchLoop::new(points, vec![bulge; 4], flags))
        }
        Shape::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let major_unit = unit_vec(*major_axis)?;
            let normal_unit = unit_vec(*normal)?;
            let major_length = length(*major_axis);
            if !major_length.is_finite() || major_length <= 0.0 {
                return None;
            }
            let minor = scale(cross(normal_unit, major_unit), major_length * ratio.abs());
            let points = (0..ELLIPSE_SEGMENTS)
                .map(|index| {
                    let t = start + sweep * index as f64 / ELLIPSE_SEGMENTS as f64;
                    let (sin, cos) = t.sin_cos();
                    to_2d(add(
                        *center,
                        add(scale(*major_axis, cos), scale(minor, sin)),
                    ))
                })
                .collect();
            Some(HatchLoop::new(points, vec![0.0; ELLIPSE_SEGMENTS], flags))
        }
        Shape::Polyline { points, bulges } => {
            let points = points.iter().map(|point| to_2d(*point)).collect::<Vec<_>>();
            let bulges = if bulges.is_empty() {
                vec![0.0; points.len()]
            } else {
                bulges.clone()
            };
            Some(HatchLoop::new(points, bulges, flags))
        }
        Shape::Line { .. } | Shape::Arc { .. } => None,
    }
}

fn segment_bulge(shape: &Shape, reversed: bool, plane: &HatchPlane) -> Option<f64> {
    match shape {
        Shape::Line { .. } => Some(0.0),
        Shape::Arc { normal, sweep, .. } => {
            let normal = unit_vec(*normal)?;
            if dot(normal, plane.normal) <= 0.0 {
                return None;
            }
            let sweep = if reversed { -*sweep } else { *sweep };
            Some((sweep / 4.0).tan())
        }
        _ => None,
    }
}

fn plane_projection(plane: &HatchPlane) -> impl Fn(Point3) -> [f64; 2] {
    let origin = plane.to_world([0.0, 0.0]);
    let axis_x = sub(plane.to_world([1.0, 0.0]), origin);
    let axis_y = sub(plane.to_world([0.0, 1.0]), origin);
    move |point: Point3| {
        let relative = sub(point, origin);
        [dot(relative, axis_x), dot(relative, axis_y)]
    }
}

fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn unit_vec(v: Point3) -> Option<Point3> {
    let len = length(v);
    if !len.is_finite() || len <= 1e-12 {
        None
    } else {
        Some(scale(v, 1.0 / len))
    }
}
