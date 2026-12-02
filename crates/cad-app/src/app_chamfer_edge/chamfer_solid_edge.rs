#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `CHAMFEREDGE`: cut one edge of the selected exact solid in place.
    ///
    /// Everything that can refuse happens before the transaction, so a failed
    /// run bumps no revision and records no undo entry. The kernel is asked with
    /// the seed point and the two set-backs; its answers
    /// (`solid.lift_requires_planar`, `solid.edge_not_found`,
    /// `solid.chamfer_failed`, `solid.kernel_failed`) pass through unchanged.
    pub(crate) fn chamfer_solid_edge(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (body, seed) = match &command.payload {
            CommandPayload::SolidEdgeSeed { body, seed } => (body.clone(), *seed),
            _ => {
                return Err(invalid(
                    "chamferedge.requires_payload",
                    "CHAMFEREDGE takes the host-built SolidEdgeSeed { body, seed } payload; \
                     it is started by its one-pick capture, never by a typed line",
                ))
            }
        };
        if !seed.x.is_finite() || !seed.y.is_finite() || !seed.z.is_finite() {
            return Err(invalid(
                "chamferedge.pick_missed",
                "the captured edge seed point must be finite",
            ));
        }

        // The selection/text payload is re-resolved here: the entity may have
        // been erased or replaced between the pick and Enter.
        let target = chamfer_edge_target(self, command.document, std::slice::from_ref(&body))?;

        // The distances are validated **here**, not at tool start: the strip's
        // two controls are the only way to fix them.
        let distance = validate_chamfer_distance(
            session
                .tool_parameter(ToolParameter::ChamferDistanceA)
                .number()
                .unwrap_or(0.0),
        )?;
        let second = validate_chamfer_distance(
            session
                .tool_parameter(ToolParameter::ChamferDistanceB)
                .number()
                .unwrap_or(0.0),
        )?;

        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        // The background boolean owns the kernel mutex: refuse by name rather
        // than block the command thread on it.
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "chamferedge.kernel_busy: a solid boolean is running; wait for it to settle \
                 before chamfering an edge"
                    .into(),
            ));
        }

        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::Chamfer {
                brep: &target.brep,
                selector: SolidEdgeSelector::NearestToPoint(seed),
                distance,
                // A symmetric chamfer is the `None` form; only a genuinely
                // different B distance rides the asymmetric one.
                second: (second != distance).then_some(second),
            },
        };
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;

        let (brep, kernel_diagnostics) = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "chamferedge.unexpected_mass: the modeler answered an edge chamfer with mass \
                     properties"
                        .into(),
                ))
            }
            // The kernel owns every capability and selection answer; re-prefixing
            // it here would hide which refusal actually fired.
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
            crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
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
                    "chamferedge.selection_changed",
                    format!(
                        "entity {} vanished before the chamfer could be committed",
                        target.entity.id.0
                    ),
                )
            })?;
            let id = before.id;
            let mut after = before.clone();
            // The id, object metadata (including the `AcDb3dSolid` type key),
            // layer, space and draw order stay exactly what they were; only the
            // geometry is replaced.
            after.geometry = SemanticGeometry::Body3d(Box::new(after_body));
            let transaction = crate::app_drawing::next_transaction_id();
            let change_set = {
                let mut staged = drawing.begin_drawing_transaction("chamfer edge", transaction)?;
                staged.update_entity(after)?;
                staged.commit()?
            };
            let stored = drawing.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "CHAMFEREDGE: entity {} vanished after commit",
                    id.0
                ))
            })?;
            (change_set, before, stored, id)
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "chamfer edge".into(),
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

        let mut diagnostics = kernel_diagnostics;
        // Names the two set-backs and the seed, never *which* edge was cut: the
        // seam returns only the product body.
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "chamferedge.applied".into(),
            message: format!(
                "CHAMFEREDGE: chamfered the edge nearest the seed ({}, {}, {}) with set-back \
                 A={distance}, B={second}",
                seed.x, seed.y, seed.z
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
/// The seam's own valid set-back rule, reused as the command's refusal.
///
/// `SolidRequest::validate` applies the same `(0, MAX_CHAMFER_DISTANCE]` bound;
/// checking it here turns a malformed distance into the typed
/// `chamferedge.distance_invalid` code instead of a generic seam error.
pub(crate) fn validate_chamfer_distance(value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 && value <= MAX_CHAMFER_DISTANCE {
        return Ok(value);
    }
    Err(invalid(
        "chamferedge.distance_invalid",
        format!(
            "the chamfer set-back must be finite and in (0, {MAX_CHAMFER_DISTANCE}], got {value}"
        ),
    ))
}
/// A plan-level `CHAMFEREDGE` refusal: `InvalidInput` carrying its stable code.
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// A short honest description of a rejected row, reusing the boolean wording.
pub(crate) fn describe_entity(entity: &DbEntity) -> String {
    crate::app_drawing::solids::describe_operand(entity)
}
