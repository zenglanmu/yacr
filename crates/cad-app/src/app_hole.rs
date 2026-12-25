//! `HOLE <x> <y> <diameter> <depth|THROUGH>`: one simple vertical hole cut.
//!
//! The first slice of a hole feature, kept deliberately narrow:
//!
//! * the selection is **exactly one** top-level exact `Body3d` solid in model
//!   space (no face/edge sub-element ref, no block-instance member, no other
//!   body);
//! * `(x, y)` is the world-space centre on the body's **top** display-bounding
//!   `z` (`max.z`), and the cutter is a cylinder of `diameter` extruded along
//!   world **-Z** into the body;
//! * `depth` is a positive finite blind depth, or `THROUGH` cuts the whole
//!   body height plus the same through-all margin `EXTRUDECUT` uses;
//! * the exact boolean `Subtract` replaces the target row in place (same
//!   id/layer/space/draw order), in one transaction and one undo step.
//!
//! This is **not** a Hole Wizard: sketch points, face normals, counterbores,
//! countersinks, tapped sizes and standard fastener tables are not modelled.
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
use cad_domain::{BrepCurve, Point3, SemanticGeometry};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
    MAX_EXTRUDE_DISTANCE,
};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH>`: cut one simple vertical
    /// cylinder from the selected body's top display bound along world -Z.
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
                    "HOLE takes <x> <y> <diameter> <depth|THROUGH>",
                ))
            }
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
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

        let refs = session.selection.refs().to_vec();
        let target = crate::app_chamfer_edge::hole_target(self, command.document, &refs)?;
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

        let profile = [BrepCurve::Circle {
            center: Point3 {
                x: input.x,
                y: input.y,
                z: top_z,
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
            radius: input.diameter * 0.5,
        }];
        let direction = Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        };
        let extrusion = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::ExtrudeProfile {
                    profile: &profile,
                    direction,
                    distance,
                },
            },
            &|| false,
        )?;
        let (cutter, mut diagnostics) = match extrusion.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "hole.unexpected_mass: the modeler answered an extrusion with mass properties"
                        .into(),
                ))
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

        let subtraction = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    left: &target.brep,
                    right: &cutter,
                },
            },
            &|| false,
        )?;
        let result =
            match subtraction.outcome {
                SolidOutcome::Success(SolidProduct::Body {
                    brep,
                    diagnostics: extra,
                }) => {
                    diagnostics.extend(extra);
                    brep
                }
                SolidOutcome::Success(SolidProduct::Mass(_)) => return Err(CadError::Invariant(
                    "hole.unexpected_mass: the modeler answered the subtract with mass properties"
                        .into(),
                )),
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

        diagnostics.push(Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "hole.applied".into(),
            message: format!(
                "HOLE: cut a {} vertical hole of diameter {} at ({}, {}) from z={top_z} along -Z \
                 into body {} (depth {distance})",
                if through { "through" } else { "blind" },
                input.diameter,
                input.x,
                input.y,
                id.0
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
