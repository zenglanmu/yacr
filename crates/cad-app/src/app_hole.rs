//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal>]`, `HOLE POINT <diameter> <depth|THROUGH> [CBORE ... | CSINK ...] [THREAD <nominal>]` and `HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...] [THREAD <nominal>]`: one hole cut vertically from the body's top bound (explicit), from the point's z plane when that z lies strictly inside the body (`POINT`; otherwise the body top) or along one selected planar face normal (`FACE`), with an optional counterbore/countersink and an optional cosmetic thread decoration.
//!
//! Selections (every refusal happens before any kernel work or transaction):
//! * explicit: exactly one top-level exact `Body3d` solid in model space (no sub-element, no block instance, no other body);
//! * `POINT`: exactly two top-level model-space refs — one such exact body and one `SemanticGeometry::Point` (either order). The centre is the point's `(x, y)`; payload `x`/`y` are not read. The point's `z` becomes the hole top when it lies **strictly** inside the body's display-bounding z span (`min.z + 1e-9 < z < max.z - 1e-9`); a point on either z bound, outside the span, or with a non-finite z keeps the body top `max.z` (the pre-existing behaviour). Anything else is `hole.point_selection`;
//! * `FACE`: exactly one top-level model-space ref — one exact solid `Body3d` plus a `brep:face:<shell>/<face>` sub-element key naming a `BrepSurface::Plane` face. Anything else (whole body, edge key, several refs, instance path, foreign/paper-space ref, non-body, missing shell/face, no exact B-rep) is `hole.face_selection`; a non-planar face is `hole.face_plane`; `center_from_point` together with `center_from_face` is `hole.invalid_payload`. CBORE/CSINK take the same shared validation as the explicit form; giving both is `hole.counterbore_csink`. A degenerate/non-finite face region or a hole circle that does not fit entirely inside the face region is `hole.face_bounds`; a ring topology that is not exactly one outer loop with holes is `hole.face_loops` (see below).
//!
//! Explicit and `POINT` geometry: `(x, y)` is the world centre on the hole top plane — the body's **top** display-bounding `z` (`max.z`) for the explicit form, and for `POINT` the selected point's `z` when strictly inside the body's z span, otherwise `max.z`; the cutter is a cylinder along world `-Z`; `depth` is a positive finite blind depth or `THROUGH` cuts the drop from the hole top to `min.z` plus `max(drop * 0.25, 1.0)`. A counterbore is a wider, shallower cylinder cut first; a countersink is a cone frustum (top radius `countersink diameter / 2`, bottom radius hole radius, height `(R - r) / tan(angle / 2)`; blind holes require `height < depth`). `CBORE` and `CSINK` are mutually exclusive. The same validation and rules apply to `FACE`; there the main cut distance is the blind depth or the face-normal `THROUGH` projection (so a through hole places no depth bound relative to the body, matching the explicit through hole). Only the final B-rep is stored; the exact `Subtract` replaces the target row in place (same id/layer/space/draw order), in one transaction and one undo step.
//!
//! `FACE` geometry: the centre is the **area centroid** of the planar face region, not an average of boundary samples. Each boundary loop is sampled into a closed world-space polyline (`Line` start points, a full `Circle` in 64 chords, a proper `Arc` in `ceil(64 * sweep / 2π)` chords; an `Unsupported` curve is `hole.face_bounds` unless the loop has no samples at all), projected into an orthonormal frame of the face plane and treated as a polygon for topology and fit. Ring topology is validated **before** the region centroid formula (degenerate-ring area checks run first and stay `hole.face_bounds`): a single ring is its own outer boundary; with several rings exactly one must **strictly contain** every vertex of every other ring (a vertex on the boundary does not count), and every inner ring must have all vertices strictly inside the outer ring, no edge crossing (or touching) any outer edge, and inner rings must be pairwise edge-disjoint and non-nested (no island in a hole). Zero or several outer candidates, a protruding/touching inner vertex, an edge crossing, overlapping inner rings or a nested inner ring is the stable code `hole.face_loops: the face rings are not one outer loop with holes` (with a reason) before any kernel work or transaction. With the classification proven, every loop contributes its **exact** area and area centroid from the closed-form Green-theorem integrals for `Line`, `Circle` and `Arc` edges (a loop with a curve that cannot be integrated exactly falls back to the shoelace area/centroid of its sampled polygon); the outer loop and the inner (hole) loops are subtracted: `C = (A_out·C_out − Σ A_in·C_in) / (A_out − Σ A_in)` with `A_i = |A_i|` (orientation-independent, so reversed loop directions do not matter; line-only loops give the same result as shoelace). The world centroid is `origin + u·x + v·y` in the world plane frame after the placement maps the boundary. Area/degeneracy arithmetic uses the exact signed area. The sampled polygon remains the authority for simplicity, ring containment and the hole-circle fit below (conservative chordal sampling). A face with no boundary points is `hole.face_empty`; a zero/degenerate or non-finite area (including `A_in ≥ A_out − 1e-9` or material area `≤ 1e-9`), an unsupported curve mixed with sampled geometry or a loop with fewer than three distinct points is `hole.face_bounds`.
//!
//! The `FACE` form additionally requires the **whole hole circle** to lie in the face region. With `r = max(main radius, CBORE radius, CSINK mouth radius)` (the widest cutter of the selected feature), the area centroid must be inside the outer sampled loop and outside every inner sampled loop (even-odd point-in-polygon), and its distance to **every** sampled boundary loop edge must be at least `r − 1e-9`; otherwise `hole.face_bounds: the hole (radius {r:.2}) does not fit inside the face boundary` is returned before any kernel work or transaction, writing nothing. A concave face whose area centroid falls outside its own outer loop, and a ring-shaped face whose area centroid falls inside its inner hole, are refused by the same code: the hole centre must be in material. Geometric area/fit failures are `hole.face_bounds`; topological violations are `hole.face_loops` (above), also with zero writes. The cut depth along the inward normal is still **not** checked against the 3D body interior (a blind hole is not required to stay inside the body's bounds).
//!
//! The outer normal is the placement-mapped surface normal (negated when `face.reversed`), normalised like `resolve_mate_ref`; the cut goes along its negation (inward). A blind depth is the cylinder length along inward; `THROUGH` projects every display-mesh vertex onto inward (`max = max_i dot(v_i - centroid, inward)`) and uses `distance = max + max(max * 0.25, 1.0)`; a non-finite/non-positive `max` or a distance outside `(0, MAX_EXTRUDE_DISTANCE]` is `hole.distance_invalid`. Each cutter is built in a **local** frame (circle at `(0, 0, 0)`, normal `+Z`, extruded along local `-Z`; or the countersink cone bottom at `(0, 0, -height)`), mapped by `SolidOperation::Transform` with `T = translation(centroid) * rotation_between((0, 0, -1), inward)`, and subtracted. Without a feature that is three kernel calls (`ExtrudeProfile`, `Transform`, `Boolean Subtract`); a counterbore adds a first cylinder pair and a countersink a cone pair, each mapped by the same `T` and cut before the main cylinder, for six calls in total.
//!
//! `THREAD <nominal>` never changes the cut. The host validates `thread_nominal` before selection or kernel work (`hole.thread` when not finite/positive or above `1_000_000`; `hole.thread_diameter` when not larger than the main hole `diameter`; the CBORE/CSINK mouth does not enter that comparison), then appends one model-space construction `CIRCLE` on the hole's top plane in the same transaction/undo step: the centre is the hole centre at the hole's top `z` (the explicit top display bound, the `POINT` point-z plane when strictly inside the body or the body top otherwise, or the `FACE` centroid), the radius is `nominal / 2` and the normal is world `+Z`. A `THREAD <standard>` naming one of the 76 standard designations in `app_hole/thread.rs` (the single source) sets `thread_standard` as well: `METRIC_THREADS` holds the 26 ISO metric coarse/fine names (12 bare `M<d>` coarse plus 14 `M<d>x<pitch>` fine), `INCH_THREADS` holds 23 unified inch UNC/UNF names (`#4-40`..`1-1/4-12`, including the numbered `#4`/`#6`/`#8`/`#10` sizes), `PIPE_THREADS` holds 9 BSPP (ISO 228) parallel pipe names (`G1/8`, `G1/4`, `G3/8`, `G1/2`, `G3/4`, `G1`, `G1-1/4`, `G1-1/2`, `G2`, canonical `G` and hyphenated fractions) and `BSPT_THREADS` holds 9 BSPT (ISO 7-1 / BS 21) taper pipe names (`R1/8`, `R1/4`, `R3/8`, `R1/2`, `R3/4`, `R1`, `R1-1/4`, `R1-1/2`, `R2`, canonical uppercase `R` and hyphenated fractions, matched case-insensitively only in the canonical slash/hyphen spelling) and `NPT_THREADS` holds 9 NPT (ASME B1.20.1) taper pipe names (`NPT1/8`, `NPT1/4`, `NPT3/8`, `NPT1/2`, `NPT3/4`, `NPT1`, `NPT1-1/4`, `NPT1-1/2`, `NPT2`, canonical uppercase `NPT` and hyphenated fractions, matched case-insensitively only in the canonical slash/hyphen spelling). The BSPP, BSPT and NPT tables stay separate (`G1/2` needs `19.0`, `R1/2` needs `18.5`, `NPT1/2` needs `18.259`). A designation outside the standard tables is accepted as a custom metric `M<major>x<pitch>` or custom trapezoidal `Tr<major>x<pitch>` (positive finite plain decimals, pitch smaller than the major diameter, both at most `1_000_000`), each with canonical `M`/`Tr` prefix and lowercase `x`, whose tap drill is `major - pitch`. The standard/custom designation is resolved first (`hole.thread` for an unknown name; `G`/`R`/`NPT` names never enter the custom M/Tr parsers), the main hole `diameter` must equal the standard tap-drill diameter (or `major - pitch` for a custom designation) within `1e-6` (`hole.thread_standard` otherwise, before the nominal/diameter checks), and `thread_nominal` carries the standard's nominal (or the custom major) diameter so the circle and `hole.thread` diagnostic are unchanged; a custom `thread_nominal` that differs from the designation's major diameter by more than `1e-6` is `hole.thread`. The success diagnostic `hole.thread` names the circle; the existing `hole.applied` message is unchanged, and the outcome objects are the replaced body plus the circle.
//!
//! This is **not** a full Hole Wizard: the standard thread names only pick the tap-drill check and the cosmetic circle (no standard hole body, thread depth or pitch geometry), the `FACE` form takes only a planar face (with or without CBORE/CSINK), and no body-interior containment check along the cut depth is made. The command records no applied feature-history row (there is no rebuild evaluator for the hole's `x`/`y`/diameter single value). A missing modeler and a busy solid-boolean slot refuse by name.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_domain::{
    BrepCurve, BrepData, BrepFace, BrepPlacement, BrepSurface, Point3, SemanticGeometry, Transform3,
};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, PrimitiveSpec, SolidModeler, SolidOperation, SolidOutcome,
    SolidProduct, SolidRequest, MAX_EXTRUDE_DISTANCE,
};

