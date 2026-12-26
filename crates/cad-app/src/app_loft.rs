//! `LOFT`: linear loft between two or more closed planar profiles.
//!
//! Every profile must be a closed planar section (a closed straight LWPOLYLINE, a
//! LINE ring, a circle, a full ellipse, or a closed chain of LINE/ARC/partial
//! ELLIPSE edges) with the same vertex count. The planes may be **parallel or
//! skewed**: sections are ordered by their centroid projection along the first
//! profile's normal, and two sections that project to the same station are
//! refused as `loft.section_order` rather than guessed. Skewed planes are joined
//! by the same corresponding-edge bands; the command emits `loft.skewed_sections`
//! and, when a band is not planar, splits that quad into two planar triangles
//! (`loft.approx_side`). Circles/full ellipses are sampled into 48-vertex rings
//! and each ARC/partial ELLIPSE edge into 16 points, labelled
//! `loft.approx_section`. A lone open arc or partial ellipse is refused because
//! it is not a closed profile. Both profile rows stay as drawn, and the result is
//! one ordinary `AcDb3dSolid` in one transaction / one undo.
//! `LOFT CLOSED` additionally joins the last section back to the first with no
//! end caps; it needs at least three sections (`loft.closed_sections`).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::solids::SOLID_TYPE_KEY;
use crate::app_follow_me::{
    add, check_planar, check_simple, dot, length, mul, normalize, plane_basis, profile_plane,
    same_point, sample_circle, sub,
};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepCurve, BrepData, BrepFace, BrepLoop,
    BrepPlacement, BrepShell, BrepSurface, Completeness, DocumentId, EntityId, Mesh, Point3,
    Precision, SelectionRef, SemanticGeometry,
};
use cad_geometry::arbitrary_axis;

