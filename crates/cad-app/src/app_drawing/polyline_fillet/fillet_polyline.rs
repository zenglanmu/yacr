#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `FILLET POLYLINE`: round every eligible junction of the one selected
    /// polyline with the session `filletRadius`.
    pub(crate) fn fillet_polyline(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let modes = session.drafting_extras.corner_modes();
        let spec = PolylineCornerSpec::Fillet {
            radius: polyline_parameter(session, ToolParameter::FilletRadius, "fillet")?,
            trim: modes.trim(),
        };
        self.polyline_corner_edit(session, command, spec)
    }

    /// `CHAMFER POLYLINE`: chamfer every eligible junction with the session
    /// `chamferDistanceA`/`B` (or the angle method's stored angle).
    pub(crate) fn chamfer_polyline(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let modes = session.drafting_extras.corner_modes();
        let a = polyline_parameter(session, ToolParameter::ChamferDistanceA, "chamfer")?;
        let (b, angle) = match modes.chamfer_method() {
            crate::session_state::ChamferMethod::Distance => (
                polyline_parameter(session, ToolParameter::ChamferDistanceB, "chamfer")?,
                None,
            ),
            // Applied per vertex: `b = a·sin α / sin(φ + α)` with the local
            // corner angle `φ`, exactly like the two-line angle method.
            crate::session_state::ChamferMethod::Angle => {
                (0.0, Some(modes.chamfer_angle_radians()))
            }
        };
        let spec = PolylineCornerSpec::Chamfer {
            a,
            b,
            angle,
            trim: modes.trim(),
        };
        self.polyline_corner_edit(session, command, spec)
    }

    /// The shared polyline corner edit: resolve the single selection, plan the
    /// rewrite **before any write**, then commit one transaction / one undo record.
    fn polyline_corner_edit(
        &mut self,
        session: &SessionState,
        command: &Command,
        spec: PolylineCornerSpec,
    ) -> CadResult<CommandOutcome> {
        let stem = spec.stem();
        let command_name = spec.command_name();
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                stem,
                "invalid_payload",
                format!("{command_name} takes no payload; the selected polyline is the input"),
            ));
        }
        let references = session.selection.refs();
        let [reference] = references else {
            return Err(invalid(
                stem,
                "selection",
                format!(
                    "{command_name} modifies exactly one polyline, got {} selected",
                    references.len()
                ),
            ));
        };
        if reference.document != command.document {
            return Err(invalid(
                stem,
                "not_addressable",
                format!(
                    "the selected ref for entity {} belongs to another document",
                    reference.entity.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(CadError::Unsupported(refusal(
                stem,
                "not_addressable",
                format!(
                    "{command_name} needs a model-space polyline with an addressable entity \
                     identity; entity {} is referenced through a block instance or a sub-element",
                    reference.entity.0
                ),
            )));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let entity = candidate.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                stem,
                "target_missing",
                format!(
                    "entity {} does not exist in this drawing",
                    reference.entity.0
                ),
            )
        })?;
        let (points, bulges, closed) = match &entity.geometry {
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => (points.clone(), bulges.clone(), *closed),
            other => {
                return Err(CadError::Unsupported(refusal(
                    stem,
                    "not_polyline",
                    format!(
                        "{command_name} needs an LWPOLYLINE pick; {} is not supported",
                        class_name(other)
                    ),
                )));
            }
        };
        let tol = corner_tolerance();
        let plan =
            plan_polyline_corners(&points, &bulges, closed, spec, tol).map_err(plan_error)?;
        if plan.cornered == 0 {
            return Err(invalid(
                stem,
                if spec.trim() {
                    "nothing_to_modify"
                } else {
                    "no_join"
                },
                format!(
                    "{command_name}: no eligible junction could be modified ({} skipped)",
                    plan.skipped
                ),
            ));
        }
        let entity_id = entity.id;
        let transaction = next_transaction_id();
        let (candidate_drawing, changes, objects) = if spec.trim() {
            let mut after = entity.clone();
            after.geometry = SemanticGeometry::Polyline {
                points: plan.points.clone(),
                bulges: plan.bulges.clone(),
                closed: plan.closed,
                width: 0.0,
            };
            let change_set = {
                let mut staged = candidate.begin_drawing_transaction(spec.label(), transaction)?;
                staged.update_entity(after.clone())?;
                staged.commit()?
            };
            (candidate, change_set, vec![ObjectId(entity_id.0)])
        } else {
            let inserted_entities: Vec<(EntityId, DbEntity)> = plan
                .inserted
                .iter()
                .map(|geometry| {
                    let draw_order = candidate
                        .model_space()
                        .iter()
                        .map(|entity| entity.draw_order)
                        .max()
                        .map(|max| max.saturating_add(1))
                        .unwrap_or(0);
                    let new_id = candidate.allocate_entity_id();
                    let new_entity = DbEntity {
                        object: cad_db::DbObject {
                            id: ObjectId(new_id.0),
                            type_key: class_name(geometry).to_string(),
                            revision: Revision(0),
                            source_handle: None,
                        },
                        id: new_id,
                        layer: session.active_layer,
                        space: SpaceId::Model,
                        geometry: geometry.clone(),
                        draw_order,
                    };
                    (new_id, new_entity)
                })
                .collect();
            let change_set = {
                let mut staged = candidate.begin_drawing_transaction(spec.label(), transaction)?;
                for (_, entity) in &inserted_entities {
                    staged.insert_entity(entity.clone())?;
                }
                staged.commit()?
            };
            let objects = inserted_entities
                .iter()
                .map(|(id, _)| ObjectId(id.0))
                .collect();
            (candidate, change_set, objects)
        };
        // Re-read the committed entities so undo patches store exact values.
        let mut patches = Vec::new();
        if spec.trim() {
            let stored = candidate_drawing
                .entity(entity_id)
                .cloned()
                .ok_or_else(|| {
                    CadError::Invariant(format!(
                        "{command_name}: the polyline vanished after commit"
                    ))
                })?;
            patches.push(drawing_patch(entity_id, Some(entity.clone()), Some(stored)));
        } else {
            for object in &objects {
                let stored = candidate_drawing
                    .entity(EntityId(object.0))
                    .cloned()
                    .ok_or_else(|| {
                        CadError::Invariant(format!(
                            "{command_name}: inserted entity vanished after commit"
                        ))
                    })?;
                patches.push(drawing_patch(EntityId(object.0), None, Some(stored)));
            }
        }
        self.publish_candidate(
            document_id,
            candidate_drawing,
            DrawingUndoRecord {
                transaction: changes.transaction,
                label: spec.label().to_string(),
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
        let detail = match spec {
            PolylineCornerSpec::Fillet { radius, .. } => format!("R={radius}"),
            PolylineCornerSpec::Chamfer { a, b, angle, .. } => match angle {
                Some(angle) => format!("A={a}, angle={} deg", angle.to_degrees()),
                None => format!("A={a}, B={b}"),
            },
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(changes)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(entity_id.0)),
                code: spec.diagnostic_code().into(),
                message: format!(
                    "{command_name}: {detail} at {} junction(s), {} skipped, {} joining \
                     entit(ies) inserted (trim={})",
                    plan.cornered,
                    plan.skipped,
                    plan.inserted.len(),
                    spec.trim()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// Read one session tool parameter as a finite number, or refuse by name.
pub(crate) fn polyline_parameter(
    session: &SessionState,
    parameter: ToolParameter,
    stem: &str,
) -> CadResult<f64> {
    match session.tool_parameter(parameter) {
        ToolValue::Number(value) if value.is_finite() => Ok(value),
        other => Err(invalid(
            stem,
            "parameter_missing",
            format!(
                "session parameter '{}' holds no finite number ({:?})",
                parameter.key(),
                other
            ),
        )),
    }
}
/// An `<stem>.polyline_<code>: <detail>` [`CadError::InvalidInput`].
pub(crate) fn invalid(stem: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(refusal(stem, code, detail))
}
/// Classify a planner refusal: the capability gaps stay unsupported, a supported
/// shape whose numbers do not work is `InvalidInput`.
pub(crate) fn plan_error(message: String) -> CadError {
    if message.contains(".polyline_not_planar") || message.contains(".polyline_arc_chain") {
        CadError::Unsupported(message)
    } else {
        CadError::InvalidInput(message)
    }
}
