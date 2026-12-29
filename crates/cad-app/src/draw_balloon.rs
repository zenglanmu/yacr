impl Application {
    /// `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE ...] [SIZE TIGHT|<mm>]`:
    /// one static
    /// paper style plus the decimal item text and, with a leader target, a
    /// paper LINE from the outline rim to that target plus a two-leg V
    /// arrowhead. The default circle keeps its `AcDbCircle`; square, triangle,
    /// hexagon, diamond, flag, pentagon, flag triangle and box are closed paper
    /// LINE outlines. The circular split line writes an `AcDbCircle` plus one
    /// horizontal diameter paper LINE through the centre; the square split line
    /// writes the four axis-aligned square edges plus one horizontal split
    /// LINE; the square circle inspection writes the square edges plus its
    /// inscribed circle. `None` writes only the centred item text (its leader rim is the
    /// invisible text box) and `Underline` adds one horizontal LINE along the
    /// bottom edge of that box. The shape rows themselves come from
    /// `write_balloon_shape`. The optional `SIZE` tail changes only the
    /// outline radius `R` (default 5 mm, `SIZE <mm>` → `mm / 2`,
    /// `SIZE TIGHT` → digit-fit radius) for the outlined shapes and their
    /// leader rim; `None`/`Underline` keep their text box and underline
    /// geometry unchanged.
    pub(crate) fn draw_balloon(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Balloon(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.balloon_payload",
                    "BALLOON takes a Balloon { item, x, y, leader, shape, size } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BALLOON writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                "BALLOON needs finite paper coordinates",
            ));
        }
        if matches!(
            input.size,
            Some(crate::BalloonSize::Fixed(diameter))
                if !(diameter.is_finite() && diameter > 0.0 && diameter <= 1000.0)
        ) {
            return Err(invalid(
                "drawing.balloon_size",
                "BALLOON SIZE must be TIGHT or a finite number greater than 0 and at most 1000",
            ));
        }
        let radius = balloon_radius(input.size, input.item);
        let leader_rim = match input.leader {
            Some([tx, ty]) => Some(balloon_leader_rim(
                input.shape,
                input.x,
                input.y,
                input.item,
                tx,
                ty,
                radius,
            )?),
            None => None,
        };
        if input.item == 0 {
            return Err(invalid(
                "drawing.balloon_item",
                "the BOM item must be a positive integer",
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
                "BALLOON writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities = Vec::new();
        write_balloon_shape(
            &mut candidate,
            layout,
            &mut entities,
            input.shape,
            input.item,
            input.x,
            input.y,
            radius,
        );
        if let (Some([tx, ty]), Some(rim)) = (input.leader, leader_rim) {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                rim,
                (tx, ty),
                BALLOON_LEADER_ORDER,
                BALLOON_ARROW_ORDER,
            );
        }
        let (change_set, objects) =
            self.commit_symbol_entities(document_id, candidate, transaction, "balloon", &entities)?;
        let diagnostic = Diagnostic {
            object: None,
            code: "drawing.balloon_created".into(),
            message: balloon_message(
                input.shape,
                input.item,
                input.x,
                input.y,
                input.leader,
                radius,
            ),
        };
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![diagnostic],
            measurement: None,
            point_report: None,
        })
    }

    /// `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: one square frame
    /// plus its letter and, with a leader target, a paper LINE from the frame
    /// edge to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_datum_feature(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::DatumFeature(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.datumfeature_payload",
                    "DATUMFEATURE takes a DatumFeature { letter, x, y, leader } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DATUMFEATURE writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                "DATUMFEATURE needs finite paper coordinates",
            ));
        }
        let leader_rim = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "DATUMFEATURE leader coordinates must be finite",
                    ));
                }
                let half = DATUM_FRAME / 2.0;
                let distance = (tx - input.x).hypot(ty - input.y);
                if distance <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "DATUMFEATURE leader target must differ from the datum feature centre",
                    ));
                }
                let ux = (tx - input.x) / distance;
                let uy = (ty - input.y) / distance;
                // The frame is a square centred on `(x, y)`, so the ray toward
                // the target meets its boundary at `half / max(|ux|, |uy|)`.
                let reach = half / ux.abs().max(uy.abs());
                let rim = (input.x + reach * ux, input.y + reach * uy);
                let arm = (rim.0 - tx).hypot(rim.1 - ty);
                if arm <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "DATUMFEATURE leader target must differ from the datum frame edge",
                    ));
                }
                Some(rim)
            }
            None => None,
        };
        if !is_datum_letter(&input.letter) {
            return Err(invalid(
                "drawing.datum_letter",
                "a datum letter is 1..=2 ASCII uppercase letters/digits",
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
                "DATUMFEATURE writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let half = DATUM_FRAME / 2.0;
        let (left, right) = (input.x - half, input.x + half);
        let (bottom, top) = (input.y - half, input.y + half);
        let mut entities = vec![
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, bottom),
                (right, bottom),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, bottom),
                (right, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, top),
                (left, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, top),
                (left, bottom),
            ),
            centered_text(
                candidate.allocate_entity_id(),
                layout,
                input.x,
                input.y,
                input.letter.clone(),
            ),
        ];
        if let (Some([tx, ty]), Some(rim)) = (input.leader, leader_rim) {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                rim,
                (tx, ty),
                DATUM_LEADER_ORDER,
                DATUM_ARROW_ORDER,
            );
        }
        let (change_set, objects) = self.commit_symbol_entities(
            document_id,
            candidate,
            transaction,
            "datumfeature",
            &entities,
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.datumfeature_created".into(),
                    message: format!(
                        "DATUMFEATURE: wrote a {DATUM_FRAME} mm square frame for {:?} at ({} , {}) \
                         with a leader line and V arrow to ({tx} , {ty}); associative datum targets \
                         and a symbol library are NOT IMPLEMENTED",
                        input.letter, input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.datumfeature_created".into(),
                    message: format!(
                        "DATUMFEATURE: wrote a {DATUM_FRAME} mm square frame for {:?} at ({} , {}); \
                         associative datum targets and a symbol library are NOT IMPLEMENTED",
                        input.letter, input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: one feature-control frame
    /// plus its text and, with a leader target, a paper LINE from the frame
    /// edge to that target plus a two-leg V arrowhead.
    pub(crate) fn draw_geom_tol(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::GeomTol(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.geomtol_payload",
                    "GEOMTOL takes a GeomTol { x, y, text, leader } payload",
                ))
            }
        };
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "GEOMTOL writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if !(input.x.is_finite() && input.y.is_finite()) {
            return Err(invalid(
                "drawing.symbol_position",
                "GEOMTOL needs finite paper coordinates",
            ));
        }
        let text = input.text.trim();
        if text.is_empty() {
            return Err(invalid(
                "drawing.geomtol_text",
                "GEOMTOL needs non-empty feature-control text",
            ));
        }
        if text.len() > GEOMTOL_MAX_BYTES {
            return Err(invalid(
                "drawing.geomtol_text",
                format!("a feature-control text is limited to {GEOMTOL_MAX_BYTES} bytes"),
            ));
        }
        if text.chars().any(char::is_control) {
            return Err(invalid(
                "drawing.geomtol_text",
                "a feature-control text cannot contain control characters or line breaks",
            ));
        }
        let width = (text.chars().count() as f64 * GEOMTOL_CHAR_WIDTH).max(GEOMTOL_MIN_WIDTH);
        let half_w = width / 2.0;
        let half_h = GEOMTOL_HEIGHT / 2.0;
        let leader_rim = match input.leader {
            Some([tx, ty]) => {
                if !(tx.is_finite() && ty.is_finite()) {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "GEOMTOL leader coordinates must be finite",
                    ));
                }
                let distance = (tx - input.x).hypot(ty - input.y);
                if distance <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "GEOMTOL leader target must differ from the geom-tol frame centre",
                    ));
                }
                let ux = (tx - input.x) / distance;
                let uy = (ty - input.y) / distance;
                // The frame is an axis-aligned rectangle centred on `(x, y)`;
                // the ray meets its boundary at `min(half_w/|ux|, half_h/|uy|)`.
                let reach_x = if ux == 0.0 {
                    f64::INFINITY
                } else {
                    half_w / ux.abs()
                };
                let reach_y = if uy == 0.0 {
                    f64::INFINITY
                } else {
                    half_h / uy.abs()
                };
                let reach = reach_x.min(reach_y);
                let rim = (input.x + reach * ux, input.y + reach * uy);
                let arm = (rim.0 - tx).hypot(rim.1 - ty);
                if arm <= SYMBOL_LEADER_MIN_DISTANCE {
                    return Err(invalid(
                        "drawing.symbol_position",
                        "GEOMTOL leader target must differ from the geom-tol frame edge",
                    ));
                }
                Some(rim)
            }
            None => None,
        };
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
                "GEOMTOL writes on layer 0, which this document does not have",
            ));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let (left, right) = (input.x - half_w, input.x + half_w);
        let (bottom, top) = (input.y - half_h, input.y + half_h);
        let mut entities = vec![
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, bottom),
                (right, bottom),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, bottom),
                (right, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (right, top),
                (left, top),
            ),
            line(
                candidate.allocate_entity_id(),
                layout,
                (left, top),
                (left, bottom),
            ),
            centered_text(
                candidate.allocate_entity_id(),
                layout,
                input.x,
                input.y,
                text.to_string(),
            ),
        ];
        if let (Some([tx, ty]), Some(rim)) = (input.leader, leader_rim) {
            push_leader(
                &mut candidate,
                layout,
                &mut entities,
                rim,
                (tx, ty),
                GEOMTOL_LEADER_ORDER,
                GEOMTOL_ARROW_ORDER,
            );
        }
        let (change_set, objects) =
            self.commit_symbol_entities(document_id, candidate, transaction, "geomtol", &entities)?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![match input.leader {
                Some([tx, ty]) => Diagnostic {
                    object: None,
                    code: "drawing.geomtol_created".into(),
                    message: format!(
                        "GEOMTOL: wrote a {width} x {GEOMTOL_HEIGHT} mm feature-control frame at \
                         ({} , {}) with a leader line and V arrow to ({tx} , {ty}); datum \
                         references, compound frames and a symbol library are NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
                None => Diagnostic {
                    object: None,
                    code: "drawing.geomtol_created".into(),
                    message: format!(
                        "GEOMTOL: wrote a {width} x {GEOMTOL_HEIGHT} mm feature-control frame at \
                         ({} , {}); datum references, compound frames and a symbol library are \
                         NOT IMPLEMENTED",
                        input.x, input.y
                    ),
                },
            }],
            measurement: None,
            point_report: None,
        })
    }
}