/// How close two normals must be to count as parallel.
const PARALLEL_TOLERANCE: f64 = 1e-6;
/// Relative tolerance for the side-quad coplanarity check.
const PLANAR_TOLERANCE: f64 = 1e-7;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn reframe(error: CadError) -> CadError {
    match error {
        CadError::InvalidInput(message) => {
            CadError::InvalidInput(message.replacen("followme.", "loft.", 1))
        }
        other => other,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn normalized(v: Point3) -> Option<Point3> {
    let length = v.x.hypot(v.y).hypot(v.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

/// One selected profile edge before it is chained and sampled.
#[derive(Clone)]
enum ProfileEdge {
    Line {
        start: Point3,
        end: Point3,
    },
    Arc {
        start: Point3,
        end: Point3,
        center: Point3,
        u: Point3,
        v: Point3,
        radius: f64,
        start_angle: f64,
        sweep: f64,
    },
    EllipseArc {
        start: Point3,
        end: Point3,
        center: Point3,
        major_unit: Point3,
        minor_unit: Point3,
        major: f64,
        minor: f64,
        start_angle: f64,
        sweep: f64,
    },
}

impl ProfileEdge {
    fn endpoints(&self) -> (Point3, Point3) {
        match self {
            ProfileEdge::Line { start, end }
            | ProfileEdge::Arc { start, end, .. }
            | ProfileEdge::EllipseArc { start, end, .. } => (*start, *end),
        }
    }

    fn reversed(&self) -> Self {
        match self {
            ProfileEdge::Line { start, end } => ProfileEdge::Line {
                start: *end,
                end: *start,
            },
            ProfileEdge::Arc {
                start,
                end,
                center,
                u,
                v,
                radius,
                start_angle,
                sweep,
            } => ProfileEdge::Arc {
                start: *end,
                end: *start,
                center: *center,
                u: *u,
                v: *v,
                radius: *radius,
                start_angle: *start_angle + *sweep,
                sweep: -*sweep,
            },
            ProfileEdge::EllipseArc {
                start,
                end,
                center,
                major_unit,
                minor_unit,
                major,
                minor,
                start_angle,
                sweep,
            } => ProfileEdge::EllipseArc {
                start: *end,
                end: *start,
                center: *center,
                major_unit: *major_unit,
                minor_unit: *minor_unit,
                major: *major,
                minor: *minor,
                start_angle: *start_angle + *sweep,
                sweep: -*sweep,
            },
        }
    }

    /// The edge's vertices, excluding its final endpoint (the next edge's start).
    fn sample_without_end(&self) -> Vec<Point3> {
        match self {
            ProfileEdge::Line { start, .. } => vec![*start],
            ProfileEdge::Arc {
                center,
                u,
                v,
                radius,
                start_angle,
                sweep,
                ..
            } => (0..16)
                .map(|index| {
                    let angle = *start_angle + *sweep * index as f64 / 16.0;
                    add(
                        *center,
                        add(
                            mul(*u, *radius * angle.cos()),
                            mul(*v, *radius * angle.sin()),
                        ),
                    )
                })
                .collect(),
            ProfileEdge::EllipseArc {
                center,
                major_unit,
                minor_unit,
                major,
                minor,
                start_angle,
                sweep,
                ..
            } => (0..16)
                .map(|index| {
                    let angle = *start_angle + *sweep * index as f64 / 16.0;
                    add(
                        *center,
                        add(
                            mul(*major_unit, *major * angle.cos()),
                            mul(*minor_unit, *minor * angle.sin()),
                        ),
                    )
                })
                .collect(),
        }
    }
}

/// Split profile edges into connected components by shared endpoints.
fn edge_components(edges: &[ProfileEdge]) -> Vec<Vec<ProfileEdge>> {
    let mut remaining: Vec<bool> = vec![true; edges.len()];
    let mut components = Vec::new();
    for start in 0..edges.len() {
        if !remaining[start] {
            continue;
        }
        let mut queue = vec![start];
        remaining[start] = false;
        let mut component = Vec::new();
        while let Some(index) = queue.pop() {
            let (a, b) = edges[index].endpoints();
            component.push(edges[index].clone());
            for other in 0..edges.len() {
                if !remaining[other] {
                    continue;
                }
                let (c, d) = edges[other].endpoints();
                if same_point(a, c) || same_point(a, d) || same_point(b, c) || same_point(b, d) {
                    remaining[other] = false;
                    queue.push(other);
                }
            }
        }
        components.push(component);
    }
    components
}

/// Walk a set of edges into one chain, reversing edges as needed.
fn order_edges(edges: &[ProfileEdge]) -> Option<Vec<ProfileEdge>> {
    if edges.is_empty() {
        return None;
    }
    let mut remaining: Vec<ProfileEdge> = edges.to_vec();
    let first = remaining.remove(0);
    let mut tail = first.endpoints().1;
    let mut chain = vec![first];
    while !remaining.is_empty() {
        let index = remaining.iter().position(|edge| {
            let (start, end) = edge.endpoints();
            same_point(start, tail) || same_point(end, tail)
        })?;
        let mut edge = remaining.remove(index);
        if same_point(edge.endpoints().1, tail) {
            edge = edge.reversed();
        }
        tail = edge.endpoints().1;
        chain.push(edge);
    }
    Some(chain)
}

/// Sample one closed edge chain into a polygon ring.
fn ring_from_edges(edges: &[ProfileEdge]) -> CadResult<(Vec<Point3>, bool)> {
    let Some(chain) = order_edges(edges) else {
        return Err(invalid(
            "loft.profile_open",
            "the selected edges do not form one closed chain",
        ));
    };
    let (start, _) = chain[0].endpoints();
    let (_, end) = chain[chain.len() - 1].endpoints();
    if !same_point(start, end) {
        return Err(invalid(
            "loft.profile_open",
            "the selected edge chain is open; LOFT needs a closed profile",
        ));
    }
    let mut ring = Vec::new();
    let mut sampled = false;
    for edge in &chain {
        sampled |= !matches!(edge, ProfileEdge::Line { .. });
        ring.extend(edge.sample_without_end());
    }
    if ring.len() < 3 {
        return Err(invalid(
            "loft.profile_degenerate",
            "the closed edge chain samples to fewer than three vertices",
        ));
    }
    Ok((ring, sampled))
}

fn loops_from_refs(
    drawing: &cad_db::DrawingDatabase,
    document: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<Vec<(Vec<Point3>, bool)>> {
    let mut loops: Vec<(Vec<Point3>, bool)> = Vec::new();
    let mut edges: Vec<ProfileEdge> = Vec::new();
    let mut seen: Vec<EntityId> = Vec::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "loft.foreign_document",
                "a selected profile belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "loft.not_addressable",
                "LOFT reads whole top-level profiles, never a block member or sub-element",
            ));
        }
        if seen.contains(&reference.entity) {
            continue;
        }
        seen.push(reference.entity);
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "loft.missing",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        if entity.space != cad_domain::SpaceId::Model {
            return Err(invalid(
                "loft.not_model_space",
                format!("entity {} is not in model space", entity.id.0),
            ));
        }
        // Construction geometry is not a loft section/edge: skip it so a
        // construction curve inside a section selection cannot join the ring.
        if drawing.entity_render_attributes(entity.id).construction {
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                if !*closed {
                    return Err(invalid(
                        "loft.profile_open",
                        format!("polyline {} is not closed", entity.id.0),
                    ));
                }
                if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                    return Err(invalid(
                        "loft.profile_unsupported",
                        format!(
                            "polyline {} has arc segments; LOFT accepts straight polygons only",
                            entity.id.0
                        ),
                    ));
                }
                if points.len() < 3 {
                    return Err(invalid(
                        "loft.profile_degenerate",
                        format!("polyline {} has fewer than three vertices", entity.id.0),
                    ));
                }
                loops.push((points.clone(), false));
            }
            SemanticGeometry::Line { start, end } => edges.push(ProfileEdge::Line {
                start: *start,
                end: *end,
            }),
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "loft.profile_degenerate",
                        "a circle profile has no positive radius",
                    ));
                }
                loops.push((sample_circle(*center, *normal, *radius), true));
            }
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
                ..
            } => {
                let major = length(*major_axis);
                if !(major.is_finite() && major > 0.0) || !(ratio.is_finite() && *ratio > 0.0) {
                    return Err(invalid(
                        "loft.profile_degenerate",
                        "an ellipse profile has a non-positive axis or ratio",
                    ));
                }
                let major_unit = normalized(*major_axis).ok_or_else(|| {
                    invalid(
                        "loft.profile_degenerate",
                        "the ellipse major axis has no direction",
                    )
                })?;
                let minor_unit = normalized(cross(*normal, major_unit)).ok_or_else(|| {
                    invalid(
                        "loft.profile_degenerate",
                        "the ellipse normal and major axis do not define a plane",
                    )
                })?;
                let minor = major * *ratio;
                let point_at = |angle: f64| {
                    add(
                        *center,
                        add(
                            mul(major_unit, major * angle.cos()),
                            mul(minor_unit, minor * angle.sin()),
                        ),
                    )
                };
                if sweep.abs() >= std::f64::consts::TAU - 1e-9 {
                    let mut points = Vec::with_capacity(48);
                    for index in 0..48 {
                        points.push(point_at(
                            *start + std::f64::consts::TAU * index as f64 / 48.0,
                        ));
                    }
                    loops.push((points, true));
                } else {
                    if sweep.abs() <= 1e-9 {
                        return Err(invalid(
                            "loft.profile_degenerate",
                            "a partial ellipse has zero sweep",
                        ));
                    }
                    let start_point = point_at(*start);
                    let end_point = point_at(*start + *sweep);
                    edges.push(ProfileEdge::EllipseArc {
                        start: start_point,
                        end: end_point,
                        center: *center,
                        major_unit,
                        minor_unit,
                        major,
                        minor,
                        start_angle: *start,
                        sweep: *sweep,
                    });
                }
            }
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "loft.profile_degenerate",
                        "an arc profile has no positive radius",
                    ));
                }
                let axis = normalize(*normal).ok_or_else(|| {
                    invalid("loft.profile_degenerate", "an arc profile has no plane")
                })?;
                let (u, v, _) = arbitrary_axis(axis);
                let point_at = |angle: f64| {
                    add(
                        *center,
                        add(mul(u, *radius * angle.cos()), mul(v, *radius * angle.sin())),
                    )
                };
                if sweep.abs() >= std::f64::consts::TAU - 1e-9 {
                    loops.push((sample_circle(*center, axis, *radius), true));
                } else {
                    if sweep.abs() <= 1e-9 {
                        return Err(invalid(
                            "loft.profile_degenerate",
                            "an arc profile has zero sweep",
                        ));
                    }
                    let start_point = point_at(*start);
                    let end_point = point_at(*start + *sweep);
                    edges.push(ProfileEdge::Arc {
                        start: start_point,
                        end: end_point,
                        center: *center,
                        u,
                        v,
                        radius: *radius,
                        start_angle: *start,
                        sweep: *sweep,
                    });
                }
            }
            _ => {
                return Err(invalid(
                    "loft.profile_unsupported",
                    format!(
                        "entity {} is not a closed straight-line profile",
                        entity.id.0
                    ),
                ))
            }
        }
    }
    for component in edge_components(&edges) {
        loops.push(ring_from_edges(&component)?);
    }
    if loops.len() < 2 {
        return Err(invalid(
            "loft.profile_count",
            format!(
                "LOFT needs at least two closed profiles, got {}",
                loops.len()
            ),
        ));
    }
    Ok(loops)
}

