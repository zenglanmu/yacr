#![allow(unused_imports, unused_macros)]
use super::*;

/// Number of chords a full selected ellipse is sampled into.
///
/// A sampled ellipse boundary is the declared approximation (a true ellipse is
/// not a circular arc); 64 chords keep the visible boundary within about 0.1% of
/// the curve radius while staying small in the DXF file.
pub(crate) const ELLIPSE_SEGMENTS: usize = 64;
/// The relative-plane tolerance: `1e-9` scaled by the boundary magnitude plus
/// one, so large drawings are not rejected for floating-point noise and exact
/// coincidences are still exact.
pub(crate) fn plane_tolerance(magnitude: f64) -> f64 {
    1e-9 * (1.0 + magnitude)
}
/// One accepted boundary entity, classified from its stored geometry.
pub(crate) enum BoundaryShape {
    Circle {
        object: EntityId,
        center: Point3,
        normal: Point3,
        radius: f64,
    },
    Ellipse {
        object: EntityId,
        center: Point3,
        normal: Point3,
        major_axis: Point3,
        ratio: f64,
        start: f64,
        sweep: f64,
    },
    Polyline {
        object: EntityId,
        points: Vec<Point3>,
        bulges: Vec<f64>,
    },
    /// One `LINE` boundary edge, directed `start -> end` as stored.
    Line {
        object: EntityId,
        start: Point3,
        end: Point3,
    },
    /// One `ARC` boundary edge, directed along its sweep (a full turn is split
    /// into four quarter edges, see [`boundary_shapes`]).
    ///
    /// `start_point`/`end_point` are the arc's own endpoints, computed with the
    /// same AutoCAD arbitrary-axis frame the tessellator draws it in.
    Arc {
        object: EntityId,
        center: Point3,
        normal: Point3,
        sweep: f64,
        start_point: Point3,
        end_point: Point3,
    },
}
impl BoundaryShape {
    pub(crate) fn object(&self) -> EntityId {
        match self {
            Self::Circle { object, .. }
            | Self::Ellipse { object, .. }
            | Self::Polyline { object, .. }
            | Self::Line { object, .. }
            | Self::Arc { object, .. } => *object,
        }
    }

    /// A point guaranteed to lie on the entity's plane.
    pub(crate) fn reference_point(&self) -> Point3 {
        match self {
            Self::Circle { center, .. } | Self::Ellipse { center, .. } => *center,
            Self::Polyline { points, .. } => points[0],
            Self::Line { start, .. } => *start,
            Self::Arc { center, .. } => *center,
        }
    }

    /// Every point that has to lie on the hatch plane.
    ///
    /// A circle/ellipse only needs its center (the normal is checked separately);
    /// an arc adds both endpoints; a line both endpoints; a polyline all vertices.
    pub(crate) fn plane_points(&self) -> Vec<Point3> {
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

    /// The plane normal the entity itself declares, if any.
    ///
    /// A circle/ellipse/arc stores an extrusion normal; a line has none and a
    /// polyline has none either (its points imply the plane), so those never
    /// constrain the shared normal.
    pub(crate) fn declared_normal(&self) -> Option<Point3> {
        match self {
            Self::Circle { normal, .. }
            | Self::Ellipse { normal, .. }
            | Self::Arc { normal, .. } => Some(*normal),
            Self::Polyline { .. } | Self::Line { .. } => None,
        }
    }

    /// Whether this shape is a single `LINE`/`ARC` edge that must be stitched.
    pub(crate) fn is_stitch_edge(&self) -> bool {
        matches!(self, Self::Line { .. } | Self::Arc { .. })
    }
}
/// The stitched result: the world-space loops plus the edge → shape mapping.
pub(crate) struct StitchedBoundary {
    /// `edge_shape[i]` is the index in `BoundaryShape` order of stitcher edge `i`.
    pub(crate) edge_shape: Vec<usize>,
    pub(crate) loops: Vec<StitchedLoop>,
}
/// Feed every selected `LINE`/`ARC` shape to the stitcher, in selection order.
///
/// The stitcher itself knows nothing about entities or arcs: it chains endpoints
/// and reports which edge index each loop segment consumes, in which direction.
/// `edge_shape` maps those indices back to the classified shapes so the bulge of
/// each segment and its entity id stay available.
///
/// `gap_tolerance` is the session `HPGAPTOL` value; a positive value lets the
/// stitcher bridge open chains whose free endpoints are within it (the bridge
/// segments have no source shape and bulge `0`; see [`super::super::hatch_stitch`]).
pub(crate) fn stitch_boundary(
    shapes: &[BoundaryShape],
    gap_tolerance: f64,
) -> CadResult<StitchedBoundary> {
    let mut edge_shape = Vec::new();
    let mut edges = Vec::new();
    for (index, shape) in shapes.iter().enumerate() {
        if !shape.is_stitch_edge() {
            continue;
        }
        let (start, end) = match shape {
            BoundaryShape::Line { start, end, .. } => (*start, *end),
            BoundaryShape::Arc {
                start_point,
                end_point,
                ..
            } => (*start_point, *end_point),
            _ => unreachable!("is_stitch_edge only covers Line/Arc"),
        };
        edge_shape.push(index);
        edges.push(StitchEdge { start, end });
    }
    let loops = stitch_edges(&edges, gap_tolerance)?;
    Ok(StitchedBoundary { edge_shape, loops })
}
impl StitchedBoundary {
    /// How many `LINE`/`ARC` edges were chained (the summary diagnostic echoes it).
    pub(crate) fn edge_count(&self) -> usize {
        self.edge_shape.len()
    }

