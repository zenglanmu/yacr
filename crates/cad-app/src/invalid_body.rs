
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Unwrap one kernel answer into a body B-rep plus its diagnostics.
///
/// `what` is the grammatical noun phrase for the unexpected-mass invariant
/// (for example `an extrusion` or `the subtract`); every other refusal keeps
/// the stable `solid.kernel_failed` / reason-code wrapping.
fn body_answer(outcome: SolidOutcome, what: &str) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let mut diagnostics = Vec::new();
    let brep = match outcome {
        SolidOutcome::Success(SolidProduct::Body {
            brep,
            diagnostics: extra,
        }) => {
            diagnostics.extend(extra);
            brep
        }
        SolidOutcome::Success(SolidProduct::Mass(_)) => {
            return Err(CadError::Invariant(format!(
                "hole.unexpected_mass: the modeler answered {what} with mass properties"
            )))
        }
        SolidOutcome::Unsupported { reason } => {
            return Err(CadError::Unsupported(format!(
                "{}: {}",
                reason.code, reason.detail
            )))
        }
        SolidOutcome::Failed { diagnostics } => {
            return Err(CadError::Unsupported(format!(
                "solid.kernel_failed: {}",
                crate::app_drawing::solids::kernel_failure_message(&diagnostics)
            )))
        }
    };
    Ok((brep, diagnostics))
}

/// Subtract one already-built cutter from `base`.
fn subtract_body(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    base: &BrepData,
    cutter: &BrepData,
) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let subtraction = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Boolean {
                op: BooleanOp::Subtract,
                left: base,
                right: cutter,
            },
        },
        &|| false,
    )?;
    body_answer(subtraction.outcome, "the subtract")
}

/// Extrude one circle from `top_z` along -Z and subtract it from `base`.
///
/// Returns the subtracted B-rep and the extrusion + subtraction diagnostics.
/// Every stage failure keeps the stable `hole.*` / `solid.kernel_failed`
/// refusal; the caller commits nothing unless all stages succeed.
fn subtract_cylinder(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    base: &BrepData,
    x: f64,
    y: f64,
    top_z: f64,
    radius: f64,
    distance: f64,
) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let profile = [BrepCurve::Circle {
        center: Point3 { x, y, z: top_z },
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        u_dir: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        radius,
    }];
    let direction = Point3 {
        x: 0.0,
        y: 0.0,
        z: -1.0,
    };
    let extrusion = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::ExtrudeProfile {
                profile: &profile,
                direction,
                distance,
            },
        },
        &|| false,
    )?;
    let (cutter, mut diagnostics) = body_answer(extrusion.outcome, "an extrusion")?;
    let (result, extra) = subtract_body(modeler, stamp, base, &cutter)?;
    diagnostics.extend(extra);
    Ok((result, diagnostics))
}

/// Build one cone frustum with its top circle at `top_z` and subtract it from
/// `base`. `radius_bottom` is the main hole radius at `top_z - height`,
/// `radius_top` the countersink mouth radius at `top_z`.
fn subtract_cone(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    base: &BrepData,
    x: f64,
    y: f64,
    top_z: f64,
    radius_bottom: f64,
    radius_top: f64,
    height: f64,
) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let primitive = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Primitive {
                spec: PrimitiveSpec::Cone {
                    origin: Point3 {
                        x,
                        y,
                        z: top_z - height,
                    },
                    radius_bottom,
                    radius_top,
                    height,
                },
            },
        },
        &|| false,
    )?;
    let (cutter, mut diagnostics) = body_answer(primitive.outcome, "the primitive")?;
    let (result, extra) = subtract_body(modeler, stamp, base, &cutter)?;
    diagnostics.extend(extra);
    Ok((result, diagnostics))
}

