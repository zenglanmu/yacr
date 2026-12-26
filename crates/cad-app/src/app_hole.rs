//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>]`, `HOLE POINT <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]` and `HOLE FACE <diameter> <depth|THROUGH>`: one hole cut vertically from the body's top bound (explicit/`POINT`, with an optional counterbore/countersink) or along one selected planar face normal (`FACE`, no counterbore/countersink).
//!
//! Selections (every refusal happens before any kernel work or transaction):
//! * explicit: exactly one top-level exact `Body3d` solid in model space (no sub-element, no block instance, no other body);
//! * `POINT`: exactly two top-level model-space refs — one such exact body and one `SemanticGeometry::Point` (either order). The centre is the point's `(x, y)` (`z` ignored); payload `x`/`y` are not read. Anything else is `hole.point_selection`;
//! * `FACE`: exactly one top-level model-space ref — one exact solid `Body3d` plus a `brep:face:<shell>/<face>` sub-element key naming a `BrepSurface::Plane` face. Anything else (whole body, edge key, several refs, instance path, foreign/paper-space ref, non-body, missing shell/face, no exact B-rep) is `hole.face_selection`; a non-planar face is `hole.face_plane`; CBORE/CSINK is `hole.face_feature` (message `the face form of HOLE does not take CBORE or CSINK`); `center_from_point` together with `center_from_face` is `hole.invalid_payload`.
//!
//! Explicit and `POINT` geometry: `(x, y)` is the world centre on the body's **top** display-bounding `z` (`max.z`); the cutter is a cylinder along world `-Z`; `depth` is a positive finite blind depth or `THROUGH` cuts the body height plus `max(height * 0.25, 1.0)`. A counterbore is a wider, shallower cylinder cut first; a countersink is a cone frustum (top radius `countersink diameter / 2`, bottom radius hole radius, height `(R - r) / tan(angle / 2)`; blind holes require `height < depth`). `CBORE` and `CSINK` are mutually exclusive. Only the final B-rep is stored; the exact `Subtract` replaces the target row in place (same id/layer/space/draw order), in one transaction and one undo step.
//!
//! `FACE` geometry: the centre is the placement-mapped average of the face boundary samples (line/arc endpoints, circle centres; the current neutral `BrepCurve` variants are `Line`, `Circle`, `Arc`, `Unsupported`), i.e. a world-space point. It is **not** tested for containment in the face or body: for a non-convex or holed face the average of boundary samples may fall outside the face (and a blind hole is not required to stay inside the body's XY bounds). A face with no samplable boundary curve is `hole.face_empty`. The outer normal is the placement-mapped surface normal (negated when `face.reversed`), normalised like `resolve_mate_ref`; the cut goes along its negation (inward). A blind depth is the cylinder length along inward; `THROUGH` projects every display-mesh vertex onto inward (`max = max_i dot(v_i - centroid, inward)`) and uses `distance = max + max(max * 0.25, 1.0)`; a non-finite/non-positive `max` or a distance outside `(0, MAX_EXTRUDE_DISTANCE]` is `hole.distance_invalid`. The cutter is built in a **local** frame (circle at `(0, 0, 0)`, normal `+Z`, extruded along local `-Z`), mapped by `SolidOperation::Transform` with `T = translation(centroid) * rotation_between((0, 0, -1), inward)`, and subtracted: three kernel calls (`ExtrudeProfile`, `Transform`, `Boolean Subtract`).
//!
//! This is **not** a full Hole Wizard: no tapped sizes or standard fastener tables, the `FACE` form takes only a planar face and no CBORE/CSINK, and no face-boundary or body-interior containment check is made. The command records no applied feature-history row (there is no rebuild evaluator for the hole's `x`/`y`/diameter single value). A missing modeler and a busy solid-boolean slot refuse by name.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_domain::{
    BrepCurve, BrepData, BrepFace, BrepPlacement, BrepSurface, Point3, SemanticGeometry, Transform3,
};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, PrimitiveSpec, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, MAX_EXTRUDE_DISTANCE,
};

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

