#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `STRUCTURALMEMBER <size>` / `STRUCTURALMEMBER PROFILE <name>`.
    pub(crate) fn structural_member(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (size, profile) = match &command.payload {
            CommandPayload::StructuralMember(size) => {
                if !(size.is_finite() && (1.0..=200.0).contains(size)) {
                    return Err(invalid(
                        "weldment.size",
                        "the member size must be within 1..=200 model units",
                    ));
                }
                (Some(*size), None)
            }
            CommandPayload::StructuralMemberProfile(name) => {
                let profile = session
                    .weld_profiles
                    .iter()
                    .find(|profile| profile.name == *name)
                    .cloned()
                    .ok_or_else(|| {
                        invalid(
                            "weldment.profile_missing",
                            format!("profile {name:?} is not in the document catalog"),
                        )
                    })?;
                (None, Some(profile))
            }
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "STRUCTURALMEMBER takes a size or a PROFILE <name> payload",
                ))
            }
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "weldment.selection",
                "STRUCTURALMEMBER needs one or more selected straight lines",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut lines: Vec<(EntityId, Point3, Point3)> = Vec::with_capacity(refs.len());
        for reference in &refs {
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "weldment.line",
                    format!("selected entity {} does not exist", reference.entity.0),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &entity.geometry else {
                return Err(invalid(
                    "weldment.line",
                    format!("entity {} is not a LINE", reference.entity.0),
                ));
            };
            let length = (end.x - start.x)
                .hypot(end.y - start.y)
                .hypot(end.z - start.z);
            if !(length.is_finite() && length > 1e-6) {
                return Err(invalid(
                    "weldment.axis",
                    format!("selected line {} is degenerate", reference.entity.0),
                ));
            }
            lines.push((reference.entity, *start, *end));
        }
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let (width, height, inner) = match &profile {
            Some(profile) => (profile.width, profile.height, profile.inner()),
            None => {
                let size = size.unwrap_or(1.0);
                (size, size, None)
            }
        };
        let stamp = TaskStamp::new(document_id, session.generation);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut created: Vec<WeldmentMember> = Vec::new();
        for (line, start, end) in lines {
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let dz = end.z - start.z;
            let distance = dx.hypot(dy).hypot(dz);
            let direction = Point3 {
                x: dx / distance,
                y: dy / distance,
                z: dz / distance,
            };
            let profile_curves = section_profile(&start, &direction, width, height);
            let mut brep = extrude_member(
                modeler.as_ref(),
                &stamp,
                &profile_curves,
                direction,
                distance,
            )?;
            if let Some((inner_w, inner_h)) = inner {
                let inner_start = Point3 {
                    x: start.x - direction.x,
                    y: start.y - direction.y,
                    z: start.z - direction.z,
                };
                let inner_curves = section_profile(&inner_start, &direction, inner_w, inner_h);
                let inner_brep = extrude_member(
                    modeler.as_ref(),
                    &stamp,
                    &inner_curves,
                    direction,
                    distance + 2.0,
                )?;
                brep = subtract_member(modeler.as_ref(), &stamp, &brep, &inner_brep)?;
            }
            let body =
                crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
            let id = candidate.allocate_entity_id();
            let layer = candidate
                .entity(line)
                .map(|entity| entity.layer)
                .unwrap_or(LayerId(0));
            let entity = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(id.0),
                    type_key: "AcDb3dSolid".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer,
                space: SpaceId::Model,
                geometry: SemanticGeometry::Body3d(Box::new(body)),
                draw_order: 0,
            };
            changes.push((id, Some(entity.clone())));
            patches.push(drawing_patch(id, None, Some(entity)));
            created.push(WeldmentMember {
                entity: id,
                line,
                size: width.max(height),
                profile: profile.as_ref().map(|profile| profile.name.clone()),
                end_trim: None,
            });
        }
        let member_profile = profile.as_ref().map(|profile| profile.name.clone());
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "structuralmember",
            transaction,
            &[],
            changes,
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "structuralmember", patches),
        )?;
        session.weldment_members.extend(created.iter().cloned());
        Ok(CommandOutcome {
            objects: created
                .iter()
                .map(|member| ObjectId(member.entity.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "weldment.member_created".into(),
                message: format!(
                    "STRUCTURALMEMBER: created {} member(s) from {}; gussets, end caps, weld                      beads and end trims are separate commands",
                    created.len(),
                    member_profile.unwrap_or_else(|| format!("a {width}x{height} section"))
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `ENDCAP <thickness>`: close the top of selected welded members with plates.
    pub(crate) fn end_cap(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let thickness = match &command.payload {
            CommandPayload::EndCap(thickness) => *thickness,
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "ENDCAP takes a thickness in model units",
                ))
            }
        };
        if !(thickness.is_finite() && (0.5..=50.0).contains(&thickness)) {
            return Err(invalid(
                "weldment.thickness",
                "the end-cap thickness must be within 0.5..=50 model units",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "weldment.selection",
                "ENDCAP needs one or more selected structural members",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        // Resolve each selected body to its member row and source line first.
        let mut targets: Vec<(EntityId, f64, f64, f64, f64)> = Vec::with_capacity(refs.len());
        for reference in &refs {
            let member = session
                .weldment_members
                .iter()
                .find(|member| member.entity == reference.entity)
                .ok_or_else(|| {
                    invalid(
                        "weldment.member",
                        format!("entity {} is not a structural member", reference.entity.0),
                    )
                })?
                .clone();
            let line = drawing.entity(member.line).ok_or_else(|| {
                invalid(
                    "weldment.line_missing",
                    format!(
                        "member {} source line {} is gone",
                        member.entity.0, member.line.0
                    ),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &line.geometry else {
                return Err(invalid(
                    "weldment.line_missing",
                    format!("member {} source line is not a LINE", member.entity.0),
                ));
            };
            let top = start.z.max(end.z);
            targets.push((member.entity, start.x, start.y, top, member.size));
        }
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document_id, session.generation);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut created: Vec<WeldmentEndCap> = Vec::new();
        for (member, x, y, top, size) in targets {
            let profile = square_profile(x, y, top, size);
            let result = execute_solid(
                modeler.as_ref(),
                &SolidRequest {
                    stamp: stamp.clone(),
                    operation: SolidOperation::ExtrudeProfile {
                        profile: &profile,
                        direction: Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: 1.0,
                        },
                        distance: thickness,
                    },
                },
                &|| false,
            )?;
            let brep = match result.outcome {
                SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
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
                SolidOutcome::Success(SolidProduct::Mass(_)) => {
                    return Err(CadError::Invariant(
                        "weldment.mass: the modeler answered an end cap with mass properties"
                            .into(),
                    ))
                }
            };
            let body =
                crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
            let id = candidate.allocate_entity_id();
            let entity = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(id.0),
                    type_key: "AcDb3dSolid".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Body3d(Box::new(body)),
                draw_order: 0,
            };
            changes.push((id, Some(entity.clone())));
            patches.push(drawing_patch(id, None, Some(entity)));
            created.push(WeldmentEndCap {
                entity: id,
                member,
                thickness,
            });
        }
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "endcap",
            transaction,
            &[],
            changes,
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "endcap", patches),
        )?;
        session.weldment_caps.extend(created.iter().cloned());
        Ok(CommandOutcome {
            objects: created
                .iter()
                .map(|cap| ObjectId(cap.entity.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "weldment.cap_created".into(),
                message: format!(
                    "ENDCAP: closed {} member top(s) with {thickness}-unit plates; gussets, weld                      beads, profile libraries and cap trimming are NOT IMPLEMENTED",
                    created.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
