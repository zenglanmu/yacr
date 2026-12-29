
/// Paper `draw_order` of the optional weld-symbol leader line: below the
/// symbol TEXT (`900`) and every sheet table band, above notes (`800`) and the
/// paper-symbol band (`810`).
const WELD_SYMBOL_LEADER_ORDER: i64 = 890;
/// First paper `draw_order` of the two V arrowhead legs (891 then 892).
const WELD_SYMBOL_ARROW_ORDER: i64 = 891;
/// Length of each arrowhead leg on paper (millimetres).
const WELD_SYMBOL_ARROW_LENGTH: f64 = 3.0;
/// Half of the V arrowhead opening (15°, so the two legs span 30°).
const WELD_SYMBOL_ARROW_HALF_ANGLE: f64 = std::f64::consts::PI / 12.0;
/// Smallest symbol-to-leader-target distance (paper millimetres) that counts
/// as distinct; a target within this radius of the symbol anchor is refused.
const WELD_SYMBOL_LEADER_MIN_DISTANCE: f64 = 0.5;

/// One paper-space LINE on layer 0 (z = 0) with its own draw order.
fn symbol_paper_line(
    id: EntityId,
    layout: cad_domain::LayoutId,
    start: (f64, f64),
    end: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: start.0,
                y: start.1,
                z: 0.0,
            },
            end: Point3 {
                x: end.0,
                y: end.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

impl Application {
    /// `ENDTRIM <angle>`: cut the far end of selected square members at an angle.
    pub(crate) fn end_trim(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let angle = match &command.payload {
            CommandPayload::EndTrim(angle) => *angle,
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "ENDTRIM takes an angle in degrees",
                ))
            }
        };
        if !(angle.is_finite() && (1.0..=60.0).contains(&angle)) {
            return Err(invalid(
                "weldment.trim_angle",
                "the end-trim angle must be within 1..=60 degrees",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "weldment.selection",
                "ENDTRIM needs one or more selected structural members",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut targets = Vec::with_capacity(refs.len());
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
            if member.profile.is_some() {
                return Err(CadError::Unsupported(
                    "weldment.trim_profile: profile (tube/rectangle) member end trimming is not modelled"
                        .into(),
                ));
            }
            if let Some(existing) = member.end_trim {
                return Err(invalid(
                    "weldment.trim_exists",
                    format!(
                        "member {} is already trimmed at {existing} degrees",
                        member.entity.0
                    ),
                ));
            }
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
            targets.push((member, *start, *end));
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
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut trimmed: Vec<(EntityId, f64)> = Vec::new();
        for (member, start, end) in targets {
            let dx = end.x - start.x;
            let dy = end.y - start.y;
            let dz = end.z - start.z;
            let distance = dx.hypot(dy).hypot(dz);
            if !(distance.is_finite() && distance > 1e-6) {
                return Err(invalid(
                    "weldment.axis",
                    format!("member {} source line is degenerate", member.entity.0),
                ));
            }
            let direction = Point3 {
                x: dx / distance,
                y: dy / distance,
                z: dz / distance,
            };
            let helper = if direction.z.abs() < 0.9 {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                }
            } else {
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                }
            };
            let cross = |a: &Point3, b: &Point3| Point3 {
                x: a.y * b.z - a.z * b.y,
                y: a.z * b.x - a.x * b.z,
                z: a.x * b.y - a.y * b.x,
            };
            let normalize = |v: Point3| {
                let length = v.x.hypot(v.y).hypot(v.z);
                Point3 {
                    x: v.x / length,
                    y: v.y / length,
                    z: v.z / length,
                }
            };
            let u = normalize(cross(&direction, &helper));
            let radians = angle.to_radians();
            let normal = normalize(Point3 {
                x: direction.x * radians.cos() - u.x * radians.sin(),
                y: direction.y * radians.cos() - u.y * radians.sin(),
                z: direction.z * radians.cos() - u.z * radians.sin(),
            });
            let e1 = normalize(cross(&normal, &u));
            let e2 = normalize(cross(&normal, &e1));
            let reach = (distance + member.size * 4.0 + 10.0) * 2.0;
            let center = Point3 {
                x: end.x,
                y: end.y,
                z: end.z,
            };
            let corners = [
                Point3 {
                    x: center.x + e1.x * reach + e2.x * reach,
                    y: center.y + e1.y * reach + e2.y * reach,
                    z: center.z + e1.z * reach + e2.z * reach,
                },
                Point3 {
                    x: center.x - e1.x * reach + e2.x * reach,
                    y: center.y - e1.y * reach + e2.y * reach,
                    z: center.z - e1.z * reach + e2.z * reach,
                },
                Point3 {
                    x: center.x - e1.x * reach - e2.x * reach,
                    y: center.y - e1.y * reach - e2.y * reach,
                    z: center.z - e1.z * reach - e2.z * reach,
                },
                Point3 {
                    x: center.x + e1.x * reach - e2.x * reach,
                    y: center.y + e1.y * reach - e2.y * reach,
                    z: center.z + e1.z * reach - e2.z * reach,
                },
            ];
            let mut curves = Vec::with_capacity(4);
            for index in 0..4 {
                curves.push(BrepCurve::Line {
                    start: corners[index],
                    end: corners[(index + 1) % 4],
                });
            }
            let cutter = extrude_member(modeler.as_ref(), &stamp, &curves, normal, reach)?;
            let existing = candidate.entity(member.entity).cloned().ok_or_else(|| {
                invalid(
                    "weldment.member",
                    format!("member body {} is gone", member.entity.0),
                )
            })?;
            let SemanticGeometry::Body3d(body) = &existing.geometry else {
                return Err(invalid(
                    "weldment.member",
                    format!("entity {} is not a body", member.entity.0),
                ));
            };
            let brep = subtract_member(
                modeler.as_ref(),
                &stamp,
                body.exact_brep().ok_or_else(|| {
                    invalid(
                        "weldment.trim_exact",
                        "the member has no exact B-rep to trim",
                    )
                })?,
                &cutter,
            )?;
            let body =
                crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
            let mut after = existing.clone();
            after.geometry = SemanticGeometry::Body3d(Box::new(body));
            patches.push(drawing_patch(
                member.entity,
                Some(existing),
                Some(after.clone()),
            ));
            let mut staged = candidate.begin_drawing_transaction("endtrim", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?;
            trimmed.push((member.entity, angle));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "endtrim", patches),
        )?;
        for (entity, angle) in &trimmed {
            if let Some(member) = session
                .weldment_members
                .iter_mut()
                .find(|member| member.entity == *entity)
            {
                member.end_trim = Some(*angle);
            }
        }
        Ok(CommandOutcome {
            objects: trimmed.iter().map(|(entity, _)| ObjectId(entity.0)).collect(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "weldment.trim_created".into(),
                message: format!(
                    "ENDTRIM: cut {} member end(s) at {angle} degrees; profile members, near ends,                      multiple trims and weld symbols are NOT IMPLEMENTED",
                    trimmed.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