/// The resolved geometry of a `HOLE FACE` selection: the world-space average
/// of the face boundary samples and the inward unit normal.
struct FaceHoleGeometry {
    centroid: Point3,
    inward: Point3,
}

fn face_selection_refusal() -> CadError {
    invalid(
        "hole.face_selection",
        "HOLE FACE needs exactly one selected planar face of one exact solid body in model \
         space of this document (a brep:face:<shell>/<face> sub-element key)",
    )
}

/// Average world-space sample points of a face's boundary curves.
///
/// `Line` and `Arc` contribute their endpoints, `Circle` its centre (so a
/// circle-only loop averages to the circle centre); `Unsupported` contributes
/// nothing. Returns `None` when no curve yields a sample point. The average is
/// a convex combination of boundary samples: it is always in the supporting
/// plane, but for a non-convex or holed face it need not lie inside the face
/// (no point-in-face test is done).
fn face_centroid(face: &BrepFace, placement: BrepPlacement) -> Option<Point3> {
    let mut sum = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let mut count = 0u32;
    let mut sample = |point: Point3| {
        let world = placement.apply(point);
        sum.x += world.x;
        sum.y += world.y;
        sum.z += world.z;
        count += 1;
    };
    for curve in face.loops.iter().flat_map(|loop_| loop_.edges.iter()) {
        match curve {
            BrepCurve::Line { start, end } => {
                sample(*start);
                sample(*end);
            }
            BrepCurve::Circle { center, .. } => sample(*center),
            BrepCurve::Arc { start, end, .. } => {
                sample(*start);
                sample(*end);
            }
            BrepCurve::Unsupported { .. } => {}
        }
    }
    if count == 0 {
        return None;
    }
    let count = f64::from(count);
    Some(Point3 {
        x: sum.x / count,
        y: sum.y / count,
        z: sum.z / count,
    })
}

/// Resolve the `HOLE FACE` selection: exactly one top-level model-space ref of
/// this document whose entity is an exact solid `Body3d` and whose sub-element
/// key is `brep:face:<shell>/<face>` naming a planar face.
///
/// Every shape failure is `hole.face_selection`; a non-planar face is
/// `hole.face_plane`; a face with no boundary samples is `hole.face_empty`.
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
    let centroid = face_centroid(face, placement).ok_or_else(|| {
        invalid(
            "hole.face_empty",
            "the selected face has no boundary points to place the hole on",
        )
    })?;
    if !(centroid.x.is_finite() && centroid.y.is_finite() && centroid.z.is_finite()) {
        return Err(invalid(
            "hole.face_empty",
            "the selected face has no finite boundary points to place the hole on",
        ));
    }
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
    Ok((target, FaceHoleGeometry { centroid, inward }))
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

/// Subtract one face-normal cutter from `base`: build the cylinder in a local
/// frame (circle at the origin, normal `+Z`, extruded along local `-Z`), map
/// it through `T = translation(centroid) * rotation_between((0, 0, -1), inward)`
/// with `SolidOperation::Transform`, then subtract the mapped cutter.
fn subtract_face_cutter(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    base: &BrepData,
    centroid: Point3,
    inward: Point3,
    radius: f64,
    distance: f64,
) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let profile = [BrepCurve::Circle {
        center: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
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
    let extrusion = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::ExtrudeProfile {
                profile: &profile,
                direction: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                distance,
            },
        },
        &|| false,
    )?;
    let (cutter_local, mut diagnostics) = body_answer(extrusion.outcome, "an extrusion")?;
    let rotation = crate::assembly::rotation_between(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        },
        inward,
    )
    .ok_or_else(face_selection_refusal)?;
    let transform = Transform3::translation(centroid).matrix_mul(&rotation);
    let transformed = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Transform {
                brep: &cutter_local,
                transform: &transform,
            },
        },
        &|| false,
    )?;
    let (cutter_world, extra) = body_answer(transformed.outcome, "the transform")?;
    diagnostics.extend(extra);
    let (result, extra) = subtract_body(modeler, stamp, base, &cutter_world)?;
    diagnostics.extend(extra);
    Ok((result, diagnostics))
}

