
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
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
        push_loops_from_entity(drawing, reference.entity, &mut loops, &mut edges)?;
    }
    finish_loops(loops, &mut edges)
}

/// Parse the recorded whole-entity inputs of an applied LOFT row in order.
///
/// This mirrors [`loops_from_refs`] for the history path, where only entity ids
/// (no document/instance/sub-element) are persisted: duplicates are ignored and
/// construction entities are skipped exactly like the command selection.
pub(crate) fn loft_loops_from_entities(
    drawing: &cad_db::DrawingDatabase,
    ids: &[EntityId],
) -> CadResult<Vec<(Vec<Point3>, bool)>> {
    let mut loops: Vec<(Vec<Point3>, bool)> = Vec::new();
    let mut edges: Vec<ProfileEdge> = Vec::new();
    let mut seen: Vec<EntityId> = Vec::new();
    for id in ids {
        if seen.contains(id) {
            continue;
        }
        seen.push(*id);
        push_loops_from_entity(drawing, *id, &mut loops, &mut edges)?;
    }
    finish_loops(loops, &mut edges)
}

fn push_loops_from_entity(
    drawing: &cad_db::DrawingDatabase,
    id: EntityId,
    loops: &mut Vec<(Vec<Point3>, bool)>,
    edges: &mut Vec<ProfileEdge>,
) -> CadResult<()> {
    let entity = drawing.entity(id).ok_or_else(|| {
        invalid(
            "loft.missing",
            format!("entity {} does not exist any more", id.0),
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
        return Ok(());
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
            let axis = normalize(*normal)
                .ok_or_else(|| invalid("loft.profile_degenerate", "an arc profile has no plane"))?;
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
    Ok(())
}
