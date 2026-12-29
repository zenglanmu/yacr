//! `TOPOSURFACE`: turn the selected closed straight boundary into a terrain mesh.
//!
//! The boundary is the current selection: whole top-level model-space `LINE`
//! rows (or one closed straight `LWPOLYLINE`) forming exactly one closed ring.
//! The ring must be planar and convex; the plane may be any plane, not only one
//! parallel to XY. The command writes one `AcDbSubDMesh` row whose vertices are
//! the ring corners in traversal order and whose triangles are the fan
//! `[0, i, i + 1]` from the first corner, plus its declared BIM identity in the
//! same revision and the same undo step.
//!
//! # Honest limits
//!
//! * The surface is one planar face; no curvature, breaklines, holes or grade
//!   points are modelled and the psets record the values the command computed.
//! * No solid modeler is needed: a mesh is not an exact B-rep body.
//! * Areas are drawing units (the document unit context owns display
//!   conversion), never silently relabelled as metres.

use super::*;

use cad_db::{BimProperty, BimValue};
use cad_domain::Mesh;

/// Endpoint coincidence tolerance of the boundary ring (drawing units).
const RING_TOLERANCE: f64 = 1e-6;
/// Out-of-plane distance tolerance relative to the boundary's own span.
const PLANE_TOLERANCE: f64 = 1e-6;
/// Turn-sign tolerance relative to the two edge lengths.
const CONVEX_TOLERANCE: f64 = 1e-9;

/// An integer-valued declared property (counts are not lengths).
fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

fn near(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= RING_TOLERANCE
        && (a.y - b.y).abs() <= RING_TOLERANCE
        && (a.z - b.z).abs() <= RING_TOLERANCE
}

fn subtract(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn length(vector: Point3) -> f64 {
    dot(vector, vector).sqrt()
}

/// The analysed ring: ordered corners, fan triangles and true triangle area.
struct RingSurface {
    points: Vec<Point3>,
    triangles: Vec<[u32; 3]>,
    area: f64,
}

/// The straight boundary edges the selection names, before ordering.
fn selected_edges(
    app: &Application,
    document: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<Vec<(Point3, Point3)>> {
    let drawing = app.drawing(document)?;
    let mut seen: Vec<EntityId> = Vec::new();
    let mut edges: Vec<(Point3, Point3)> = Vec::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "toposurface.selection",
                "the selected row belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "toposurface.selection",
                "TOPOSURFACE reads whole top-level entities, never a block member or a \
                 sub-element",
            ));
        }
        if seen.contains(&reference.entity) {
            continue;
        }
        seen.push(reference.entity);
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "toposurface.selection",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "toposurface.selection",
                format!("entity {} is not in model space", entity.id.0),
            ));
        }
        if drawing.entity_render_attributes(entity.id).construction {
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => edges.push((*start, *end)),
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                if !closed {
                    return Err(invalid(
                        "toposurface.profile",
                        format!("polyline {} is open", entity.id.0),
                    ));
                }
                if points.len() < 3 {
                    return Err(invalid(
                        "toposurface.degenerate",
                        format!(
                            "polyline {} has {} vertices; a boundary needs at least 3",
                            entity.id.0,
                            points.len()
                        ),
                    ));
                }
                if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                    return Err(invalid(
                        "toposurface.profile",
                        format!(
                            "polyline {} has arc segments; TOPOSURFACE accepts straight \
                             boundaries only",
                            entity.id.0
                        ),
                    ));
                }
                for index in 0..points.len() {
                    edges.push((points[index], points[(index + 1) % points.len()]));
                }
            }
            other => {
                return Err(invalid(
                    "toposurface.profile",
                    format!(
                        "entity {} is {} ({}); TOPOSURFACE accepts LINE or a closed straight \
                         POLYLINE",
                        entity.id.0,
                        entity.object.type_key,
                        crate::app_extrude::geometry_name(other)
                    ),
                ))
            }
        }
    }
    Ok(edges)
}