/// Replace the target body row in place with `result`, in one transaction/undo
/// step, and append the `hole.applied` diagnostic with `applied_message`.
fn commit_hole_body(
    app: &mut Application,
    command: &Command,
    target: &crate::app_chamfer_edge::SolidEditTarget,
    result: BrepData,
    mut diagnostics: Vec<Diagnostic>,
    applied_message: String,
) -> CadResult<CommandOutcome> {
    let after_body =
        crate::app_drawing::solids::solid_body(result, app.solid_tessellator.as_deref())?;
    let document_id = command.document;
    let mut candidate = {
        let document = app
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing.as_ref().clone()
    };
    let (change_set, before, stored, id) = {
        let drawing = &mut candidate;
        let before = drawing.entity(target.entity.id).cloned().ok_or_else(|| {
            invalid(
                "hole.selection_changed",
                format!(
                    "entity {} vanished before the hole could be committed",
                    target.entity.id.0
                ),
            )
        })?;
        let id = before.id;
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Body3d(Box::new(after_body));
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("hole", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?
        };
        let stored = drawing.entity(id).cloned().ok_or_else(|| {
            CadError::Invariant(format!("HOLE: entity {} vanished after commit", id.0))
        })?;
        (change_set, before, stored, id)
    };
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord {
            transaction: change_set.transaction,
            label: "hole".into(),
            patches: vec![drawing_patch(id, Some(before), Some(stored))],
            block_patches: Vec::new(),
            layer_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            layout_patches: Vec::new(),
            merge_key: None,
        },
    )?;
    diagnostics.push(Diagnostic {
        object: Some(ObjectId(id.0)),
        code: "hole.applied".into(),
        message: applied_message,
    });
    Ok(CommandOutcome {
        objects: vec![ObjectId(id.0)],
        changes: Some(Arc::new(change_set)),
        diagnostics,
        measurement: None,
        point_report: None,
    })
}

