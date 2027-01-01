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
///
/// `gap_tolerance` is the transient `HPGAPTOL` value mirrored from the session
/// (`0.0` keeps the old no-bridge behaviour); a positive value lets the
/// `LINE`/`ARC` stitcher bridge free endpoints of an associated chain within it
/// (straight bridge segments, bulge `0`, never association sources).
pub(crate) fn append_hatch_updates(
    database: &DrawingDatabase,
    changes: &mut Vec<(EntityId, Option<DbEntity>)>,
    gap_tolerance: f64,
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
        let outcome = rebuild(
            database,
            &staged,
            entity,
            hatch.as_ref(),
            assoc,
            gap_tolerance,
        );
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

#[allow(clippy::large_enum_variant)]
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
    gap_tolerance: f64,
) -> Rebuild {
    match try_rebuild(database, staged, hatch_entity, hatch, assoc, gap_tolerance) {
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
    gap_tolerance: f64,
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
            let (edge_shape, loops) = stitch_shapes(&shapes, gap_tolerance)?;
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
fn stitch_shapes(shapes: &[Shape], gap_tolerance: f64) -> Option<(Vec<usize>, Vec<StitchedLoop>)> {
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
    let loops = stitch_edges(&edges, gap_tolerance)?;
    Some((edge_shape, loops))
}