/// Order the boundary edges into one closed traversal, reversing edges as needed.
fn order_ring(mut edges: Vec<(Point3, Point3)>) -> CadResult<Vec<(Point3, Point3)>> {
    if edges.is_empty() {
        return Err(invalid(
            "toposurface.closed",
            "no boundary line was selected",
        ));
    }
    if edges.iter().any(|(start, end)| near(*start, *end)) {
        return Err(invalid(
            "toposurface.degenerate",
            "a zero-length boundary edge cannot bound an area",
        ));
    }
    // Every endpoint must be used by exactly two edges (no branch, no open end).
    let mut endpoints: Vec<Point3> = Vec::with_capacity(edges.len() * 2);
    for (start, end) in &edges {
        for point in [*start, *end] {
            if !endpoints.iter().any(|candidate| near(*candidate, point)) {
                endpoints.push(point);
            }
        }
    }
    for point in &endpoints {
        let degree = edges
            .iter()
            .filter(|(start, end)| near(*start, *point) || near(*end, *point))
            .count();
        if degree != 2 {
            return Err(invalid(
                "toposurface.closed",
                format!(
                    "boundary endpoint ({}, {}, {}) is used by {degree} edges; a closed \
                     boundary needs exactly 2",
                    point.x, point.y, point.z
                ),
            ));
        }
    }
    // Walk the cycle from the first edge.
    let first = edges.remove(0);
    let mut ordered = vec![first];
    let mut current = first.1;
    while !edges.is_empty() {
        let Some(index) = edges
            .iter()
            .position(|(start, end)| near(*start, current) || near(*end, current))
        else {
            return Err(invalid(
                "toposurface.closed",
                "the selected edges do not form one closed chain",
            ));
        };
        let (start, end) = edges.remove(index);
        let (start, end) = if near(end, current) {
            (end, start)
        } else {
            (start, end)
        };
        current = end;
        ordered.push((start, end));
    }
    let first_start = ordered[0].0;
    if !near(current, first_start) {
        return Err(invalid(
            "toposurface.closed",
            "the selected edges do not close back onto the first endpoint",
        ));
    }
    for index in 0..ordered.len() {
        let end = ordered[index].1;
        let next_start = ordered[(index + 1) % ordered.len()].0;
        if !near(end, next_start) {
            return Err(invalid(
                "toposurface.closed",
                format!("boundary edge {index} does not meet the next edge"),
            ));
        }
    }
    Ok(ordered)
}

