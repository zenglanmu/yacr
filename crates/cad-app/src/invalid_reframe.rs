
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Keep SWEEP's stable marker even though the chain helpers are shared.
fn reframe(error: CadError) -> CadError {
    match error {
        CadError::InvalidInput(message) => {
            CadError::InvalidInput(message.replacen("followme.", "sweep.", 1))
        }
        other => other,
    }
}

/// The largest twist, in radians, one band may carry before the section would
/// fold; longer twists are subdivided, not accepted as one band.
const TWIST_MAX_BAND_ANGLE: f64 = std::f64::consts::FRAC_PI_2;
/// The most bands a single path segment may be split into for twist.
const TWIST_MAX_BANDS_PER_SEGMENT: usize = 16;
/// The most bands one twisted sweep may carry (bounds the face count).
const TWIST_MAX_BANDS: usize = 64;

/// One selection resolved into SWEEP's roles.
pub(crate) struct SweepPlan {
    pub(crate) input: SweepInput,
    pub(crate) sampled_path: bool,
    /// One guide point per path station, in station order.
    pub(crate) guide: Option<Vec<Point3>>,
}

/// Classify the selection, sampling one curved path/guide by name.
pub(crate) fn plan(
    drawing: &cad_db::DrawingDatabase,
    document: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<SweepPlan> {
    if refs.is_empty() {
        return Err(invalid(
            "sweep.selection_required",
            "SWEEP needs one closed profile and one open path",
        ));
    }
    let mut seen: Vec<(EntityId, Option<String>)> = Vec::new();
    let mut profiles: Vec<Vec<Point3>> = Vec::new();
    let mut chains: Vec<(Vec<Point3>, bool)> = Vec::new();
    // Each LINE row carries its construction flag: the role is decided below,
    // once it is known whether a separate closed profile was selected. With an
    // explicit profile plus an open chain, all-construction LINE rows are
    // ignored; any ordinary LINE row keeps the historical ambiguity refusal.
    let mut lines: Vec<(Point3, Point3, bool)> = Vec::new();
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "sweep.not_addressable",
                "the selected row belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() {
            return Err(invalid(
                "sweep.not_addressable",
                "SWEEP reads top-level entities, never a block member",
            ));
        }
        let sub_key = reference
            .sub_element
            .as_ref()
            .map(|sub| sub.source_key.clone());
        if seen.contains(&(reference.entity, sub_key.clone())) {
            continue;
        }
        seen.push((reference.entity, sub_key));
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "sweep.selection_changed",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "sweep.not_model_space",
                format!("entity {} is not in model space", entity.id.0),
            ));
        }
        // Construction geometry is never a profile, but a construction LINE or
        // open chain may be a path or a guide. Profile-shaped construction rows
        // are skipped below; LINE rows keep the flag until their role is known.
        let construction = drawing.entity_render_attributes(entity.id).construction;
        if let Some(sub) = &reference.sub_element {
            if construction {
                continue;
            }
            profiles.push(face_profile(entity, &sub.source_key)?);
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => lines.push((*start, *end, construction)),
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                // A closed polyline is only ever a profile candidate, and
                // construction geometry is never a profile.
                if *closed && construction {
                    continue;
                }
                if points.len() < 2 {
                    return Err(invalid(
                        "sweep.profile_degenerate",
                        format!("polyline {} has fewer than two vertices", entity.id.0),
                    ));
                }
                if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                    if *closed {
                        return Err(invalid(
                            "sweep.profile_unsupported",
                            "a closed polyline profile with arc segments is not supported",
                        ));
                    }
                    chains.push((sample_curved_path(entity)?, true));
                } else if *closed {
                    profiles.push(points.clone());
                } else {
                    chains.push((points.clone(), false));
                }
            }
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                if construction {
                    continue;
                }
                if !radius.is_finite() || *radius <= 0.0 {
                    return Err(invalid(
                        "sweep.profile_degenerate",
                        "the circle profile has no positive radius",
                    ));
                }
                let axis = normalize(*normal).ok_or_else(|| {
                    invalid(
                        "sweep.profile_degenerate",
                        "the circle profile has no plane",
                    )
                })?;
                profiles.push(sample_circle(*center, axis, *radius));
            }
            SemanticGeometry::Arc { .. } | SemanticGeometry::Spline { .. } => {
                chains.push((sample_curved_path(entity)?, true));
            }
            other => {
                if construction {
                    continue;
                }
                return Err(invalid(
                    "sweep.unsupported_entity",
                    format!(
                        "entity {} is {} ({}); SWEEP accepts LINE, closed straight LWPOLYLINE, \
                         CIRCLE profiles and LINE/ARC/SPLINE/open LWPOLYLINE chains",
                        entity.id.0,
                        entity.object.type_key,
                        geometry_name(other)
                    ),
                ));
            }
        }
    }

    if profiles.len() > 1 {
        return Err(invalid(
            "sweep.profile_multiple",
            "SWEEP sweeps one closed profile at a time",
        ));
    }
    if chains.len() > 2 {
        return Err(invalid(
            "sweep.path_multiple",
            "SWEEP follows one open path plus at most one guide at a time",
        ));
    }
    let profile = match profiles.pop() {
        Some(points) => {
            if !chains.is_empty() && !lines.is_empty() {
                // A construction LINE (for example a sketch centerline) is not
                // a path candidate while an explicit open chain is selected:
                // ignore it and let the chains decide path/guide. An ordinary
                // LINE row mixed with an open chain stays ambiguous.
                if lines.iter().all(|(_, _, construction)| *construction) {
                    lines.clear();
                } else {
                    return Err(invalid(
                        "sweep.ambiguous",
                        "the selection mixes open chains with LINE rows, so the path cannot be \
                         told apart",
                    ));
                }
            }
            if chains.is_empty() {
                // A LINE chain can still be the path when the profile is already
                // closed (the historical SWEEP shape); both roles as LINE rows
                // stays ambiguous.
                if lines.is_empty() {
                    return Err(invalid(
                        "sweep.path_missing",
                        "SWEEP needs one open path besides the closed profile",
                    ));
                }
                let segments: Vec<(Point3, Point3)> =
                    lines.iter().map(|(start, end, _)| (*start, *end)).collect();
                chains.push((open_line_chain(&segments).map_err(reframe)?, false));
                lines.clear();
            }
            points
        }
        None => {
            // Construction LINE rows are path candidates, never profile edges.
            let profile_lines: Vec<(Point3, Point3)> = lines
                .iter()
                .filter(|(_, _, construction)| !*construction)
                .map(|(start, end, _)| (*start, *end))
                .collect();
            if profile_lines.is_empty() {
                return Err(invalid(
                    "sweep.profile_missing",
                    "SWEEP needs one closed profile (a closed straight LWPOLYLINE, a LINE ring or \
                     a CIRCLE) plus an open path",
                ));
            }
            if chains.is_empty() {
                let path_lines: Vec<(Point3, Point3)> = lines
                    .iter()
                    .filter(|(_, _, construction)| *construction)
                    .map(|(start, end, _)| (*start, *end))
                    .collect();
                if path_lines.is_empty() {
                    return Err(invalid(
                        "sweep.path_missing",
                        "SWEEP needs one open path for a LINE-ring profile",
                    ));
                }
                chains.push((open_line_chain(&path_lines).map_err(reframe)?, false));
            }
            close_line_ring(&profile_lines).map_err(reframe)?
        }
    };
    let (path, sampled_path) = chains.remove(0);
    let guide = match chains.pop() {
        Some((points, _)) => {
            if points.len() != profile.len() {
                return Err(invalid(
                    "sweep.guide_vertex_count",
                    format!(
                        "the guide has {} points but the profile has {} vertices; a per-vertex \
                         guide needs one point per profile vertex",
                        points.len(),
                        profile.len()
                    ),
                ));
            }
            if points.len() < 3 {
                return Err(invalid(
                    "sweep.guide_degenerate",
                    "the guide has fewer than three points",
                ));
            }
            if same_point(points[0], points[points.len() - 1]) {
                return Err(invalid(
                    "sweep.guide_closed",
                    "SWEEP follows an open guide; this guide closes on itself",
                ));
            }
            if points
                .windows(2)
                .any(|pair| length(sub(pair[1], pair[0])) <= 1e-12)
            {
                return Err(invalid(
                    "sweep.guide_degenerate",
                    "a guide segment has zero length",
                ));
            }
            Some(points)
        }
        None => None,
    };
    Ok(SweepPlan {
        input: SweepInput { profile, path },
        sampled_path,
        guide,
    })
}

