#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `WELDBEAD <leg> <length>`: a fillet bead along the base between members.
    pub(crate) fn weld_bead(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (leg, length) = match &command.payload {
            CommandPayload::WeldBead { leg, length } => (*leg, *length),
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "WELDBEAD takes a WeldBead { leg, length } payload",
                ))
            }
        };
        if !(leg.is_finite() && (1.0..=50.0).contains(&leg)) {
            return Err(invalid(
                "weldment.weld_leg",
                "the weld leg must be within 1..=50 model units",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.len() != 2 || refs[0].entity == refs[1].entity {
            return Err(invalid(
                "weldment.weld_selection",
                "WELDBEAD needs exactly two different selected structural members",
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
                "weldment.weld_base",
                "both members must start at the same Z for a base weld",
            ));
        }
        let dx = b.1.x - a.1.x;
        let dy = b.1.y - a.1.y;
        let span = dx.hypot(dy);
        if span <= 1e-6 {
            return Err(invalid(
                "weldment.weld_span",
                "the two members share the same XY position",
            ));
        }
        if !(length.is_finite() && length > 0.0 && length <= span + 1e-9) {
            return Err(invalid(
                "weldment.weld_length",
                format!("the weld length must be within 0..={span:.3}"),
            ));
        }
        let direction = Point3 {
            x: dx / span,
            y: dy / span,
            z: 0.0,
        };
        let normal = Point3 {
            x: -direction.y,
            y: direction.x,
            z: 0.0,
        };
        let z = base_a;
        let start = Point3 {
            x: a.1.x,
            y: a.1.y,
            z,
        };
        let profile = vec![
            BrepCurve::Line {
                start,
                end: Point3 {
                    x: start.x + normal.x * leg,
                    y: start.y + normal.y * leg,
                    z,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: start.x + normal.x * leg,
                    y: start.y + normal.y * leg,
                    z,
                },
                end: Point3 {
                    x: start.x,
                    y: start.y,
                    z: z + leg,
                },
            },
            BrepCurve::Line {
                start: Point3 {
                    x: start.x,
                    y: start.y,
                    z: z + leg,
                },
                end: start,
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
                    direction,
                    distance: length,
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
                    "weldment.mass: the modeler answered a weld bead with mass properties".into(),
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
            "weldbead",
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
                "weldbead",
                vec![drawing_patch(id, None, Some(entity))],
            ),
        )?;
        session.weldment_welds.push(WeldmentWeld {
            entity: id,
            member_a: a.0.entity,
            member_b: b.0.entity,
            leg,
            length,
        });
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "weldment.weld_created".into(),
                message: format!(
                    "WELDBEAD: created a {leg} leg x {length} long fillet bead between members {}                      and {}; multi-pass beads, weld symbols, trimming and profile libraries are                      NOT IMPLEMENTED",
                    a.0.entity.0, b.0.entity.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
impl Application {
    /// `WELDPROFILE ADD|RENAME|DELETE`: the document's section catalog.
    pub(crate) fn weld_profile(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::WeldProfile(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "WELDPROFILE takes a catalog edit payload",
                ))
            }
        };
        let action = input.action.to_ascii_uppercase();
        let name = input.name.trim().to_string();
        match action.as_str() {
            "ADD" => {
                let kind = input.kind.to_ascii_uppercase();
                let profile = match kind.as_str() {
                    "RECT" => WeldProfile::rect(name.clone(), input.width, input.height),
                    "TUBE" => WeldProfile::tube(name.clone(), input.width, input.wall),
                    other => {
                        return Err(invalid(
                            "weldment.profile_kind",
                            format!("unknown section {other:?} (expected RECT or TUBE)"),
                        ))
                    }
                };
                profile.validate().map_err(CadError::Unsupported)?;
                if session.weld_profiles.iter().any(|entry| entry.name == name) {
                    return Err(invalid(
                        "weldment.profile_exists",
                        format!("profile {name:?} already exists"),
                    ));
                }
                if session.weld_profiles.len() >= 32 {
                    return Err(invalid(
                        "weldment.profile_cap",
                        "the catalog is limited to 32 profiles",
                    ));
                }
                session.weld_profiles.push(profile);
            }
            "RENAME" => {
                let new_name = input.rename_to.trim().to_string();
                let index = session
                    .weld_profiles
                    .iter()
                    .position(|entry| entry.name == name)
                    .ok_or_else(|| {
                        invalid(
                            "weldment.profile_missing",
                            format!("profile {name:?} is not in the catalog"),
                        )
                    })?;
                WeldProfile::rect(new_name.clone(), 10.0, 10.0)
                    .validate()
                    .map_err(CadError::Unsupported)?;
                if session
                    .weld_profiles
                    .iter()
                    .enumerate()
                    .any(|(other, entry)| other != index && entry.name == new_name)
                {
                    return Err(invalid(
                        "weldment.profile_exists",
                        format!("profile {new_name:?} already exists"),
                    ));
                }
                let old = session.weld_profiles[index].name.clone();
                session.weld_profiles[index].name = new_name.clone();
                for member in &mut session.weldment_members {
                    if member.profile.as_deref() == Some(old.as_str()) {
                        member.profile = Some(new_name.clone());
                    }
                }
            }
            "DELETE" => {
                if session
                    .weldment_members
                    .iter()
                    .any(|member| member.profile.as_deref() == Some(name.as_str()))
                {
                    return Err(invalid(
                        "weldment.profile_in_use",
                        format!("profile {name:?} is used by a structural member"),
                    ));
                }
                let before = session.weld_profiles.len();
                session.weld_profiles.retain(|profile| profile.name != name);
                if session.weld_profiles.len() == before {
                    return Err(invalid(
                        "weldment.profile_missing",
                        format!("profile {name:?} is not in the catalog"),
                    ));
                }
            }
            other => {
                return Err(invalid(
                    "weldment.profile_action",
                    format!("unknown WELDPROFILE action {other:?} (ADD, RENAME or DELETE)"),
                ))
            }
        }
        Ok(CommandOutcome::none())
    }
}
