impl Application {

    /// `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: one paper text plus
    /// a short underline and, with a leader target, a paper LINE from the
    /// underline's left anchor to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_surface_finish(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::SurfaceFinish(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.surfacefinish_payload",
                    "SURFACEFINISH takes a SurfaceFinish { x, y, text, leader } payload",
                ))
            }
        };
        let text = annotation_text(
            &input.text,
            SURFACEFINISH_MAX_BYTES,
            "drawing.surfacefinish_text",
            "SURFACEFINISH",
            "surface-finish",
        )?
        .to_string();
        let (document_id, layout, mut candidate) =
            self.paper_symbol_target(session, command, "SURFACEFINISH", input.x, input.y)?;
        let baseline = input.y - SURFACEFINISH_UNDERLINE_DROP;
        let anchor = (input.x, baseline);
        let leader_target = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "SURFACEFINISH leader coordinates must be finite",
                    ));
                }
                if (tx - anchor.0).hypot(ty - anchor.1) <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "SURFACEFINISH leader target must differ from the surface-finish anchor",
                    ));
                }
                Some((tx, ty))
            }
            None => None,
        };
        let transaction = next_transaction_id();
        let mut entities = vec![
            text_at(
                candidate.allocate_entity_id(),
                layout,
                input.x,
                input.y,
                text,
                CALLOUT_TEXT_HEIGHT,
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (input.x, baseline),
                (input.x + SURFACEFINISH_UNDERLINE, baseline),
            ),
        ];
        if let Some(target) = leader_target {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                anchor,
                target,
                SURFACE_LEADER_ORDER,
                SURFACE_ARROW_ORDER,
            );
        }
        let (change_set, objects) = self.commit_symbol_entities(
            document_id,
            candidate,
            transaction,
            "surfacefinish",
            &entities,
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.surfacefinish_created".into(),
                    message: format!(
                        "SURFACEFINISH: wrote a {CALLOUT_TEXT_HEIGHT} mm surface-finish text and \
                         its {SURFACEFINISH_UNDERLINE} mm underline at ({} , {}) with a leader \
                         line and V arrow to ({tx} , {ty}); associative surfaces, \
                         symbol-library variants and compound frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.surfacefinish_created".into(),
                    message: format!(
                        "SURFACEFINISH: wrote a {CALLOUT_TEXT_HEIGHT} mm surface-finish text and \
                         its {SURFACEFINISH_UNDERLINE} mm underline at ({} , {}); associative \
                         surfaces, symbol-library variants and compound frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: one paper text plus a
    /// short fixed leader line, or with a leader target an explicit paper LINE
    /// from the text origin to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_hole_callout(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::HoleCallout(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.holecallout_payload",
                    "HOLECALLOUT takes a HoleCallout { x, y, text, leader } payload",
                ))
            }
        };
        let text = annotation_text(
            &input.text,
            HOLECALLOUT_MAX_BYTES,
            "drawing.holecallout_text",
            "HOLECALLOUT",
            "hole-callout",
        )?
        .to_string();
        let (document_id, layout, mut candidate) =
            self.paper_symbol_target(session, command, "HOLECALLOUT", input.x, input.y)?;
        let leader_target = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "HOLECALLOUT leader coordinates must be finite",
                    ));
                }
                if (tx - input.x).hypot(ty - input.y) <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "HOLECALLOUT leader target must differ from the hole-callout text origin",
                    ));
                }
                Some((tx, ty))
            }
            None => None,
        };
        let transaction = next_transaction_id();
        let (dx, dy) = HOLECALLOUT_LEADER_END;
        let mut entities = vec![text_at(
            candidate.allocate_entity_id(),
            layout,
            input.x,
            input.y,
            text,
            CALLOUT_TEXT_HEIGHT,
        )];
        match leader_target {
            Some(target) => push_leader(
                &mut candidate,
                layout,
                &mut entities,
                (input.x, input.y),
                target,
                HOLECALLOUT_LEADER_ORDER,
                HOLECALLOUT_ARROW_ORDER,
            ),
            None => entities.push(line(
                candidate.allocate_entity_id(),
                layout,
                (input.x, input.y),
                (input.x + dx, input.y + dy),
            )),
        }
        let (change_set, objects) = self.commit_symbol_entities(
            document_id,
            candidate,
            transaction,
            "holecallout",
            &entities,
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.holecallout_created".into(),
                    message: format!(
                        "HOLECALLOUT: wrote a {CALLOUT_TEXT_HEIGHT} mm hole-callout text and a \
                         leader line with V arrow to ({tx} , {ty}) at ({} , {}); associative \
                         hole links and symbol-library frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.holecallout_created".into(),
                    message: format!(
                        "HOLECALLOUT: wrote a {CALLOUT_TEXT_HEIGHT} mm hole-callout text and a \
                         {dx} x {dy} mm leader at ({} , {}); arrowheads, associative hole links \
                         and symbol-library frames are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// The shared paper-sheet gate: active paper layout, finite coordinates and
    /// layer 0. Returns the layout and a cloned drawing to mutate.
    fn paper_symbol_target(
        &self,
        session: &SessionState,
        command: &Command,
        op: &str,
        x: f64,
        y: f64,
    ) -> CadResult<(DocumentId, LayoutId, cad_db::DrawingDatabase)> {
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                format!("{op} writes onto the active paper sheet; switch to a sheet first"),
            ));
        };
        if !(x.is_finite() && y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                format!("{op} needs finite paper coordinates"),
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if drawing.layout(layout).is_none() {
            return Err(invalid(
                "drawing.no_sheet",
                format!("layout {} does not exist", layout.0),
            ));
        }
        if drawing.layer(LayerId(0)).is_none() {
            return Err(invalid(
                "drawing.missing_layer",
                format!("{op} writes on layer 0, which this document does not have"),
            ));
        }
        Ok((document_id, layout, drawing))
    }

    /// One transaction, one ChangeSet, one entity-only undo record with an add
    /// patch per entity.
    pub(crate) fn commit_symbol_entities(
        &mut self,
        document_id: DocumentId,
        mut candidate: cad_db::DrawingDatabase,
        transaction: TransactionId,
        label: &'static str,
        entities: &[DbEntity],
    ) -> CadResult<(cad_db::ChangeSet, Vec<ObjectId>)> {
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
        let objects = entities
            .iter()
            .map(|entity| ObjectId(entity.id.0))
            .collect();
        Ok((change_set, objects))
    }
}