/// One planar polygon ready for the loft.
struct Section {
    points: Vec<Point3>,
    normal: Point3,
    origin: Point3,
    /// Whether the section is a sampled circle/ellipse rather than a polygon.
    sampled: bool,
}

fn section(points: Vec<Point3>, sampled: bool) -> CadResult<Section> {
    if points.len() < 3 {
        return Err(invalid(
            "loft.profile_degenerate",
            "a profile has fewer than three vertices",
        ));
    }
    let (normal, origin) = profile_plane(&points).map_err(reframe)?;
    check_planar(&points, normal, origin).map_err(reframe)?;
    check_simple(&points).map_err(reframe)?;
    Ok(Section {
        points,
        normal,
        origin,
        sampled,
    })
}

fn plane_face(id: u32, cycle: &[Point3]) -> CadResult<BrepFace> {
    let origin = cycle[0];
    let u_dir = normalized(sub(cycle[1], origin))
        .ok_or_else(|| invalid("loft.degenerate", "a face edge has zero length"))?;
    let normal = normalized(cross(sub(cycle[1], origin), sub(cycle[2], origin)))
        .ok_or_else(|| invalid("loft.degenerate", "a face cycle is collinear or degenerate"))?;
    Ok(BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    })
}

/// Rotate `top` so its vertex `offset` lines up with `bottom[0]`.
fn rotated_ring(top: &[Point3], offset: usize) -> Vec<Point3> {
    (0..top.len())
        .map(|index| top[(index + offset) % top.len()])
        .collect()
}