mod face_cutters;
pub(crate) mod face_region;
mod point_top;
mod thread;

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

/// Replace the target body row in place with `result`, in one transaction/undo
/// step, and append the `hole.applied` diagnostic with `applied_message`.
fn commit_hole_body(
    app: &mut Application,
    command: &Command,
    target: &crate::app_chamfer_edge::SolidEditTarget,
    result: BrepData,
    mut diagnostics: Vec<Diagnostic>,
    applied_message: String,
    decoration: Option<thread::CosmeticThread>,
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
    let (change_set, before, stored, id, thread_entity, thread_display) = {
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
        let thread_entity = decoration.map(|decoration| thread::build_circle(drawing, decoration));
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("hole", transaction)?;
            staged.update_entity(after)?;
            if let Some(entity) = &thread_entity {
                staged.insert_entity(entity.clone())?;
                staged.update_entity_display(entity.id, thread::construction_attributes())?;
            }
            staged.commit()?
        };
        let stored = drawing.entity(id).cloned().ok_or_else(|| {
            CadError::Invariant(format!("HOLE: entity {} vanished after commit", id.0))
        })?;
        let stored_thread = thread_entity
            .as_ref()
            .map(|entity| {
                drawing.entity(entity.id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "HOLE: entity {} vanished after commit",
                        entity.id.0
                    ))
                })
            })
            .transpose()?;
        let thread_display = stored_thread
            .as_ref()
            .map(|entity| drawing.entity_display_state(entity.id));
        (
            change_set,
            before,
            stored,
            id,
            stored_thread,
            thread_display,
        )
    };
    let mut patches = vec![drawing_patch(id, Some(before), Some(stored))];
    if let Some(entity) = &thread_entity {
        patches.push(DrawingPatch {
            id: entity.id,
            before: None,
            after: Some(entity.clone()),
            before_state: None,
            after_state: thread_display,
        });
    }
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord {
            transaction: change_set.transaction,
            label: "hole".into(),
            patches,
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
    let mut objects = vec![ObjectId(id.0)];
    if let (Some(entity), Some(decoration)) = (&thread_entity, decoration) {
        objects.push(ObjectId(entity.id.0));
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "hole.thread".into(),
            message: format!(
                "cosmetic thread Ø{} (construction circle) at the hole top",
                decoration.nominal
            ),
        });
    }
    Ok(CommandOutcome {
        objects,
        changes: Some(Arc::new(change_set)),
        diagnostics,
        measurement: None,
        point_report: None,
    })
}