    /// How many `HPGAPTOL` gap bridges the stitched loops consumed (each is one
    /// straight segment between two formerly free endpoints; not a source
    /// entity).
    pub(crate) fn bridged_gaps(&self) -> usize {
        self.loops.iter().map(|loop_| loop_.bridges).sum()
    }

    /// The entity a loop is reported under when a plane refusal must name one:
    /// the first consumed edge's source entity.
    pub(crate) fn object(&self, shapes: &[BoundaryShape], loop_: &StitchedLoop) -> EntityId {
        loop_
            .segments
            .iter()
            .find(|segment| segment.edge < self.edge_shape.len())
            .map(|segment| shapes[self.edge_shape[segment.edge]].object())
            .unwrap_or(EntityId(0))
    }
}
/// Classify every selected entity, refusing unsupported/non-finite input by name.
///
/// An `ARC` covering a full turn is emitted as **four quarter edges** (with the
/// same sweep sign), for the same reason the circle loop uses four quarters: the
/// creation-path validator measures a chord ring and needs at least three
/// vertices, and an arc whose endpoints coincide would otherwise collapse into one
/// node. Each sub-edge keeps the source entity id, so a refusal still names it.
pub(crate) fn boundary_shapes(sources: &[DbEntity]) -> CadResult<Vec<BoundaryShape>> {
    if sources.is_empty() {
        return Err(CadError::InvalidInput(
            "HATCH needs at least one selected boundary entity".into(),
        ));
    }
    let mut shapes = Vec::with_capacity(sources.len());
    for source in sources {
        let object = source.id;
        let produced = match &source.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                if !is_finite_point(*center) || !is_finite_point(*normal) {
                    return Err(non_finite_refusal(object, "circle"));
                }
                if !radius.is_finite() || *radius <= 0.0 {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (circle) must have a positive finite radius, \
                         got {radius}",
                        object.0
                    )));
                }
                if unit(*normal).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (circle) has a degenerate normal",
                        object.0
                    )));
                }
                vec![BoundaryShape::Circle {
                    object,
                    center: *center,
                    normal: *normal,
                    radius: *radius,
                }]
            }
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                if !is_finite_point(*center)
                    || !is_finite_point(*normal)
                    || !is_finite_point(*major_axis)
                    || !start.is_finite()
                    || !sweep.is_finite()
                    || !ratio.is_finite()
                {
                    return Err(non_finite_refusal(object, "ellipse"));
                }
                if unit(*normal).is_none() || unit(*major_axis).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (ellipse) has a degenerate normal or major axis",
                        object.0
                    )));
                }
                if sweep.abs() < std::f64::consts::TAU - 1e-9 {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (ellipse) is an arc, not a closed loop; \
                         hatch.boundary_open (only a full ellipse can be a boundary)",
                        object.0
                    )));
                }
                if ratio.abs() <= 0.0 {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (ellipse) has a degenerate minor axis",
                        object.0
                    )));
                }
                vec![BoundaryShape::Ellipse {
                    object,
                    center: *center,
                    normal: *normal,
                    major_axis: *major_axis,
                    ratio: *ratio,
                    start: *start,
                    sweep: *sweep,
                }]
            }
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                if !*closed {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} is an open polyline; hatch.boundary_open (only a \
                         closed polyline can be a boundary — an open polyline is not stitched, \
                         only LINE/ARC edges are)",
                        object.0
                    )));
                }
                if points.len() < 3 {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (polyline) has fewer than three vertices",
                        object.0
                    )));
                }
                if !points.iter().all(|point| is_finite_point(*point))
                    || !bulges.iter().all(|bulge| bulge.is_finite())
                {
                    return Err(non_finite_refusal(object, "polyline"));
                }
                if !bulges.is_empty() && bulges.len() != points.len() {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (polyline) has {} bulge(s) for {} vertices",
                        object.0,
                        bulges.len(),
                        points.len()
                    )));
                }
                vec![BoundaryShape::Polyline {
                    object,
                    points: points.clone(),
                    bulges: bulges.clone(),
                }]
            }
            SemanticGeometry::Line { start, end } => {
                if !is_finite_point(*start) || !is_finite_point(*end) {
                    return Err(non_finite_refusal(object, "line"));
                }
                if distance(*start, *end) <= STITCH_TOLERANCE {
                    return Err(degenerate_edge_refusal(
                        object,
                        "line",
                        &format!(
                            "zero length — shorter than the stitching tolerance \
                             {STITCH_TOLERANCE:e} world units — so it has no direction to chain"
                        ),
                    ));
                }
                vec![BoundaryShape::Line {
                    object,
                    start: *start,
                    end: *end,
                }]
            }
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                if !is_finite_point(*center) || !is_finite_point(*normal) {
                    return Err(non_finite_refusal(object, "arc"));
                }
                if !start.is_finite() || !sweep.is_finite() {
                    return Err(non_finite_refusal(object, "arc"));
                }
                if !radius.is_finite() || *radius <= 0.0 {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (arc) must have a positive finite radius, got \
                         {radius}",
                        object.0
                    )));
                }
                if unit(*normal).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "HATCH boundary entity {} (arc) has a degenerate normal",
                        object.0
                    )));
                }
                if sweep.abs() <= DEGENERATE_SWEEP {
                    return Err(degenerate_edge_refusal(
                        object,
                        "arc",
                        &format!(
                            "zero sweep — got {sweep} rad, at or below the degenerate threshold \
                             {DEGENERATE_SWEEP:e} rad — so there is no arc to chain"
                        ),
                    ));
                }
                // The endpoints use the tessellator's arbitrary-axis frame, so the
                // stitched vertices sit exactly where the arc is drawn.
                let (axis_x, axis_y, _) = cad_geometry::arbitrary_axis(*normal);
                let point_at = |angle: f64| {
                    add(
                        *center,
                        add(
                            scale(axis_x, *radius * angle.cos()),
                            scale(axis_y, *radius * angle.sin()),
                        ),
                    )
                };
                // A full turn — or any arc whose own endpoints are within the
                // stitching tolerance, i.e. a loop by the same endpoint rule — is
                // split into four quarter edges (see the doc above).
                let closes = sweep.abs() >= std::f64::consts::TAU - 1e-9
                    || distance(point_at(*start), point_at(*start + *sweep)) <= STITCH_TOLERANCE;
                let pieces = if closes { 4 } else { 1 };
                let step = *sweep / pieces as f64;
                (0..pieces)
                    .map(|index| {
                        let from = *start + step * index as f64;
                        let to = from + step;
                        BoundaryShape::Arc {
                            object,
                            center: *center,
                            normal: *normal,
                            sweep: step,
                            start_point: point_at(from),
                            end_point: point_at(to),
                        }
                    })
                    .collect()
            }
            other => {
                return Err(CadError::InvalidInput(format!(
                    "HATCH cannot use {} (entity {}) as a boundary; \
                     hatch.boundary_unsupported (accepted boundaries are a circle, a full \
                     ellipse, a closed polyline, and LINE/ARC edges stitched into closed loops)",
                    geometry_kind(other),
                    object.0
                )));
            }
        };
        shapes.extend(produced);
    }
    Ok(shapes)
}
/// A `LINE`/`ARC` edge that cannot take part in stitching is refused by name
/// **before** any node clustering happens.
pub(crate) fn degenerate_edge_refusal(object: EntityId, kind: &str, detail: &str) -> CadError {
    CadError::InvalidInput(format!(
        "HATCH boundary entity {} ({kind}) is degenerate: hatch.boundary_degenerate ({detail})",
        object.0
    ))
}