/// Resolve the `HOLE POINT` selection: exactly one top-level model-space
/// exact solid body and one top-level model-space `SemanticGeometry::Point`,
/// in either order.
///
/// Anything that is not that pair — wrong ref count, sub-element, block
/// instance member, foreign document, paper-space row, a missing point, two
/// points, two bodies, a component or any other entity — is the stable
/// `hole.point_selection` refusal. A body that `hole_target` would reject is
/// reported under the same code: the point form requires an exact body.
fn point_selection_refusal() -> CadError {
    invalid(
        "hole.point_selection",
        "HOLE POINT needs exactly two selected refs in model space of this document: \
         one exact solid body and one sketch point",
    )
}

fn hole_point_selection(
    app: &Application,
    document: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<(crate::app_chamfer_edge::SolidEditTarget, Point3)> {
    if refs.len() != 2 {
        return Err(point_selection_refusal());
    }
    let drawing = app
        .workspace
        .documents
        .get(&document)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
        .drawing
        .as_ref();
    let mut point: Option<Point3> = None;
    let mut body: Option<SelectionRef> = None;
    for reference in refs {
        if reference.document != document
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return Err(point_selection_refusal());
        }
        let entity = drawing
            .entity(reference.entity)
            .ok_or_else(point_selection_refusal)?;
        if entity.space != SpaceId::Model {
            return Err(point_selection_refusal());
        }
        match &entity.geometry {
            SemanticGeometry::Point(position) => {
                if point.is_some() {
                    return Err(point_selection_refusal());
                }
                point = Some(*position);
            }
            SemanticGeometry::Body3d(_) => {
                if body.is_some() {
                    return Err(point_selection_refusal());
                }
                body = Some(reference.clone());
            }
            _ => return Err(point_selection_refusal()),
        }
    }
    let (Some(position), Some(body)) = (point, body) else {
        return Err(point_selection_refusal());
    };
    let target = crate::app_chamfer_edge::hole_target(app, document, &[body])
        .map_err(|_| point_selection_refusal())?;
    Ok((target, position))
}

/// The resolved geometry of a `HOLE FACE` selection: the world-space area
/// centroid of the face region, the inward unit normal and the sampled region
/// used for the hole-fit test.
struct FaceHoleGeometry {
    centroid: Point3,
    inward: Point3,
    region: face_region::FaceRegion,
}

fn face_selection_refusal() -> CadError {
    invalid(
        "hole.face_selection",
        "HOLE FACE needs exactly one selected planar face of one exact solid body in model \
         space of this document (a brep:face:<shell>/<face> sub-element key)",
    )
}

