impl Application {
    /// `LAYERSTATE <option>`: bounded named layer states.
    pub(crate) fn layer_state(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        match &command.payload {
            CommandPayload::None => Err(invalid(
                "layerstate",
                "needs_option",
                "LAYERSTATE needs SAVE <name>, SAVE \"<name>\" [DESCRIPTION \"<text>\"] [MASK \
                 <mask>], UPDATE <name> [DESCRIPTION \"<text>\"] [MASK <mask>], RENAME <old> \
                 <new>, RESTORE <name>, RESTORE \"<name>\" MASK <mask>, LIST, DELETE <name>, \
                 EXPORT <name> <path.las> or IMPORT <path.las> [REPLACE]",
            )),
            CommandPayload::LayerState(LayerStateCommand::Save(name)) => {
                let name = validate_state_name(name)?;
                let attributes: BTreeMap<LayerId, LayerAttributes> = drawing
                    .layers()
                    .map(|row| (row.id, drawing.layer_attributes(row.id)))
                    .collect();
                let layer_count = attributes.len();
                let replaced = session.layer_states.save(
                    &name,
                    attributes,
                    session.active_layer,
                    session.layer_overrides.clone(),
                );
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layerstate.saved".into(),
                        message: format!(
                            "LAYERSTATE: {} named state '{name}' with {layer_count} layer(s) \
                             (saved with the drawing; {} states retained, cap {})",
                            if replaced { "replaced" } else { "saved" },
                            session.layer_states.len(),
                            session.layer_states.cap()
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandPayload::LayerState(LayerStateCommand::SaveWithMetadata {
                name,
                description,
                restore_mask,
            }) => {
                let name = validate_state_name(name)?;
                let description = validate_description(description.as_deref().unwrap_or(""))?;
                let restore_mask = (*restore_mask).unwrap_or(cad_db::LAYER_STATE_RESTORE_MASK_ALL);
                let attributes: BTreeMap<LayerId, LayerAttributes> = drawing
                    .layers()
                    .map(|row| (row.id, drawing.layer_attributes(row.id)))
                    .collect();
                let layer_count = attributes.len();
                let replaced = session.layer_states.save_with_metadata(
                    &name,
                    description.clone(),
                    restore_mask,
                    cad_db::LAYER_STATE_SPACE_MODEL,
                    attributes,
                    session.active_layer,
                    session.layer_overrides.clone(),
                );
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layerstate.saved".into(),
                        message: format!(
                            "LAYERSTATE: {} named state '{name}' with {layer_count} layer(s), \
                             description {} and restore mask {restore_mask} (saved with the \
                             drawing; {} states retained, cap {})",
                            if replaced { "replaced" } else { "saved" },
                            if description.is_empty() {
                                "empty (default, omitted)"
                            } else {
                                "stored"
                            },
                            session.layer_states.len(),
                            session.layer_states.cap()
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandPayload::LayerState(LayerStateCommand::Update {
                name,
                description,
                restore_mask,
            }) => {
                let name = validate_state_name(name)?;
                let existing = session
                    .layer_states
                    .resolve(&name)
                    .cloned()
                    .ok_or_else(|| {
                        invalid(
                            "layerstate",
                            "unknown_name",
                            format!("no named layer state is called '{name}'"),
                        )
                    })?;
                let description = match description {
                    Some(text) => validate_description(text)?,
                    None => existing.description.clone(),
                };
                let restore_mask = (*restore_mask).unwrap_or(existing.restore_mask);
                let attributes: BTreeMap<LayerId, LayerAttributes> = drawing
                    .layers()
                    .map(|row| (row.id, drawing.layer_attributes(row.id)))
                    .collect();
                let layer_count = attributes.len();
                session.layer_states.save_with_metadata(
                    &existing.name,
                    description,
                    restore_mask,
                    existing.space_raw,
                    attributes,
                    session.active_layer,
                    session.layer_overrides.clone(),
                );
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layerstate.updated".into(),
                        message: format!(
                            "LAYERSTATE: updated named state '{}' with {layer_count} layer(s) \
                             and restore mask {restore_mask} (re-appended as the newest state; \
                             saved with the drawing; the layer table and undo history were not \
                             modified)",
                            existing.name
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandPayload::LayerState(LayerStateCommand::Rename { old, new }) => {
                let outcome = session.layer_states.rename(old, new)?;
                let (code, message) = match outcome {
                    LayerStateRename::Renamed {
                        old,
                        new,
                        layer_count,
                    } => (
                        "layerstate.renamed",
                        format!(
                            "LAYERSTATE: renamed '{old}' to '{new}' ({layer_count} layer(s) and \
                             metadata kept in place; save order preserved; the store is saved \
                             with the drawing as a header write, and the layer table and undo \
                             history were not modified)"
                        ),
                    ),
                    LayerStateRename::Unchanged { name, layer_count } => (
                        "layerstate.rename_unchanged",
                        format!(
                            "LAYERSTATE: '{name}' is already the stored name ({layer_count} \
                             layer(s)); nothing was written"
                        ),
                    ),
                };
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: code.into(),
                        message,
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandPayload::LayerState(LayerStateCommand::List) => {
                let names: Vec<String> = session
                    .layer_states
                    .snapshots()
                    .map(|snapshot| snapshot.name.clone())
                    .collect();
                let (code, message) = if names.is_empty() {
                    (
                        "layerstate.list_empty",
                        "LAYERSTATE: no named layer states are saved in this drawing".to_string(),
                    )
                } else {
                    (
                        "layerstate.list",
                        format!(
                            "LAYERSTATE: {} saved state(s): {}",
                            names.len(),
                            names.join(", ")
                        ),
                    )
                };
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: code.into(),
                        message,
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandPayload::LayerState(LayerStateCommand::Delete(name)) => {
                if !session.layer_states.remove(name) {
                    return Err(invalid(
                        "layerstate",
                        "unknown_name",
                        format!("no named layer state is called '{name}'"),
                    ));
                }
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layerstate.deleted".into(),
                        message: format!("LAYERSTATE: deleted the named state '{name}'"),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            CommandPayload::LayerState(LayerStateCommand::Restore(name)) => {
                self.restore_layer_state(session, document_id, &drawing, name, None)
            }
            CommandPayload::LayerState(LayerStateCommand::RestoreWithMask {
                name,
                restore_mask,
            }) => {
                self.restore_layer_state(session, document_id, &drawing, name, Some(*restore_mask))
            }
            CommandPayload::LayerState(LayerStateCommand::Import(import)) => {
                super::state_import::import_layer_state(session, drawing.as_ref(), import)
            }
            _ => Err(invalid(
                "layerstate",
                "invalid_payload",
                "LAYERSTATE takes one typed SAVE/SAVE-with-metadata/UPDATE/RENAME/RESTORE/LIST/\
                 DELETE/EXPORT/IMPORT argument",
            )),
        }
    }

    /// Restore one named layer state with mask-aware per-property application.
    ///
    /// Only the documented restore-mask bits this build models are applied;
    /// every unchecked property keeps its current value. `xref_dependent` and
    /// the unmodelled current-viewport visibility bit are never restored. Saved
    /// rows whose layer no longer exists are skipped and reported; the saved
    /// active layer is restored independently of the mask only when it still
    /// exists and is visible after the masked merge, otherwise the current
    /// active layer is left unchanged (reported). All changed rows remain one
    /// transaction / one undo step; the active layer, restore-mask choice and
    /// temporary override set are session/store state and are not undone.
    fn restore_layer_state(
        &mut self,
        session: &mut SessionState,
        document_id: cad_domain::DocumentId,
        drawing: &std::sync::Arc<cad_db::DrawingDatabase>,
        name: &str,
        mask_override: Option<i32>,
    ) -> CadResult<CommandOutcome> {
        let snapshot = session.layer_states.resolve(name).cloned().ok_or_else(|| {
            invalid(
                "layerstate",
                "unknown_name",
                format!("no named layer state is called '{name}'"),
            )
        })?;
        let stored_mask = snapshot.restore_mask;
        let mask = mask_override.unwrap_or(stored_mask);
        let unknown_bits = mask & !cad_db::LAYER_STATE_RESTORE_MASK_ALL;
        let unmodelled_viewport = mask & cad_db::LAYER_STATE_MASK_CURRENT_VIEWPORT != 0;

        let transaction = next_transaction_id();
        let before_revision = drawing.revision();
        let mut candidate = drawing.as_ref().clone();
        let mut patches = Vec::new();
        let mut previous_attributes = BTreeMap::new();
        let mut scope = ChangeScope::default();
        let mut skipped_missing = Vec::new();
        for (layer, saved) in &snapshot.attributes {
            if drawing.layer(*layer).is_none() {
                skipped_missing.push(layer.0);
                continue;
            }
            let current = drawing.layer_attributes(*layer);
            let merged = merge_restored_layer_attributes(&current, saved, mask);
            if current != merged {
                let before = layer_row(drawing.as_ref(), *layer);
                previous_attributes.insert(*layer, current);
                let write = candidate.set_layer_attributes(
                    *layer,
                    merged,
                    transaction,
                    "restore layer state",
                )?;
                scope.merge(&write.scope);
                patches.push(cad_history::layer_patch(
                    *layer,
                    before,
                    layer_row(&candidate, *layer),
                ));
            }
        }
        let changed = patches.len();
        let active_exists = drawing.layer(snapshot.active_layer).is_some();
        let active_visible = active_exists.then(|| {
            let current = drawing.layer_attributes(snapshot.active_layer);
            match snapshot.attributes.get(&snapshot.active_layer) {
                Some(saved) => merge_restored_layer_attributes(&current, saved, mask).is_visible(),
                None => current.is_visible(),
            }
        });
        let changes = (changed > 0).then(|| {
            Arc::new(ChangeSet {
                database: candidate.id(),
                before: before_revision,
                after: candidate.revision(),
                transaction,
                reason: "restore layer state".to_string(),
                changes: Vec::new(),
                scope,
            })
        });
        if changed > 0 {
            self.publish_layer_record(
                document_id,
                candidate,
                transaction,
                "layerstate restore",
                patches,
            )?;
        }
        let active_result = if !active_exists {
            format!(
                "saved active layer {} is missing; current layer unchanged",
                snapshot.active_layer.0
            )
        } else if active_visible == Some(false) {
            format!(
                "saved active layer {} would be off or frozen; current layer unchanged",
                snapshot.active_layer.0
            )
        } else {
            session.active_layer = snapshot.active_layer;
            format!("active layer {}", snapshot.active_layer.0)
        };
        if changed > 0 || snapshot.overrides != session.layer_overrides {
            session.push_layer_previous_snapshot(previous_attributes, drawing.layer_pmode());
        }
        session.layer_overrides = snapshot.overrides.clone();
        let mask_updated = match mask_override {
            Some(_) => {
                let preserved = mask | (stored_mask & !cad_db::LAYER_STATE_RESTORE_MASK_ALL);
                session
                    .layer_states
                    .set_restore_mask(&snapshot.name, preserved)
            }
            None => false,
        };
        let mut message = format!(
            "LAYERSTATE: restored '{name}' with restore mask {mask} ({}); {changed} layer row(s) \
             changed in one transaction / one undo step; {active_result}; {} override(s) \
             replaced; {} missing saved layer row(s) skipped",
            if mask_override.is_some() {
                "supplied"
            } else {
                "stored"
            },
            snapshot.overrides.len(),
            skipped_missing.len(),
        );
        if !skipped_missing.is_empty() {
            message.push_str(&format!(" (layer ids {skipped_missing:?})"));
        }
        if unknown_bits != 0 {
            message.push_str(&format!(
                "; unknown mask bits {unknown_bits:#x} ignored and kept in the stored mask"
            ));
        }
        if unmodelled_viewport {
            message.push_str(
                "; current-viewport visibility bit ignored (no per-viewport freeze is captured)",
            );
        }
        if mask_updated {
            message.push_str("; the supplied mask was saved on the state");
        }
        message.push_str("; the active-layer/override choice is session state and is not undone");
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "layerstate.restored".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