impl Application {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
    /// CSINK <diameter> <angle>]`, `HOLE POINT <diameter> <depth|THROUGH>
    /// [...]` or `HOLE FACE <diameter> <depth|THROUGH>`: cut one hole. The
    /// explicit and `POINT` forms cut a vertical cylinder from the selected
    /// body's top display bound along world -Z, preceded by the optional
    /// counterbore cylinder or countersink cone; the `FACE` form cuts along the
    /// inward normal of one selected planar face starting at its centroid and
    /// takes no CBORE/CSINK. The `POINT` form resolves the centre from the
    /// selected sketch point.
    pub(crate) fn hole_selected_body(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Hole(input) => *input,
            _ => {
                return Err(invalid(
                    "hole.invalid_payload",
                    "HOLE takes <x> <y> <diameter> <depth|THROUGH> \
                     [CBORE <diameter> <depth> | CSINK <diameter> <angle>] or \
                     HOLE POINT <diameter> <depth|THROUGH> [...] or \
                     HOLE FACE <diameter> <depth|THROUGH>",
                ))
            }
        };
        if input.center_from_point && input.center_from_face {
            return Err(invalid(
                "hole.invalid_payload",
                "HOLE cannot combine the POINT and FACE forms; give at most one",
            ));
        }
        if input.center_from_face && (input.counterbore.is_some() || input.countersink.is_some()) {
            return Err(invalid(
                "hole.face_feature",
                "the face form of HOLE does not take CBORE or CSINK",
            ));
        }
        if !input.center_from_point
            && !input.center_from_face
            && !(input.x.is_finite() && input.y.is_finite())
        {
            return Err(invalid(
                "hole.coordinate",
                format!(
                    "the hole centre ({}, {}) must be a finite world point",
                    input.x, input.y
                ),
            ));
        }
        if !(input.diameter.is_finite() && input.diameter > 0.0) {
            return Err(invalid(
                "hole.diameter",
                format!(
                    "the hole diameter must be finite and positive, got {}",
                    input.diameter
                ),
            ));
        }
        if let Some(depth) = input.depth {
            if !(depth.is_finite() && depth > 0.0 && depth <= MAX_EXTRUDE_DISTANCE) {
                return Err(invalid(
                    "hole.depth",
                    format!(
                        "the blind depth must be finite, positive and at most \
                         {MAX_EXTRUDE_DISTANCE}, got {depth}"
                    ),
                ));
            }
        }
        if input.counterbore.is_some() && input.countersink.is_some() {
            return Err(invalid(
                "hole.counterbore_csink",
                "CBORE and CSINK are mutually exclusive; give at most one",
            ));
        }
        if let Some(counterbore) = input.counterbore {
            if !(counterbore.diameter.is_finite() && counterbore.diameter > input.diameter) {
                return Err(invalid(
                    "hole.counterbore_diameter",
                    format!(
                        "the counterbore diameter must be finite and larger than the hole \
                         diameter {}, got {}",
                        input.diameter, counterbore.diameter
                    ),
                ));
            }
            if !(counterbore.depth.is_finite()
                && counterbore.depth > 0.0
                && counterbore.depth <= MAX_EXTRUDE_DISTANCE)
            {
                return Err(invalid(
                    "hole.counterbore_depth",
                    format!(
                        "the counterbore depth must be finite, positive and at most \
                         {MAX_EXTRUDE_DISTANCE}, got {}",
                        counterbore.depth
                    ),
                ));
            }
            if let Some(depth) = input.depth {
                if counterbore.depth >= depth {
                    return Err(invalid(
                        "hole.counterbore_depth",
                        "the counterbore must be shallower than the blind hole",
                    ));
                }
            }
        }
        let countersink_height = if let Some(countersink) = input.countersink {
            if !countersink.diameter.is_finite() || countersink.diameter <= input.diameter {
                return Err(invalid(
                    "hole.countersink_diameter",
                    format!(
                        "the countersink diameter must be finite and larger than the hole \
                         diameter {}, got {}",
                        input.diameter, countersink.diameter
                    ),
                ));
            }
            if !countersink.angle.is_finite()
                || countersink.angle <= 0.0
                || countersink.angle >= 180.0
            {
                return Err(invalid(
                    "hole.countersink_angle",
                    format!(
                        "the countersink angle must be finite and strictly between 0 and 180 \
                         degrees, got {}",
                        countersink.angle
                    ),
                ));
            }
            let half_angle = (countersink.angle * 0.5).to_radians();
            let height = (countersink.diameter * 0.5 - input.diameter * 0.5) / half_angle.tan();
            if !height.is_finite() || height <= 0.0 || height > MAX_EXTRUDE_DISTANCE {
                return Err(invalid(
                    "hole.countersink_depth",
                    format!(
                        "the countersink depth {height} must be finite, positive and at most \
                         {MAX_EXTRUDE_DISTANCE} (check the angle {})",
                        countersink.angle
                    ),
                ));
            }
            if let Some(depth) = input.depth {
                if height >= depth {
                    return Err(invalid(
                        "hole.countersink_depth",
                        "the countersink must be shallower than the blind hole",
                    ));
                }
            }
            Some(height)
        } else {
            None
        };