/// The offset that minimises the squared distance between corresponding vertices.
fn best_offset(bottom: &[Point3], top: &[Point3]) -> usize {
    let mut best = 0usize;
    let mut best_cost = f64::INFINITY;
    for offset in 0..top.len() {
        let cost: f64 = (0..bottom.len())
            .map(|index| {
                let d = sub(bottom[index], top[(index + offset) % top.len()]);
                d.x * d.x + d.y * d.y + d.z * d.z
            })
            .sum();
        if cost < best_cost {
            best_cost = cost;
            best = offset;
        }
    }
    best
}

/// Append one side band between two aligned section rings: each corresponding
/// edge pair becomes one planar quad, or two planar triangles when twisted.
#[allow(clippy::too_many_arguments)]
fn push_side_band(
    lower: &[Point3],
    upper: &[Point3],
    count: usize,
    faces: &mut Vec<BrepFace>,
    face_id: &mut u32,
    split_sides: &mut bool,
    scale: &mut f64,
) -> CadResult<()> {
    for index in 0..count {
        let next = (index + 1) % count;
        let quad = [lower[index], lower[next], upper[next], upper[index]];
        let normal = normalized(cross(sub(quad[1], quad[0]), sub(quad[2], quad[0])))
            .ok_or_else(|| invalid("loft.degenerate", "a side quad is degenerate"))?;
        let height = dot(sub(quad[3], quad[0]), normal).abs();
        *scale = (*scale).max(dot(sub(quad[1], quad[0]), sub(quad[1], quad[0])).sqrt());
        if height > PLANAR_TOLERANCE * (1.0 + *scale) {
            // A twisted band has no planar quad; split it into two planar
            // triangles and label the band as a faceted approximation.
            faces.push(plane_face(*face_id, &[quad[0], quad[1], quad[2]])?);
            *face_id += 1;
            faces.push(plane_face(*face_id, &[quad[0], quad[2], quad[3]])?);
            *face_id += 1;
            *split_sides = true;
        } else {
            faces.push(plane_face(*face_id, &quad)?);
            *face_id += 1;
        }
    }
    Ok(())
}