/// Check that `points` is a planar convex ring and build its fan surface.
fn analyse_ring(points: Vec<Point3>) -> CadResult<RingSurface> {
    let count = points.len();
    if count < 3 {
        return Err(invalid(
            "toposurface.degenerate",
            format!("a boundary needs at least 3 corners; got {count}"),
        ));
    }
    let origin = points[0];
    let mut scale = 0.0f64;
    for point in &points {
        scale = scale.max(length(subtract(*point, origin)));
    }
    if !(scale.is_finite() && scale > 0.0) {
        return Err(invalid(
            "toposurface.degenerate",
            "the boundary corners do not span a finite area",
        ));
    }
    // The plane normal from the first non-collinear triple of corners.
    let mut normal: Option<Point3> = None;
    'triple: for i in 1..count {
        for j in (i + 1)..count {
            let candidate = cross(subtract(points[i], origin), subtract(points[j], origin));
            let candidate_length = length(candidate);
            if candidate_length > 1e-12 * scale * scale {
                normal = Some(Point3 {
                    x: candidate.x / candidate_length,
                    y: candidate.y / candidate_length,
                    z: candidate.z / candidate_length,
                });
                break 'triple;
            }
        }
    }
    let Some(normal) = normal else {
        return Err(invalid(
            "toposurface.degenerate",
            "the boundary corners are collinear",
        ));
    };
    let plane_tolerance = PLANE_TOLERANCE * scale;
    for point in &points {
        let offset = dot(subtract(*point, origin), normal);
        if offset.abs() > plane_tolerance {
            return Err(invalid(
                "toposurface.plane",
                format!(
                    "corner ({}, {}, {}) leaves the boundary plane by {offset}",
                    point.x, point.y, point.z
                ),
            ));
        }
    }
    // An orthonormal in-plane frame for the convexity (turn-sign) test.
    let first_edge = subtract(points[1], origin);
    let first_length = length(first_edge);
    let u = Point3 {
        x: first_edge.x / first_length,
        y: first_edge.y / first_length,
        z: first_edge.z / first_length,
    };
    let v = cross(normal, u);
    let projected: Vec<(f64, f64)> = points
        .iter()
        .map(|point| {
            let offset = subtract(*point, origin);
            (dot(offset, u), dot(offset, v))
        })
        .collect();
    let mut positive = false;
    let mut negative = false;
    for index in 0..count {
        let previous = (index + count - 1) % count;
        let next = (index + 1) % count;
        let ax = projected[index].0 - projected[previous].0;
        let ay = projected[index].1 - projected[previous].1;
        let bx = projected[next].0 - projected[index].0;
        let by = projected[next].1 - projected[index].1;
        let turn = ax * by - ay * bx;
        let tolerance = CONVEX_TOLERANCE * ax.hypot(ay) * bx.hypot(by);
        if turn > tolerance {
            positive = true;
        } else if turn < -tolerance {
            negative = true;
        }
    }
    if positive && negative {
        return Err(invalid("toposurface.convex", "the boundary is not convex"));
    }
    let triangles: Vec<[u32; 3]> = (1..count - 1)
        .map(|index| [0, index as u32, index as u32 + 1])
        .collect();
    let mut area = 0.0f64;
    for triangle in &triangles {
        let a = points[triangle[0] as usize];
        let b = points[triangle[1] as usize];
        let c = points[triangle[2] as usize];
        area += 0.5 * length(cross(subtract(b, a), subtract(c, a)));
    }
    if !(area.is_finite() && area > 0.0) {
        return Err(invalid(
            "toposurface.degenerate",
            "the boundary encloses no area",
        ));
    }
    Ok(RingSurface {
        points,
        triangles,
        area,
    })
}

impl Application {
    /// `TOPOSURFACE [name]`.
    pub(crate) fn build_toposurface(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Toposurface(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "toposurface.payload",
                    "TOPOSURFACE takes [name] or no payload",
                ))
            }
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "toposurface.selection",
                "select the closed boundary rows of one planar convex region first",
            ));
        }
        let edges = selected_edges(self, command.document, &refs)?;
        let ordered = order_ring(edges)?;
        let points: Vec<Point3> = ordered.iter().map(|(start, _)| *start).collect();
        let surface = analyse_ring(points)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("toposurface.name", name)?,
            None => auto_name(drawing, "toposurface", "Toposurface"),
        };
        let vertex_count = surface.points.len() as i64;
        let triangle_count = surface.triangles.len() as i64;
        let area = surface.area;
        let psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Area", area),
                    integer_property("VertexCount", vertex_count),
                    integer_property("TriangleCount", triangle_count),
                    integer_property("BoundaryCount", vertex_count),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "toposurface"),
                    text_property("Name", &name),
                ],
            ),
        ];
        let mesh = Mesh {
            vertices: surface.points,
            triangles: surface.triangles,
            ..Mesh::default()
        };
        let element = native_element("toposurface", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Mesh(mesh),
                crate::app_drawing::MESH_TYPE_KEY,
            )
            .with_element(element)],
            "toposurface",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "toposurface.created".into(),
            message: format!(
                "TOPOSURFACE: created `{name}` with {vertex_count} vertices, \
                 {triangle_count} triangles and area {area}"
            ),
        }];
        Ok(outcome)
    }
}