        let refs = session.selection.refs().to_vec();
        if input.center_from_face {
            let (target, face) = hole_face_selection(self, command.document, &refs)?;
            let through = input.depth.is_none();
            let distance = match input.depth {
                Some(depth) => depth,
                None => face_through_distance(&target, face.centroid, face.inward)?,
            };
            let Some(modeler) = self.solid_modeler.clone() else {
                return Err(CadError::Unsupported(
                    crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
                ));
            };
            if self.solid_boolean_running() {
                return Err(CadError::Unsupported(
                    "hole.kernel_busy: a solid boolean is running; wait for it to settle before \
                     cutting the hole"
                        .into(),
                ));
            }
            let stamp = TaskStamp::new(command.document, session.generation);
            let (result, diagnostics) = subtract_face_cutter(
                modeler.as_ref(),
                &stamp,
                &target.brep,
                face.centroid,
                face.inward,
                input.diameter * 0.5,
                distance,
            )?;
            let message = format!(
                "HOLE: cut a {} face-normal hole of diameter {} at face centroid ({}, {}, {}) \
                 along inward ({}, {}, {}) into body {} (depth {distance})",
                if through { "through" } else { "blind" },
                input.diameter,
                face.centroid.x,
                face.centroid.y,
                face.centroid.z,
                face.inward.x,
                face.inward.y,
                face.inward.z,
                target.entity.id.0,
            );
            return commit_hole_body(self, command, &target, result, diagnostics, message);
        }
        let (target, input) = if input.center_from_point {
            let (target, point) = hole_point_selection(self, command.document, &refs)?;
            if !(point.x.is_finite() && point.y.is_finite()) {
                return Err(invalid(
                    "hole.coordinate",
                    format!(
                        "the selected sketch point ({}, {}) must have a finite world XY",
                        point.x, point.y
                    ),
                ));
            }
            (
                target,
                HoleInput {
                    x: point.x,
                    y: point.y,
                    ..input
                },
            )
        } else {
            (
                crate::app_chamfer_edge::hole_target(self, command.document, &refs)?,
                input,
            )
        };
        let (min, max) =
            crate::app_extrude::body_display_bounds(&target.entity).ok_or_else(|| {
                invalid(
                    "hole.target_empty",
                    "the selected target body has no display vertices to place a hole on",
                )
            })?;
        if input.x < min.x || input.x > max.x || input.y < min.y || input.y > max.y {
            return Err(invalid(
                "hole.outside_body",
                format!(
                    "the hole centre ({}, {}) is outside the body's XY display bounds \
                     [{}, {}] x [{}, {}]",
                    input.x, input.y, min.x, max.x, min.y, max.y
                ),
            ));
        }

        let top_z = max.z;
        let height = (max.z - min.z).abs();
        let margin = (height * 0.25).max(1.0);
        let through = input.depth.is_none();
        let distance = input.depth.unwrap_or(height + margin);
        if !(distance.is_finite() && distance > 0.0 && distance <= MAX_EXTRUDE_DISTANCE) {
            return Err(invalid(
                "hole.distance_invalid",
                format!("the cut depth {distance} is outside (0, {MAX_EXTRUDE_DISTANCE}]"),
            ));
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "hole.kernel_busy: a solid boolean is running; wait for it to settle before \
                 cutting the hole"
                    .into(),
            ));
        }

        let stamp = TaskStamp::new(command.document, session.generation);
        let (mut diagnostics, base) =
            match (input.counterbore, input.countersink, countersink_height) {
                (Some(counterbore), _, _) => {
                    let (intermediate, diagnostics) = subtract_cylinder(
                        modeler.as_ref(),
                        &stamp,
                        &target.brep,
                        input.x,
                        input.y,
                        top_z,
                        counterbore.diameter * 0.5,
                        counterbore.depth,
                    )?;
                    (diagnostics, intermediate)
                }
                (None, Some(countersink), Some(height)) => {
                    let (intermediate, diagnostics) = subtract_cone(
                        modeler.as_ref(),
                        &stamp,
                        &target.brep,
                        input.x,
                        input.y,
                        top_z,
                        input.diameter * 0.5,
                        countersink.diameter * 0.5,
                        height,
                    )?;
                    (diagnostics, intermediate)
                }
                _ => (Vec::new(), target.brep.clone()),
            };
        let (result, main_diagnostics) = subtract_cylinder(
            modeler.as_ref(),
            &stamp,
            &base,
            input.x,
            input.y,
            top_z,
            input.diameter * 0.5,
            distance,
        )?;
        diagnostics.extend(main_diagnostics);

        let feature_note = match (input.counterbore, input.countersink) {
            (Some(counterbore), _) => format!(
                " with a counterbore of diameter {} and depth {}",
                counterbore.diameter, counterbore.depth
            ),
            (None, Some(countersink)) => format!(
                " with a countersink of diameter {} and angle {}",
                countersink.diameter, countersink.angle
            ),
            (None, None) => String::new(),
        };
        let message = format!(
            "HOLE: cut a {} vertical hole of diameter {} at ({}, {}) from z={top_z} along -Z \
             into body {} (depth {distance}){}",
            if through { "through" } else { "blind" },
            input.diameter,
            input.x,
            input.y,
            target.entity.id.0,
            feature_note
        );
        commit_hole_body(self, command, &target, result, diagnostics, message)
    }
}
