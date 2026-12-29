impl Application {

    /// `LAYERPMODE [ON|OFF]`: the document's `LAYERP` snapshot gate.
    ///
    /// AutoCAD saves `LAYERPMODE` **in the drawing**, so the gate is a document
    /// header value ([`cad_db::DrawingDatabase::layer_pmode`]) rather than a
    /// session flag: `ON` (the default) records one `LAYERP` step per real layer
    /// setting change and `OFF` suppresses only that recording, not the change
    /// itself. Bare `LAYERPMODE` reports the stored value and writes nothing.
    ///
    /// `OFF` is written to `document.json` → `variables.layer_pmode` (one header
    /// revision, header-only `ChangeSet`, no undo step); the key is absent for the
    /// default `ON`, so an old archive stays byte-identical. Writing the stored
    /// value is a named no-op (`layerpmode.unchanged`) and raises no revision.
    pub(super) fn layer_pmode(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let enabled_now = self
            .workspace
            .documents
            .get(&document_id)
            .is_none_or(|document| document.drawing.layer_pmode());
        match &command.payload {
            CommandPayload::None => {
                let state = if enabled_now { "ON" } else { "OFF" };
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layerpmode.report".into(),
                        message: format!("LAYERPMODE is {state}"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandPayload::LayerPmode(enabled) => {
                if *enabled == enabled_now {
                    return Ok(CommandOutcome {
                        objects: Vec::new(),
                        changes: None,
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "layerpmode.unchanged".into(),
                            message: format!(
                                "LAYERPMODE is already {}; nothing was written",
                                if enabled_now { "ON" } else { "OFF" }
                            ),
                        }],
                        measurement: None,
                        point_report: None,
                    });
                }
                let transaction = next_transaction_id();
                let document = self
                    .workspace
                    .documents
                    .get_mut(&document_id)
                    .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
                let changeset = Arc::make_mut(&mut document.drawing).set_layer_pmode(
                    *enabled,
                    transaction,
                    "layerpmode changed",
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(Arc::new(changeset)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layerpmode.applied".into(),
                        message: format!(
                            "LAYERPMODE is now {}: layer settings {} record LAYERP snapshots \
                             (saved in the drawing as one header revision, no undo step)",
                            if *enabled { "ON" } else { "OFF" },
                            if *enabled { "will" } else { "will not" }
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            _ => Err(invalid(
                "layerpmode",
                "invalid_payload",
                "LAYERPMODE takes ON or OFF (or no argument to report the current setting)",
            )),
        }
    }

    /// `LTSCALE <value>`: write the drawing-global linetype scale.
    pub(super) fn linetype_scale(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::LinetypeScale(scale) = command.payload else {
            return Err(invalid(
                "ltscale",
                "needs_value",
                "LTSCALE needs one positive finite decimal value",
            ));
        };
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let mut candidate = drawing.as_ref().clone();
        let changeset =
            candidate.set_linetype_scale(scale, next_transaction_id(), "set linetype scale")?;
        let changed = changeset.before != changeset.after;
        // Publish the validated candidate. No history record: `cad-history` has no
        // header-variable patch kind.
        self.workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::Invariant("document disappeared while publishing".into()))?
            .drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(changeset)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.linetype_scale".into(),
                message: format!(
                    "linetype scale: {scale} ($LTSCALE){}",
                    if changed {
                        ""
                    } else {
                        " (already stored, no change)"
                    }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
