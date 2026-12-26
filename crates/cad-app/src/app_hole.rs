//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
//! CSINK <diameter> <angle>]` and `HOLE POINT <diameter> <depth|THROUGH>
//! [CBORE ... | CSINK ...]`: one vertical hole cut with an optional
//! cylindrical counterbore or tapered countersink.
//!
//! The first slice of a hole feature, kept deliberately narrow:
//!
//! * the explicit-centre selection is **exactly one** top-level exact
//!   `Body3d` solid in model space (no face/edge sub-element ref, no
//!   block-instance member, no other body);
//! * the `POINT` form takes **exactly two** top-level model-space refs: one
//!   such exact body and one `SemanticGeometry::Point` sketch point, in either
//!   order. The hole centre is the point's `(x, y)` (its `z` is ignored); the
//!   payload's `x`/`y` placeholders are not read. Anything else — a wrong
//!   count, a missing point, two points, two bodies, a sub-element, a
//!   block-instance member, a foreign-document or paper-space ref, or a
//!   non-body/non-point entity — refuses as `hole.point_selection` before any
//!   kernel work;
//! * `(x, y)` is the world-space centre on the body's **top** display-bounding
//!   `z` (`max.z`), and the cutter is a cylinder of `diameter` extruded along
//!   world **-Z** into the body;
//! * `depth` is a positive finite blind depth, or `THROUGH` cuts the whole
//!   body height plus the same through-all margin `EXTRUDECUT` uses;
//! * an optional counterbore is a wider, shallower cylinder cut from the same
//!   top plane **before** the main hole: `ExtrudeProfile` + `Boolean Subtract`
//!   on the target gives an intermediate B-rep, then the main cylinder is
//!   extruded and subtracted from that intermediate; only the final B-rep is
//!   stored. Without a counterbore the single-cylinder call sequence is
//!   unchanged;
//! * an optional countersink (`CSINK <diameter> <angle>`) is a cone frustum
//!   cut from the same top plane before the main hole: the primitive cone has
//!   its top circle (`radius_top = countersink diameter / 2`) at the body top
//!   `top_z`, its bottom circle (`radius_bottom = main hole radius`) at
//!   `top_z - h`, and `h = (R_csink - r_hole) / tan(angle / 2 in radians)`;
//!   `Primitive` + `Boolean Subtract` gives an intermediate B-rep, then the
//!   main cylinder is cut as usual. A blind main hole requires `h < depth`;
//!   a through main hole does not bound `h` by the body height. `CBORE` and
//!   `CSINK` are mutually exclusive;
//! * after the centre is resolved (explicit or from the selected point), the
//!   diameter/depth/counterbore/countersink validation, the XY display-bounds
//!   check, the cut sequence and the commit are the same code path; the exact
//!   boolean `Subtract` replaces the target row in place (same
//!   id/layer/space/draw order), in one transaction and one undo step.
//!
//! This is **not** a full Hole Wizard: selected sketch points locate the
//! centre, but face normals, tapped sizes and standard fastener tables are
//! not modelled.
//! The command records no applied feature-history row, because this slice has
//! no rebuild evaluator for a hole (its `x`/`y`/diameter are not part of the
//! history row's single value).
//!
//! Every refusal happens before any kernel work or transaction: bad payload
//! values, a wrong selection, a centre outside the body's XY display bounds,
//! a missing modeler, and a busy solid-boolean slot all refuse by name.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::DbEntity;
use cad_domain::{BrepCurve, BrepData, Point3, SemanticGeometry};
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

impl Application {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
    /// CSINK <diameter> <angle>]` or `HOLE POINT <diameter> <depth|THROUGH>
    /// [...]`: cut one vertical cylinder from the selected body's top display
    /// bound along world -Z, preceded by the optional counterbore cylinder or
    /// countersink cone. The `POINT` form resolves the centre from the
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
                     HOLE POINT <diameter> <depth|THROUGH> [...]",
                ))
            }
        };
        if !input.center_from_point && !(input.x.is_finite() && input.y.is_finite()) {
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

        let after_body =
            crate::app_drawing::solids::solid_body(result, self.solid_tessellator.as_deref())?;
        let document_id = command.document;
        let mut candidate = {
            let document = self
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
        self.publish_candidate(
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
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "hole.applied".into(),
            message: format!(
                "HOLE: cut a {} vertical hole of diameter {} at ({}, {}) from z={top_z} along -Z \
                 into body {} (depth {distance}){}",
                if through { "through" } else { "blind" },
                input.diameter,
                input.x,
                input.y,
                id.0,
                feature_note
            ),
        });
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
