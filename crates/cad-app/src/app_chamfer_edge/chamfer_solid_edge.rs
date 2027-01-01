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
        let (body, seeds) = match &command.payload {
            CommandPayload::SolidEdgeSeed { body, seed } => (body.clone(), vec![*seed]),
            CommandPayload::SolidEdgeSeeds { body, seeds } => (body.clone(), seeds.clone()),
            _ => {
                return Err(invalid(
                    "chamferedge.requires_payload",
                    "CHAMFEREDGE takes the host-built SolidEdgeSeed { body, seed } or \
                     SolidEdgeSeeds { body, seeds } payload; it is started by its edge-pick \
                     capture, never by a typed line",
                ))
            }
        };
        if seeds.is_empty() {
            return Err(invalid(
                "chamferedge.requires_payload",
                "CHAMFEREDGE needs at least one edge seed; the captured list is empty",
            ));
        }
        if seeds.len() > crate::app_chamfer_edge::MAX_SOLID_EDGE_PICKS {
            return Err(invalid(
                "chamferedge.edge_budget",
                format!(
                    "one CHAMFEREDGE run accepts at most {} edges, got {}",
                    crate::app_chamfer_edge::MAX_SOLID_EDGE_PICKS,
                    seeds.len()
                ),
            ));
        }
        if seeds
            .iter()
            .any(|seed| !seed.x.is_finite() || !seed.y.is_finite() || !seed.z.is_finite())
        {
            return Err(invalid(
                "chamferedge.pick_missed",
                "the captured edge seed point must be finite",
            ));
        }
        // A repeated seed names the same click twice. Refuse it by name instead
        // of letting the kernel resolve a (possibly changed) edge a second time.
        for (index, first) in seeds.iter().enumerate() {
            for (offset, second) in seeds[index + 1..].iter().enumerate() {
                let distance = (first.x - second.x)
                    .hypot(first.y - second.y)
                    .hypot(first.z - second.z);
                if distance <= crate::app_chamfer_edge::DUPLICATE_EDGE_SEED_TOLERANCE {
                    return Err(invalid(
                        "chamferedge.duplicate_seed",
                        format!(
                            "edge seed {} repeats seed {} at ({}, {}, {}); pick each edge once",
                            index + offset + 2,
                            index + 1,
                            second.x,
                            second.y,
                            second.z
                        ),
                    ));
                }
            }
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

        // Apply the seeds **in pick order** to the evolving body: each kernel
        // answer becomes the next call's input. Everything is simulated on this
        // local B-rep, so any refusal (or a mid-list kernel failure) returns
        // before the document is touched — the whole command writes nothing.
        let stamp = TaskStamp::new(command.document, session.generation);
        // A symmetric chamfer is the `None` form; only a genuinely different B
        // distance rides the asymmetric one.
        let asymmetric_second = (second != distance).then_some(second);
        let mut current = target.brep;
        let mut kernel_diagnostics = Vec::new();
        for seed in &seeds {
            let request = SolidRequest {
                stamp: stamp.clone(),
                operation: SolidOperation::Chamfer {
                    brep: &current,
                    selector: SolidEdgeSelector::NearestToPoint(*seed),
                    distance,
                    second: asymmetric_second,
                },
            };
            let result = execute_solid(modeler.as_ref(), &request, &|| false)?;

            let (brep, diagnostics) = match result.outcome {
                SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => {
                    (brep, diagnostics)
                }
                SolidOutcome::Success(SolidProduct::Mass(_)) => {
                    return Err(CadError::Invariant(
                        "chamferedge.unexpected_mass: the modeler answered an edge chamfer with \
                         mass properties"
                            .into(),
                    ))
                }
                // The kernel owns every capability and selection answer;
                // re-prefixing it here would hide which refusal actually fired.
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
            current = brep;
            kernel_diagnostics.extend(diagnostics);
        }

        let after_body =
            crate::app_drawing::solids::solid_body(current, self.solid_tessellator.as_deref())?;
        // The historical one-edge run keeps its exact undo label; a multi-edge
        // run names the plural so the history entry does not claim one edge.
        let action_label = if seeds.len() == 1 {
            "chamfer edge"
        } else {
            "chamfer edges"
        };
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
                let mut staged = drawing.begin_drawing_transaction(action_label, transaction)?;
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
                label: action_label.into(),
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
        // One `chamferedge.applied` per seed, in pick order. Each names the two
        // set-backs and its seed, never *which* edge was cut: the seam returns
        // only the product body. A single-seed run emits exactly the historical
        // sentence.
        for seed in &seeds {
            diagnostics.push(Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "chamferedge.applied".into(),
                message: format!(
                    "CHAMFEREDGE: chamfered the edge nearest the seed ({}, {}, {}) with \
                     set-back A={distance}, B={second}",
                    seed.x, seed.y, seed.z
                ),
            });
        }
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