/// Extract the single straight boundary loop of one planar B-rep face.
fn face_profile(entity: &cad_db::DbEntity, source_key: &str) -> CadResult<Vec<Point3>> {
    let Some(key) = source_key.strip_prefix("brep:face:") else {
        return Err(invalid(
            "sweep.face_unsupported",
            "SWEEP accepts a planar B-rep face sub-element (brep:face:<shell>/<face>)",
        ));
    };
    let (shell_text, face_text) = key.split_once('/').ok_or_else(|| {
        invalid(
            "sweep.face_unsupported",
            "the face key must spell brep:face:<shell>/<face>",
        )
    })?;
    let shell_id: u32 = shell_text.parse().map_err(|_| {
        invalid(
            "sweep.face_unsupported",
            "the face key has a non-numeric shell",
        )
    })?;
    let face_id: u32 = face_text.parse().map_err(|_| {
        invalid(
            "sweep.face_unsupported",
            "the face key has a non-numeric face",
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "sweep.face_not_body",
            "the selected sub-element does not belong to a 3D body",
        ));
    };
    let brep = body.exact_brep().ok_or_else(|| {
        invalid(
            "sweep.face_not_exact",
            "the selected body has no exact B-rep, so its face has no boundary loop",
        )
    })?;
    let shell = brep
        .shells
        .iter()
        .find(|shell| shell.id == shell_id)
        .ok_or_else(|| invalid("sweep.face_missing", "the selected shell no longer exists"))?;
    let face = shell
        .faces
        .iter()
        .find(|face| face.id == face_id)
        .ok_or_else(|| invalid("sweep.face_missing", "the selected face no longer exists"))?;
    if !matches!(face.surface, BrepSurface::Plane { .. }) {
        return Err(invalid(
            "sweep.face_not_planar",
            "the selected face is not planar; SWEEP needs a planar face section",
        ));
    }
    if face.loops.len() != 1 {
        return Err(invalid(
            "sweep.face_compound",
            format!(
                "the selected face has {} boundary loops; SWEEP needs one outer loop (no holes)",
                face.loops.len()
            ),
        ));
    }
    let mut segments: Vec<(Point3, Point3)> = Vec::new();
    for edge in &face.loops[0].edges {
        match edge {
            BrepCurve::Line { start, end } => segments.push((*start, *end)),
            _ => {
                return Err(invalid(
                    "sweep.face_curved",
                    "the selected face boundary has curved edges; SWEEP needs a straight                      polygonal face",
                ))
            }
        }
    }
    if segments.len() < 3 {
        return Err(invalid(
            "sweep.face_degenerate",
            "the selected face boundary has fewer than three edges",
        ));
    }
    let ring = close_line_ring(&segments).map_err(|_| {
        invalid(
            "sweep.face_open",
            "the selected face boundary is not one closed straight loop",
        )
    })?;
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    Ok(ring
        .into_iter()
        .map(|point| placement.apply(point))
        .collect())
}

fn same_point(a: Point3, b: Point3) -> bool {
    length(sub(a, b)) <= 1e-9
}