fn loft_solid(
    mut sections: Vec<Section>,
    closed: bool,
) -> CadResult<(BrepData, Mesh, bool, bool)> {
    if sections.len() < 2 {
        return Err(invalid(
            "loft.profile_count",
            "LOFT needs at least two closed profiles",
        ));
    }
    let up = sections[0].normal;
    let mut skewed = false;
    for section in &mut sections {
        let alignment = dot(up, section.normal);
        if alignment.abs() < 1.0 - PARALLEL_TOLERANCE {
            skewed = true;
        }
        if alignment < 0.0 {
            section.points.reverse();
            section.normal = Point3 {
                x: -section.normal.x,
                y: -section.normal.y,
                z: -section.normal.z,
            };
        }
    }
    let anchor = sections[0].origin;
    sections
        .sort_by(|a, b| dot(sub(a.origin, anchor), up).total_cmp(&dot(sub(b.origin, anchor), up)));
    for pair in sections.windows(2) {
        if dot(sub(pair[1].origin, pair[0].origin), up).abs() <= 1e-9 {
            return Err(invalid(
                "loft.section_order",
                "two sections project to the same station along the loft axis, so their order is                  ambiguous",
            ));
        }
    }
    let count = sections[0].points.len();
    if sections.iter().any(|section| section.points.len() != count) {
        return Err(invalid(
            "loft.vertex_count",
            "the profiles do not all have the same vertex count",
        ));
    }
    let first_points = sections[0].points.clone();
    for section in sections.iter_mut().skip(1) {
        let offset = best_offset(&first_points, &section.points);
        section.points = rotated_ring(&section.points, offset);
    }

    let mut split_sides = false;
    let mut scale: f64 = 0.0;
    // A closed loft joins the last ring back to the first and leaves out both
    // end caps, so every section ring is shared by two side bands.
    let band_count = if closed {
        sections.len()
    } else {
        sections.len() - 1
    };
    let mut faces = Vec::with_capacity(if closed {
        band_count * count
    } else {
        2 + band_count * count
    });
    let mut face_id = 0u32;
    if !closed {
        let mut bottom = sections[0].points.clone();
        bottom.reverse();
        faces.push(plane_face(0, &bottom)?);
        faces.push(plane_face(1, &sections[sections.len() - 1].points)?);
        face_id = 2;
    }
    for band in 0..band_count {
        let lower = &sections[band];
        let upper = &sections[(band + 1) % sections.len()];
        push_side_band(
            &lower.points,
            &upper.points,
            count,
            &mut faces,
            &mut face_id,
            &mut split_sides,
            &mut scale,
        )?;
    }

    let mut vertices = Vec::with_capacity(sections.len() * count);
    for section in &sections {
        vertices.extend(section.points.iter().copied());
    }
    let mut triangles = Vec::with_capacity(
        if closed { 0 } else { 2 * (count - 2) } + 2 * count * band_count,
    );
    if !closed {
        for index in 1..count - 1 {
            triangles.push([0, (index + 1) as u32, index as u32]);
        }
        let top_base = ((sections.len() - 1) * count) as u32;
        for index in 1..count - 1 {
            triangles.push([
                top_base,
                top_base + index as u32,
                top_base + (index + 1) as u32,
            ]);
        }
    }
    for band in 0..band_count {
        let lower = (band * count) as u32;
        let upper = (((band + 1) % sections.len()) * count) as u32;
        for index in 0..count {
            let next = ((index + 1) % count) as u32;
            triangles.push([lower + index as u32, lower + next, upper + next]);
            triangles.push([lower + index as u32, upper + next, upper + index as u32]);
        }
    }
    let mesh = Mesh {
        vertices,
        triangles,
        ..Mesh::default()
    };
    Ok((
        BrepData {
            shells: vec![BrepShell { id: 0, faces }],
            placement: None,
            tolerance: None,
            kernel_record: None,
        },
        mesh,
        split_sides,
        skewed,
    ))
}

