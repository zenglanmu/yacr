#![allow(unused_imports, unused_macros)]
use super::*;

/// The per-face identity prefix of a swept wall quad.
pub(crate) const WALL_PREFIX: &str = "followme.wall";
/// The per-face identity of the two end caps.
pub(crate) const CAP_START: &str = "followme.cap.start";
pub(crate) const CAP_END: &str = "followme.cap.end";
/// How far a profile point may leave the profile's plane, relative to its size.
pub(crate) const PLANAR_TOLERANCE: f64 = 1e-7;
/// A profile/path pair extracted from the selection.
pub(crate) struct SweepInput {
    pub(crate) profile: Vec<Point3>,
    pub(crate) path: Vec<Point3>,
}
impl Application {
    /// `FOLLOWME`: sweep the selected profile along the selected path.
    ///
    /// Every refusal and every validation happens before the insert, so a failed
    /// run bumps no revision and records no undo entry.
    pub(crate) fn follow_me(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = match &command.payload {
            CommandPayload::FollowMeProfile(refs) => refs.as_slice(),
            _ => return Err(invalid(
                "followme.requires_payload",
                "FOLLOWME takes the host-built FollowMeProfile { refs } payload; it is started \
                     by its pre-selection tool, never by a bare typed line",
            )),
        };
        let input = self.sweep_input(command.document, refs)?;
        let mesh = sweep_mesh(&input.profile, &input.path)?;
        let summary = MeshSummary::of(&mesh);
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Mesh(mesh),
            crate::app_drawing::mesh_solids::MESH_TYPE_KEY,
            "follow me",
        )?;
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "followme.applied".into(),
            message: format!(
                "FOLLOWME: swept a {}-vertex profile along a {}-segment path into a {} triangle \
                 mesh",
                input.profile.len(),
                input.path.len() - 1,
                summary.triangles
            ),
        });
        Ok(outcome)
    }

    /// Partition the selected top-level rows into one profile loop and one path.
    pub(crate) fn sweep_input(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> CadResult<SweepInput> {
        if refs.is_empty() {
            return Err(invalid(
                "followme.selection_required",
                "FOLLOWME needs a closed profile and an open path",
            ));
        }
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| invalid("followme.selection_changed", "document not open"))?
            .drawing
            .as_ref();
        let mut seen: Vec<EntityId> = Vec::new();
        let mut closed_polylines: Vec<Vec<Point3>> = Vec::new();
        let mut circles: Vec<Vec<Point3>> = Vec::new();
        let mut open_polylines: Vec<Vec<Point3>> = Vec::new();
        let mut lines: Vec<(Point3, Point3)> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "followme.not_addressable",
                    "the selected row belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "followme.not_addressable",
                    "FOLLOWME reads whole top-level entities, never a block member or a \
                     sub-element",
                ));
            }
            if seen.contains(&reference.entity) {
                continue;
            }
            seen.push(reference.entity);
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "followme.selection_changed",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "followme.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            match &entity.geometry {
                SemanticGeometry::Line { start, end } => lines.push((*start, *end)),
                SemanticGeometry::Polyline {
                    points,
                    bulges,
                    closed,
                    ..
                } => {
                    if points.len() < 2 {
                        return Err(invalid(
                            "followme.profile_degenerate",
                            format!("polyline {} has fewer than two vertices", entity.id.0),
                        ));
                    }
                    if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                        return Err(invalid(
                            if *closed {
                                "followme.profile_unsupported"
                            } else {
                                "followme.path_unsupported"
                            },
                            format!(
                                "polyline {} has arc segments; FOLLOWME accepts straight segments \
                                 only",
                                entity.id.0
                            ),
                        ));
                    }
                    if *closed {
                        closed_polylines.push(points.clone());
                    } else {
                        open_polylines.push(points.clone());
                    }
                }
                // A CIRCLE is a profile, sampled as a polygonal ring: a projected
                // circle is an ellipse, which no `BrepCurve` carries, and the
                // mesh wall is faceted anyway (a SketchUp circle is a polygon
                // too). `CIRCLE_SEGMENTS` is the documented tessellation.
                SemanticGeometry::Circle {
                    center,
                    normal,
                    radius,
                } => {
                    if !radius.is_finite() || *radius <= 0.0 {
                        return Err(invalid(
                            "followme.profile_degenerate",
                            format!("circle {} has a non-positive radius", entity.id.0),
                        ));
                    }
                    let axis = normalize(*normal).ok_or_else(|| {
                        invalid(
                            "followme.profile_degenerate",
                            format!("circle {} has no plane", entity.id.0),
                        )
                    })?;
                    circles.push(sample_circle(*center, axis, *radius));
                }
                other => {
                    return Err(invalid(
                        "followme.unsupported_entity",
                        format!(
                            "entity {} is {} ({}); FOLLOWME accepts LINE, closed straight \
                             LWPOLYLINE and open straight LWPOLYLINE rows",
                            entity.id.0,
                            entity.object.type_key,
                            geometry_name(other)
                        ),
                    ))
                }
            }
        }

        if closed_polylines.len() + circles.len() > 1 {
            return Err(invalid(
                "followme.profile_multiple",
                "FOLLOWME sweeps one closed profile at a time; more than one closed profile is \
                 selected",
            ));
        }
        if open_polylines.len() > 1 {
            return Err(invalid(
                "followme.path_multiple",
                "FOLLOWME follows one open path at a time; more than one open polyline is selected",
            ));
        }

        let profile = match closed_polylines.pop().or_else(|| circles.pop()) {
            Some(points) => points,
            None => {
                // No closed polyline: the LINE rows must be the profile ring and an
                // open polyline must be the path (otherwise both roles would be
                // LINE rows and the attribution would be a guess).
                let Some(path) = open_polylines.pop() else {
                    return Err(invalid(
                        "followme.profile_missing",
                        "FOLLOWME needs one closed profile (a closed straight LWPOLYLINE or a LINE \
                         ring) plus an open path",
                    ));
                };
                let ring = close_line_ring(&lines)?;
                return Ok(SweepInput {
                    profile: ring,
                    path,
                });
            }
        };
        let path = match open_polylines.pop() {
            Some(path) => {
                if !lines.is_empty() {
                    return Err(invalid(
                        "followme.ambiguous",
                        "the selection mixes an open path polyline with LINE rows, so the path \
                         cannot be told apart; select one path",
                    ));
                }
                path
            }
            None => open_line_chain(&lines)?,
        };
        Ok(SweepInput { profile, path })
    }
}
/// How many segments one CIRCLE profile is sampled into (a SketchUp circle is
/// itself a polygon; 48 is finer than its default 24).
pub(crate) const CIRCLE_SEGMENTS: usize = 48;
/// One CIRCLE as a polygonal ring in its own plane, wound counter-clockwise about
/// `axis`.
pub(crate) fn sample_circle(center: Point3, axis: Point3, radius: f64) -> Vec<Point3> {
    let (u, v) = plane_basis(axis);
    (0..CIRCLE_SEGMENTS)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / CIRCLE_SEGMENTS as f64;
            add(
                center,
                add(mul(u, radius * angle.cos()), mul(v, radius * angle.sin())),
            )
        })
        .collect()
}
/// Order LINE rows into one closed ring.
pub(crate) fn close_line_ring(lines: &[(Point3, Point3)]) -> CadResult<Vec<Point3>> {
    let ordered = order_chain(lines).ok_or_else(|| {
        invalid(
            "followme.profile_degenerate",
            "the selected LINE rows do not form one closed ring",
        )
    })?;
    if !same_point(ordered[0], ordered[ordered.len() - 1]) {
        return Err(invalid(
            "followme.profile_degenerate",
            "the selected LINE rows form an open chain, not a closed profile",
        ));
    }
    Ok(ordered[..ordered.len() - 1].to_vec())
}
/// Order LINE rows into one open path.
pub(crate) fn open_line_chain(lines: &[(Point3, Point3)]) -> CadResult<Vec<Point3>> {
    let ordered = order_chain(lines).ok_or_else(|| {
        invalid(
            "followme.path_missing",
            "FOLLOWME needs one open path (an open straight LWPOLYLINE or an open LINE chain)",
        )
    })?;
    if same_point(ordered[0], ordered[ordered.len() - 1]) {
        return Err(invalid(
            "followme.path_closed",
            "the selected LINE rows form a closed loop; this cut follows open paths only",
        ));
    }
    Ok(ordered)
}
/// Walk a set of segments into one chain, reversing segments as needed.
///
/// Returns `None` for a branching set, a disjoint set, or duplicate segments: the
/// caller names the role-specific refusal.
pub(crate) fn order_chain(lines: &[(Point3, Point3)]) -> Option<Vec<Point3>> {
    if lines.is_empty() {
        return None;
    }
    let mut remaining: Vec<(Point3, Point3)> = lines.to_vec();
    let (first, second) = remaining.remove(0);
    let mut chain = vec![first, second];
    // Each step appends the far end of the one segment that touches the chain's
    // current tail; a segment touching it twice (a zero-length row) or a branch
    // makes the walk fail instead of guessing.
    while !remaining.is_empty() {
        let tail = *chain.last()?;
        let index = remaining
            .iter()
            .position(|(a, b)| same_point(*a, tail) || same_point(*b, tail))?;
        let (a, b) = remaining.remove(index);
        if same_point(a, tail) {
            chain.push(b);
        } else {
            chain.push(a);
        }
    }
    Some(chain)
}
/// The closed, outward-oriented triangle mesh of one sweep.
pub(crate) fn sweep_mesh(profile: &[Point3], path: &[Point3]) -> CadResult<Mesh> {
    // A self-crossing loop has a cancelling Newell normal, so the crossing check
    // runs first on the loop's dominant-axis projection.
    check_simple(profile)?;
    let (normal, origin) = profile_plane(profile)?;
    check_planar(profile, normal, origin)?;
    let (u, v) = plane_basis(normal);
    check_path(path)?;

    let local: Vec<[f64; 2]> = profile
        .iter()
        .map(|point| {
            let d = sub(*point, origin);
            [dot(d, u), dot(d, v)]
        })
        .collect();

    let tangents = path_tangents(path)?;
    // Orientation of the profile at each segment, transported along the path so a
    // 3D bend never flips the section.
    let mut orientations: Vec<[[f64; 3]; 3]> = Vec::with_capacity(tangents.len());
    let mut rotation = align(normal, tangents[0]);
    orientations.push(rotation);
    for pair in tangents.windows(2) {
        rotation = mul3(&align(pair[0], pair[1]), &rotation);
        orientations.push(rotation);
    }

    // Ring 0 is the profile at the path start; every interior vertex gets the
    // mitre ring (the incoming ring projected into the bisecting plane); the last
    // ring is the profile at the path end.
    let mut rings: Vec<Vec<Point3>> = Vec::with_capacity(path.len());
    rings.push(place_ring(
        path[0],
        &rotation_of(&orientations, 0),
        u,
        v,
        &local,
    ));
    for index in 1..path.len() - 1 {
        let incoming = &tangents[index - 1];
        let outgoing = &tangents[index];
        let bisector = normalize(add(*incoming, *outgoing)).ok_or_else(|| {
            invalid(
                "followme.path_reversal",
                format!("path vertex {index} reverses the path direction"),
            )
        })?;
        let incoming_ring = place_ring(
            path[index],
            &rotation_of(&orientations, index - 1),
            u,
            v,
            &local,
        );
        let projected = incoming_ring
            .into_iter()
            .map(|point| project_along(point, path[index], *incoming, bisector))
            .collect();
        rings.push(projected);
    }
    rings.push(place_ring(
        path[path.len() - 1],
        &rotation_of(&orientations, path.len() - 2),
        u,
        v,
        &local,
    ));

    let mut builder = MeshBuilder::default();
    let count = profile.len();
    for (segment, pair) in rings.windows(2).enumerate() {
        for edge in 0..count {
            let next = (edge + 1) % count;
            let source = format!("{WALL_PREFIX}.{segment}.{edge}");
            builder.quad(
                [pair[0][edge], pair[0][next], pair[1][next], pair[1][edge]],
                &source,
            );
        }
    }
    // Caps: the ring loop in its own plane, triangulated by ear clipping (the
    // profile may be concave).
    // The start cap faces back along the first segment, the end cap forward
    // along the last one; both are wound to match the walls so the shell stays
    // consistently oriented (the global sign fix below then only decides which
    // side is out, never how the faces relate to each other).
    let start_source = CAP_START.to_string();
    builder.cap(&rings[0], mul(tangents[0], -1.0), &start_source)?;
    let end_source = CAP_END.to_string();
    builder.cap(
        &rings[rings.len() - 1],
        tangents[tangents.len() - 1],
        &end_source,
    )?;
    let mesh = builder.finish();
    if signed_volume(&mesh) < 0.0 {
        return Ok(flipped(mesh));
    }
    Ok(mesh)
}
