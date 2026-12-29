impl Application {
    /// `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]`: typed symbol +
    /// paper annotation and, with a leader, its paper LINE and V arrowhead.
    pub(crate) fn weld_symbol(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (kind, length, angle, leader) = match &command.payload {
            CommandPayload::WeldSymbol(input) => (
                input.kind.to_ascii_uppercase(),
                input.length,
                input.angle,
                input.leader,
            ),
            // The interactive WELDSYMBOL tool sends no payload: the kind, length
            // and angle are the session typed channel, exactly like REVOLVE's
            // axis/angle. That channel has no leader target, so the interactive
            // form only writes the symbol and its TEXT. The typed command line
            // still carries an explicit payload and takes the arm above.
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
                (kind.to_string(), length, angle, None)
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
        let anchor = 170.0 - 8.0 * (session.weld_symbols.len().min(10) as f64);
        if let Some([lx, ly]) = leader {
            if !(lx.is_finite() && ly.is_finite()) {
                return Err(invalid(
                    "weldment.symbol_leader",
                    "WELDSYMBOL leader coordinates must be finite",
                ));
            }
            if (35.0 - lx).hypot(anchor - ly) <= WELD_SYMBOL_LEADER_MIN_DISTANCE {
                return Err(invalid(
                    "weldment.symbol_leader",
                    "the leader target must differ from the symbol position",
                ));
            }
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
        let mut entities = Vec::new();
        entities.push(DbEntity {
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
        });
        if let Some([lx, ly]) = leader {
            entities.push(symbol_paper_line(
                candidate.allocate_entity_id(),
                layout,
                (35.0, anchor),
                (lx, ly),
                WELD_SYMBOL_LEADER_ORDER,
            ));
            // Direction from the target back toward the symbol anchor; both
            // legs leave the target at ±15° around it, so the V opens toward
            // the symbol and its tip sits on the target (same rule as DRAWNOTE).
            let distance = (35.0 - lx).hypot(anchor - ly);
            let direction = ((35.0 - lx) / distance, (anchor - ly) / distance);
            let (sin, cos) = WELD_SYMBOL_ARROW_HALF_ANGLE.sin_cos();
            for (index, sign) in [1.0_f64, -1.0_f64].into_iter().enumerate() {
                let s = sign * sin;
                let vx = direction.0 * cos - direction.1 * s;
                let vy = direction.0 * s + direction.1 * cos;
                entities.push(symbol_paper_line(
                    candidate.allocate_entity_id(),
                    layout,
                    (lx, ly),
                    (
                        lx + WELD_SYMBOL_ARROW_LENGTH * vx,
                        ly + WELD_SYMBOL_ARROW_LENGTH * vy,
                    ),
                    WELD_SYMBOL_ARROW_ORDER + index as i64,
                ));
            }
        }
        let label = "weldsymbol";
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            label,
            transaction,
            &[],
            entity_changes,
            &[],
            &[],
            &[],
        )?;
        let patches = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, label, patches),
        )?;
        session.weld_symbols.push(symbol.clone());
        let objects: Vec<ObjectId> = entities
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        let leader_detail = match leader {
            Some([lx, ly]) => format!(" with a leader line and V arrow to ({lx} , {ly})"),
            None => String::new(),
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "weldment.symbol_created".into(),
                message: format!(
                    "WELDSYMBOL: attached a {} symbol to weld {} and printed \"{}\" on the sheet{}; an interactive arrow-placement editor is NOT IMPLEMENTED",
                    symbol.kind,
                    member.0,
                    symbol.text(),
                    leader_detail
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