impl Application {
    /// `LOFT`: linear loft between the selected closed planar profiles.
    pub(crate) fn loft_selected_profiles(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        // `ProfileRefs` is the bare zero-point tool (open loft); `Loft(closed)`
        // is the typed line and reads the current selection from the session.
        let selected;
        let (refs, closed): (&[SelectionRef], bool) = match &command.payload {
            CommandPayload::ProfileRefs(refs) => (refs.as_slice(), false),
            CommandPayload::Loft(closed) => {
                selected = session.selection.refs().to_vec();
                (selected.as_slice(), *closed)
            }
            _ => {
                return Err(invalid(
                    "loft.requires_payload",
                    "LOFT takes the host-built ProfileRefs payload; it is started by its \
                     pre-selection tool",
                ))
            }
        };
        let drawing = self.drawing(command.document)?.clone();
        let loops = loops_from_refs(&drawing, command.document, refs)?;
        if closed && loops.len() < 3 {
            return Err(invalid(
                "loft.closed_sections",
                format!(
                    "a closed loft needs at least three sections, got {}",
                    loops.len()
                ),
            ));
        }
        let sections = loops
            .into_iter()
            .map(|(points, sampled)| section(points, sampled))
            .collect::<CadResult<Vec<_>>>()?;
        let vertex_count = sections[0].points.len();
        let section_count = sections.len();
        let sampled = sections.iter().any(|section| section.sampled);
        let (brep, mesh, split_sides, skewed) = loft_solid(sections, closed)?;
        let body = Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(brep)),
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        };
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Body3d(Box::new(body)),
            SOLID_TYPE_KEY,
            "loft profiles",
        )?;
        if let Some(object) = outcome.objects.first() {
            let inputs: Vec<EntityId> = refs.iter().map(|reference| reference.entity).collect();
            crate::feature_history::record(
                &mut session.feature_history,
                cad_db::FeatureOperation::Loft,
                cad_domain::EntityId(object.0),
                inputs,
                None,
            );
        }
        if sampled {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "loft.approx_section".into(),
                message: "LOFT: a curved section was sampled into a polygonal ring; the result is \
                          a polygonal approximation of that section"
                    .into(),
            });
        }
        if skewed {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "loft.skewed_sections".into(),
                message: "LOFT: the profile planes are not parallel; the skewed side bands are \
                          joined between the sections and may be triangulated"
                    .into(),
            });
        }
        if split_sides {
            outcome.diagnostics.push(Diagnostic {
                object: outcome.objects.first().copied(),
                code: "loft.approx_side".into(),
                message: "LOFT: a non-planar side quad was split into two planar triangles; the \
                          affected side band is a faceted approximation"
                    .into(),
            });
        }
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "loft.applied".into(),
            message: format!(
                "LOFT: joined {section_count} {plane} {vertex_count}-vertex profiles into a \
                 closed solid{}{closed_note}",
                match (sampled, split_sides, skewed) {
                    (true, true, _) => {
                        " (polygonal approximation; non-planar side quads split into triangles)"
                    }
                    (true, false, _) => " (polygonal approximation of the sampled section)",
                    (false, true, true) => {
                        " (skewed sections; non-planar side quads split into triangles)"
                    }
                    (false, true, false) => " (non-planar side quads split into triangles)",
                    (false, false, true) => " (skewed sections)",
                    (false, false, false) => "",
                },
                plane = if skewed { "skewed" } else { "parallel" },
                closed_note = if closed {
                    "; the last section is joined back to the first with no end caps"
                } else {
                    ""
                },
            ),
        });
        Ok(outcome)
    }
}
