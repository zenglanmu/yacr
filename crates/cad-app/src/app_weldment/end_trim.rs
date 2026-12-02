#![allow(unused_imports, unused_macros)]
use super::*;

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
impl Application {
    /// `WELDSYMBOL <kind> <length> <angle>`: typed symbol + paper annotation.
    pub(crate) fn weld_symbol(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (kind, length, angle) = match &command.payload {
            CommandPayload::WeldSymbol {
                kind,
                length,
                angle,
            } => (kind.to_ascii_uppercase(), *length, *angle),
            // The interactive WELDSYMBOL tool sends no payload: the kind, length
            // and angle are the session typed channel, exactly like REVOLVE's
            // axis/angle. The typed command line still carries an explicit
            // payload and takes the arm above.
            CommandPayload::None => {
                let index = session
                    .tool_parameter(ToolParameter::WeldSymbolKind)
                    .number()
                    .ok_or_else(|| {
                        invalid("weldment.symbol_kind", "the weld-symbol kind is not set")
                    })?;
                let index = index.round() as usize;
                let kind = WeldSymbol::KINDS.get(index).copied().ok_or_else(|| {
                    invalid(
                        "weldment.symbol_kind",
                        format!("weld-symbol kind index {index} is not one of the six kinds"),
                    )
                })?;
                let length = session
                    .tool_parameter(ToolParameter::WeldSymbolLength)
                    .number()
                    .ok_or_else(|| {
                        invalid(
                            "weldment.symbol_length",
                            "the weld-symbol length is not set",
                        )
                    })?;
                let angle = session
                    .tool_parameter(ToolParameter::WeldSymbolAngle)
                    .number()
                    .ok_or_else(|| {
                        invalid("weldment.symbol_angle", "the weld-symbol angle is not set")
                    })?;
                (kind.to_string(), length, angle)
            }
            _ => {
                return Err(invalid(
                    "weldment.payload",
                    "WELDSYMBOL takes a kind, length and angle payload",
                ))
            }
        };
        let refs = session.selection.refs().to_vec();
        if refs.len() != 1 {
            return Err(invalid(
                "weldment.symbol_selection",
                "WELDSYMBOL needs exactly one selected weld bead",
            ));
        }
        let member = refs[0].entity;
        if !session
            .weldment_welds
            .iter()
            .any(|weld| weld.entity == member)
        {
            return Err(invalid(
                "weldment.weld_member",
                format!("entity {} is not a weld bead", member.0),
            ));
        }
        let symbol = WeldSymbol {
            member,
            kind,
            length,
            angle,
        };
        symbol.validate().map_err(CadError::Unsupported)?;
        if session
            .weld_symbols
            .iter()
            .any(|symbol| symbol.member == member)
        {
            return Err(invalid(
                "weldment.symbol_exists",
                format!("weld {} already carries a symbol", member.0),
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layout = drawing
            .layouts()
            .next()
            .ok_or_else(|| {
                invalid(
                    "drawing.sheet_missing",
                    "WELDSYMBOL needs at least one drawing sheet for its annotation",
                )
            })?
            .id;
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let id = candidate.allocate_entity_id();
        let anchor = 170.0 - 8.0 * (session.weld_symbols.len().min(10) as f64);
        let entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbText".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Paper(layout),
            geometry: SemanticGeometry::Text {
                text: symbol.text(),
                position: Point3 {
                    x: 35.0,
                    y: anchor,
                    z: 0.0,
                },
                style: StyleId(0),
                height: 4.0,
                rotation: 0.0,
                font: None,
                h_align: cad_domain::TextAlignH::Left,
                v_align: cad_domain::TextAlignV::Bottom,
                wrap_width: None,
                width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
                line_spacing: cad_domain::TextLineSpacing::default(),
                mirrored: false,
            },
            draw_order: 900,
        };
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "weldsymbol",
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
                "weldsymbol",
                vec![drawing_patch(id, None, Some(entity))],
            ),
        )?;
        session.weld_symbols.push(symbol.clone());
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "weldment.symbol_created".into(),
                message: format!(
                    "WELDSYMBOL: attached a {} symbol to weld {} and printed \"{}\" on the sheet;                      leaders, arrow placement and symbol libraries are NOT IMPLEMENTED",
                    symbol.kind,
                    member.0,
                    symbol.text()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