impl Application {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
    /// CSINK <diameter> <angle>]`, `HOLE POINT <diameter> <depth|THROUGH>
    /// [...]` or `HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`:
    /// cut one hole. The explicit and `POINT` forms cut a vertical cylinder
    /// along world -Z from the body's top display bound (explicit form) or,
    /// for `POINT`, from the selected sketch point's z plane when that z lies
    /// strictly inside the body's z span (otherwise the body top), preceded
    /// by the optional counterbore cylinder or countersink cone; the `FACE`
    /// form cuts along the inward normal of one selected planar face starting
    /// at its centroid, with the same optional feature pair. The `POINT` form
    /// resolves the centre from the selected sketch point.
    pub(crate) fn hole_selected_body(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Hole(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "hole.invalid_payload",
                    "HOLE takes <x> <y> <diameter> <depth|THROUGH> \
                     [CBORE <diameter> <depth> | CSINK <diameter> <angle>] \
                     [THREAD <nominal>] or \
                     HOLE POINT <diameter> <depth|THROUGH> [...] or \
                     HOLE FACE <diameter> <depth|THROUGH> \
                     [CBORE <diameter> <depth> | CSINK <diameter> <angle>] \
                     [THREAD <nominal>]",
                ))
            }
        };
        if input.center_from_point && input.center_from_face {
            return Err(invalid(
                "hole.invalid_payload",
                "HOLE cannot combine the POINT and FACE forms; give at most one",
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
        let features = face_cutters::validate_features(input.clone())?;
        let thread_nominal = thread::validate_thread(&input)?;
        let feature_note = match (features.counterbore, features.countersink) {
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

        let refs = session.selection.refs().to_vec();
        if input.center_from_face {
            let (target, face) = hole_face_selection(self, command.document, &refs)?;
            let mut radius = input.diameter * 0.5;
            if let Some(counterbore) = features.counterbore {
                radius = radius.max(counterbore.diameter * 0.5);
            }
            if let Some(countersink) = features.countersink {
                radius = radius.max(countersink.diameter * 0.5);
            }
            face.region.ensure_radius_fits(radius)?;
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
            let (mut diagnostics, base) = match (
                features.counterbore,
                features.countersink,
                features.countersink_height,
            ) {
                (Some(counterbore), _, _) => {
                    let (intermediate, diagnostics) = face_cutters::subtract_face_cutter(
                        modeler.as_ref(),
                        &stamp,
                        &target.brep,
                        face.centroid,
                        face.inward,
                        counterbore.diameter * 0.5,
                        counterbore.depth,
                    )?;
                    (diagnostics, intermediate)
                }
                (None, Some(countersink), Some(height)) => {
                    let (intermediate, diagnostics) = face_cutters::subtract_face_cone(
                        modeler.as_ref(),
                        &stamp,
                        &target.brep,
                        face.centroid,
                        face.inward,
                        input.diameter * 0.5,
                        countersink.diameter * 0.5,
                        height,
                    )?;
                    (diagnostics, intermediate)
                }
                _ => (Vec::new(), target.brep.clone()),
            };
            let (result, main_diagnostics) = face_cutters::subtract_face_cutter(
                modeler.as_ref(),
                &stamp,
                &base,
                face.centroid,
                face.inward,
                input.diameter * 0.5,
                distance,
            )?;
            diagnostics.extend(main_diagnostics);
            let message = format!(
                "HOLE: cut a {} face-normal hole of diameter {} at face centroid ({}, {}, {}) \
                 along inward ({}, {}, {}) into body {} (depth {distance}){feature_note}",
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
            let decoration = thread_nominal.map(|nominal| thread::CosmeticThread {
                center: face.centroid,
                nominal,
            });
            return commit_hole_body(
                self,
                command,
                &target,
                result,
                diagnostics,
                message,
                decoration,
            );
        }
        let (target, input, point_z) = if input.center_from_point {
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
                Some(point.z),
            )
        } else {
            (
                crate::app_chamfer_edge::hole_target(self, command.document, &refs)?,
                input,
                None,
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

        let top_z = point_top::top_z(point_z, min.z, max.z);
        let through = input.depth.is_none();
        let distance = point_top::vertical_distance(top_z, min.z, input.depth);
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
        let (mut diagnostics, base) = match (
            input.counterbore,
            input.countersink,
            features.countersink_height,
        ) {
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
        let decoration = thread_nominal.map(|nominal| thread::CosmeticThread {
            center: Point3 {
                x: input.x,
                y: input.y,
                z: top_z,
            },
            nominal,
        });
        commit_hole_body(
            self,
            command,
            &target,
            result,
            diagnostics,
            message,
            decoration,
        )
    }
}
