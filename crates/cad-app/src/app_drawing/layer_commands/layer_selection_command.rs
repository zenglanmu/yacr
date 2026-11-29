#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Dispatch a layer **selection** command.
    pub(crate) fn layer_selection_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match command.id {
            CommandId::LayCur => self.laycur(session, command),
            CommandId::LayMCur => self.laymcur(session, command),
            CommandId::LayFrz => self.layfrz(session, command),
            CommandId::LayThw => self.laythw(session, command),
            CommandId::LayLck => self.laylck(session, command),
            CommandId::LayUlk => self.layulk(session, command),
            CommandId::SetByLayer => self.setbylayer(session, command),
            _ => Err(CadError::InvalidInput(
                "not a layer selection command".to_string(),
            )),
        }
    }

    /// `LAYFRZ`: freeze every distinct layer in the selection except the current
    /// one. Freezing the current layer is never a partial operation: the whole
    /// command is refused (`layfrz.current_layer`) in both scopes.
    ///
    /// The scope comes from the payload: bare `LAYFRZ` writes the drawing-level
    /// `frozen` flag on each distinct layer row, and the Viewports form
    /// ([`SelectionToolPayload::LayFrzViewports`]) writes the per-viewport
    /// overrides of the active paper layout instead (see `viewport_freeze`).
    fn layfrz(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let viewports = layfrz_viewport_scope(command)?;
        let references = selection_snapshot_across_spaces(session, "layfrz", "LAYFRZ")?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let layers = selected_distinct_layers_across_spaces(
            drawing.as_ref(),
            command,
            &references,
            "layfrz",
        )?;

        // AutoCAD cannot freeze the current layer *at drawing level*. This build
        // refuses the whole command rather than freezing the other layers and
        // skipping it, so an all-or-nothing selection keeps its meaning. The
        // Viewports form has its own, AutoCAD-consistent rule (the current layer
        // may be frozen in other viewports but never in the current one): see
        // `freeze_layers_in_viewports`.
        if viewports.is_none() && layers.contains(&session.active_layer) {
            let name = drawing
                .layer(session.active_layer)
                .map(|row| row.name.as_str())
                .unwrap_or("<unknown>");
            return Err(invalid(
                "layfrz",
                "current_layer",
                format!(
                    "layer '{name}' is the current layer and cannot be frozen at drawing level; \
                     switch the current layer first, or use the Viewports form to freeze it in \
                     other viewports"
                ),
            ));
        }
        for layer in &layers {
            if drawing.layer(*layer).is_none() {
                return Err(invalid(
                    "layfrz",
                    "unknown_layer",
                    format!("layer {} does not exist in this drawing", layer.0),
                ));
            }
        }

        if let Some(indices) = viewports {
            return self.freeze_layers_in_viewports(session, command, &layers, &indices);
        }

        let (changes, count) =
            self.write_layer_flags(session, document_id, &layers, "layfrz", |attributes| {
                if attributes.frozen {
                    false
                } else {
                    // `frozen_in_new_viewport` is a separate flag; it stays.
                    attributes.frozen = true;
                    true
                }
            })?;
        if count == 0 {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "layfrz.unchanged".into(),
                    message: "LAYFRZ: every selected layer is already frozen".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "layfrz.applied".into(),
                message: format!(
                    "LAYFRZ: froze {count} layer(s) at drawing level, so every viewport hides \
                     them (one transaction / one undo step; per-viewport freeze is the Viewports \
                     form)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `LAYTHW`: thaw every frozen layer, in the layer table **and** in every
    /// viewport of every layout.
    fn laythw(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            let message =
                "LAYTHW takes no payload; it thaws every frozen layer and reads no selection";
            return Err(invalid("laythw", "payload", message));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layers: Vec<LayerId> = drawing.layers().map(|layer| layer.id).collect();
        // AutoCAD thaws every layer in *all* viewports, so each layout's frozen
        // viewport overrides are cleared with the layer table. Only `true`
        // (frozen) entries go: an explicit `false` override is not frozen.
        let mut overrides = 0;
        let thawed: Vec<(LayoutId, Vec<cad_db::PaperViewport>)> = drawing
            .layouts()
            .filter_map(|layout| {
                let mut viewports = layout.viewports.clone();
                let mut changed = false;
                for viewport in &mut viewports {
                    let known = viewport.layer_overrides.len();
                    viewport.layer_overrides.retain(|_, frozen| !*frozen);
                    overrides += known - viewport.layer_overrides.len();
                    changed |= viewport.layer_overrides.len() != known;
                }
                changed.then_some((layout.id, viewports))
            })
            .collect();
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let mut layer_patches = Vec::new();
        // The `LAYERP` half: the pre-change attributes of the rows that were
        // actually frozen at drawing level. Per-viewport VP-freeze is layout
        // state, not a layer-table attribute, so it is not in this snapshot.
        let mut previous_attributes: BTreeMap<LayerId, LayerAttributes> = BTreeMap::new();
        // The published change set spans the layer **and** layout writes; its
        // dirty scope must union both (neither is an entity change).
        let mut scope = ChangeScope::default();
        for id in &layers {
            let before_row = layer_row(&drawing, *id);
            let mut attributes = candidate.layer_attributes(*id);
            if !attributes.frozen {
                continue;
            }
            previous_attributes.insert(*id, attributes.clone());
            attributes.frozen = false;
            // `frozen_in_new_viewport` is not a viewport model; it stays.
            let write = candidate.set_layer_attributes(*id, attributes, transaction, "laythw")?;
            scope.merge(&write.scope);
            if let Some(before_row) = before_row {
                let after = layer_row(&candidate, *id);
                layer_patches.push(cad_history::layer_patch(*id, Some(before_row), after));
            }
        }
        let mut layout_patches = Vec::with_capacity(thawed.len());
        for (layout, viewports) in thawed {
            let before_row = layout_row(&drawing, layout);
            let write = candidate.set_layout_viewports(layout, viewports, transaction, "laythw")?;
            scope.merge(&write.scope);
            let after = layout_row(&candidate, layout);
            layout_patches.push(cad_history::layout_patch(layout, before_row, after));
        }
        if layer_patches.is_empty() && layout_patches.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "laythw.unchanged".into(),
                    message: "LAYTHW: nothing is frozen in the layer table or a viewport".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let (changed_layers, changed_layouts) = (layer_patches.len(), layout_patches.len());
        let changes = ChangeSet {
            database: candidate.id(),
            before: drawing.revision(),
            after: candidate.revision(),
            transaction,
            reason: "laythw".to_string(),
            changes: Vec::new(),
            scope,
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "laythw".to_string(),
                patches: Vec::new(),
                block_patches: Vec::new(),
                layer_patches,
                layout_patches,
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        session.push_layer_previous_snapshot(previous_attributes, drawing.layer_pmode());
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(changes)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "laythw.applied".into(),
                message: format!(
                    "LAYTHW: thawed {changed_layers} layer(s) at drawing level and cleared \
                     {overrides} frozen viewport override(s) in {changed_layouts} layout(s): no \
                     layer stays frozen in any viewport (one transaction / one undo step; \
                     `frozen_in_new_viewport` is left untouched)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `LAYLCK` / `LAYULK`: set the `locked` flag on every distinct selected
    /// layer (the current layer included). A layer is named through any drawing
    /// space — model space, a paper-space layout, a block definition or a nested
    /// pick (`layer_named_by`) — because only the layer row is written.
    fn set_selected_layers_locked(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        prefix: &str,
        label: &str,
        locked: bool,
    ) -> CadResult<CommandOutcome> {
        ensure_no_payload(command, prefix, label)?;
        let references = selection_snapshot_across_spaces(session, prefix, label)?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let layers =
            selected_distinct_layers_across_spaces(drawing.as_ref(), command, &references, prefix)?;
        for layer in &layers {
            if drawing.layer(*layer).is_none() {
                return Err(invalid(
                    prefix,
                    "unknown_layer",
                    format!("layer {} does not exist in this drawing", layer.0),
                ));
            }
        }

        let (changes, count) =
            self.write_layer_flags(session, document_id, &layers, prefix, |attributes| {
                if attributes.locked == locked {
                    false
                } else {
                    attributes.locked = locked;
                    true
                }
            })?;
        if count == 0 {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: format!("{prefix}.unchanged"),
                    message: format!(
                        "{label}: every selected layer is already {}",
                        if locked { "locked" } else { "unlocked" }
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let action = if locked { "locked" } else { "unlocked" };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics: vec![Diagnostic {
                object: None,
                code: format!("{prefix}.applied"),
                message: format!(
                    "{label}: {action} {count} layer(s) (one transaction / one undo step)"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `LAYLCK`: lock every distinct selected layer.
    fn laylck(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.set_selected_layers_locked(session, command, "laylck", "LAYLCK", true)
    }

    /// `LAYULK`: unlock every distinct selected layer.
    fn layulk(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.set_selected_layers_locked(session, command, "layulk", "LAYULK", false)
    }
}