/// Resolve the `HOLE FACE` selection: exactly one top-level model-space ref of
/// this document whose entity is an exact solid `Body3d` and whose sub-element
/// key is `brep:face:<shell>/<face>` naming a planar face.
///
/// Every shape failure is `hole.face_selection`; a non-planar face is
/// `hole.face_plane`; a face with no boundary points is `hole.face_empty`; a
/// degenerate/unsupported-mixed/non-finite boundary or area failure is
/// `hole.face_bounds`; an illegal ring topology is `hole.face_loops`.
/// The outward normal is the placement-mapped surface normal (negated when
/// `face.reversed`) and renormalised, matching `resolve_mate_ref`; the cut
/// direction is its negation (inward).
fn hole_face_selection(
    app: &Application,
    document: DocumentId,
    refs: &[SelectionRef],
) -> CadResult<(crate::app_chamfer_edge::SolidEditTarget, FaceHoleGeometry)> {
    if refs.len() != 1 {
        return Err(face_selection_refusal());
    }
    let reference = &refs[0];
    if reference.document != document || !reference.instance.0.is_empty() {
        return Err(face_selection_refusal());
    }
    let Some(sub_element) = &reference.sub_element else {
        return Err(face_selection_refusal());
    };
    let Some(rest) = sub_element.source_key.strip_prefix("brep:face:") else {
        return Err(face_selection_refusal());
    };
    let Some((shell_id, face_id)) = rest.split_once('/') else {
        return Err(face_selection_refusal());
    };
    let (Ok(shell_id), Ok(face_id)) = (shell_id.parse::<u32>(), face_id.parse::<u32>()) else {
        return Err(face_selection_refusal());
    };
    let drawing = app
        .workspace
        .documents
        .get(&document)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
        .drawing
        .as_ref();
    let entity = drawing
        .entity(reference.entity)
        .ok_or_else(face_selection_refusal)?;
    if entity.space != SpaceId::Model {
        return Err(face_selection_refusal());
    }
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(face_selection_refusal());
    };
    if body.kind != BodyKind::Solid {
        return Err(face_selection_refusal());
    }
    let brep = body.exact_brep().ok_or_else(face_selection_refusal)?;
    let shell = brep
        .shells
        .iter()
        .find(|shell| shell.id == shell_id)
        .ok_or_else(face_selection_refusal)?;
    let face = shell
        .faces
        .iter()
        .find(|face| face.id == face_id)
        .ok_or_else(face_selection_refusal)?;
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let BrepSurface::Plane { normal, .. } = &face.surface else {
        return Err(invalid(
            "hole.face_plane",
            "the HOLE FACE selection must be a planar face",
        ));
    };
    let normal = if face.reversed {
        Point3 {
            x: -normal.x,
            y: -normal.y,
            z: -normal.z,
        }
    } else {
        *normal
    };
    let outward = crate::assembly::normalized(placement.apply_direction(normal))
        .ok_or_else(face_selection_refusal)?;
    let inward = Point3 {
        x: -outward.x,
        y: -outward.y,
        z: -outward.z,
    };
    let (centroid, region) = face_region::FaceRegion::from_face(face, placement, outward)?;
    let target = crate::app_chamfer_edge::SolidEditTarget {
        body: SelectionRef {
            document,
            entity: entity.id,
            instance: cad_domain::InstancePath::default(),
            sub_element: None,
        },
        entity: entity.clone(),
        brep: brep.clone(),
    };
    Ok((
        target,
        FaceHoleGeometry {
            centroid,
            inward,
            region,
        },
    ))
}

/// `THROUGH` length for the face form: the farthest display-mesh vertex
/// projected onto the inward normal, plus `max(max * 0.25, 1.0)`.
///
/// `body.display.mesh.vertices` are world/model-space coordinates (the same
/// coordinates `resolve_mate_ref` reads for mesh edges). A missing/non-finite
/// projection, a non-positive farthest projection, or a distance outside
/// `(0, MAX_EXTRUDE_DISTANCE]` is `hole.distance_invalid`.
fn face_through_distance(
    target: &crate::app_chamfer_edge::SolidEditTarget,
    centroid: Point3,
    inward: Point3,
) -> CadResult<f64> {
    let SemanticGeometry::Body3d(body) = &target.entity.geometry else {
        return Err(face_selection_refusal());
    };
    let mut farthest: Option<f64> = None;
    for vertex in &body.display.mesh.vertices {
        let along = (vertex.x - centroid.x) * inward.x
            + (vertex.y - centroid.y) * inward.y
            + (vertex.z - centroid.z) * inward.z;
        if !along.is_finite() {
            continue;
        }
        farthest = Some(match farthest {
            Some(current) => current.max(along),
            None => along,
        });
    }
    let Some(max) = farthest else {
        return Err(invalid(
            "hole.distance_invalid",
            "the selected body has no finite display vertices to project along the inward \
             face normal",
        ));
    };
    if !(max.is_finite() && max > 0.0) {
        return Err(invalid(
            "hole.distance_invalid",
            format!(
                "the farthest projection along the inward face normal must be finite and \
                 positive, got {max}"
            ),
        ));
    }
    let margin = (max * 0.25).max(1.0);
    let distance = max + margin;
    if !(distance.is_finite() && distance > 0.0 && distance <= MAX_EXTRUDE_DISTANCE) {
        return Err(invalid(
            "hole.distance_invalid",
            format!("the cut depth {distance} is outside (0, {MAX_EXTRUDE_DISTANCE}]"),
        ));
    }
    Ok(distance)
}
