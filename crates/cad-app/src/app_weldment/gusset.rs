#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `GUSSET <height> <thickness>`: a triangular plate between two members.
    pub(crate) fn gusset(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (height, thickness) = match &command.payload {
            CommandPayload::Gusset { height, thickness } => (*height, *thickness),
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "GUSSET takes a Gusset { height, thickness } payload",
                ))
            }
        };
        if !(height.is_finite() && (1.0..=500.0).contains(&height)) {
            return Err(invalid(
                "weldment.gusset_height",
                "the gusset height must be within 1..=500 model units",
            ));
        }
        if !(thickness.is_finite() && (0.5..=50.0).contains(&thickness)) {
            return Err(invalid(
                "weldment.thickness",
                "the gusset thickness must be within 0.5..=50 model units",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.len() != 2 {
            return Err(invalid(
                "weldment.gusset_selection",
                "GUSSET needs exactly two selected structural members",
            ));
        }
        if refs[0].entity == refs[1].entity {
            return Err(invalid(
                "weldment.gusset_selection",
                "GUSSET needs two different structural members",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut members = Vec::with_capacity(2);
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
                    format!("member {} source line is gone", member.entity.0),
                )
            })?;
            let SemanticGeometry::Line { start, end } = &line.geometry else {
                return Err(invalid(
                    "weldment.line_missing",
                    format!("member {} source line is not a LINE", member.entity.0),
                ));
            };
            members.push((member, *start, *end));
        }
        let (a, b) = (&members[0], &members[1]);
        let base_a = a.1.z.min(a.2.z);
        let base_b = b.1.z.min(b.2.z);
        if (base_a - base_b).abs() > 1e-6 {
            return Err(invalid(
                "weldment.gusset_base",
                "both members must start at the same Z for a gusset",
            ));
        }
        let length_a = (a.1.z - a.2.z).abs();
        let length_b = (b.1.z - b.2.z).abs();
        if height > length_a.min(length_b) + 1e-9 {
            return Err(invalid(
                "weldment.gusset_height",
                format!(
                    "the gusset height {height} exceeds the shorter member ({:.3})",
                    length_a.min(length_b)
                ),
            ));
        }
        let dx = b.1.x - a.1.x;
        let dy = b.1.y - a.1.y;
        let span = dx.hypot(dy);
        if span <= 1e-6 {
            return Err(invalid(
                "weldment.gusset_span",
                "the two members share the same XY position",
            ));
        }
        let normal = Point3 {
            x: -dy / span,
            y: dx / span,
            z: 0.0,
        };
        let offset = -thickness * 0.5;
        let z = base_a;
        let profile = vec![
            BrepCurve::Line {
                start: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z,
                },
                end: Point3 {
                    x: b.1.x + normal.x * offset,
                    y: b.1.y + normal.y * offset,
                    z,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: b.1.x + normal.x * offset,
                    y: b.1.y + normal.y * offset,
                    z,
                },
                end: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z: z + height,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z: z + height,
                },
                end: Point3 {
                    x: a.1.x + normal.x * offset,
                    y: a.1.y + normal.y * offset,
                    z,
                },
            },
        ];
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "weldment.kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document_id, session.generation);
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: stamp.clone(),
                operation: SolidOperation::ExtrudeProfile {
                    profile: &profile,
                    direction: normal,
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
                    "weldment.mass: the modeler answered a gusset with mass properties".into(),
                ))
            }
        };
        let body = crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
        let mut candidate = drawing;
        let transaction = next_transaction_id();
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
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "gusset",
            transaction,
            &[],
            vec![(id, Some(entity.clone()))],
            &[],
            &[],
            &[],
        )?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                "gusset",
                vec![drawing_patch(id, None, Some(entity))],
            ),
        )?;
        let gusset = WeldmentGusset {
            entity: id,
            member_a: a.0.entity,
            member_b: b.0.entity,
            height,
            thickness,
        };
        session.weldment_gussets.push(gusset.clone());
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "weldment.gusset_created".into(),
                message: format!(
                    "GUSSET: created a {height} x {thickness} triangular plate between members {}                      and {}; end trimming, weld beads, profile libraries and skewed members are                      NOT IMPLEMENTED",
                    a.0.entity.0, b.0.entity.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
