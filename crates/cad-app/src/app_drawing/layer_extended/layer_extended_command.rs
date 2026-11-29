#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Dispatch the 2026-11-07 layer batch.
    pub(crate) fn layer_extended_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match command.id {
            CommandId::LayMCh => self.laymch(session, command),
            CommandId::LayMrg => self.laymrg(session, command),
            CommandId::LayDel => self.laydel(session, command),
            CommandId::LayerState => self.layer_state(session, command),
            CommandId::LayerPmode => self.layer_pmode(session, command),
            CommandId::SetLinetypeScale => self.linetype_scale(command),
            CommandId::LayWalk => self.laywalk(session, command),
            _ => Err(CadError::InvalidInput(
                "not a layer batch command".to_string(),
            )),
        }
    }

    /// `LAYMCH` / `-LAYMCH`: move the selection to the first pick's layer.
    ///
    /// The destination is the **first** selected entity's stored layer; every
    /// other selected **top-level drawing-space** entity (model space or any
    /// paper-space layout, including a top-level `INSERT`) is moved there in one
    /// transaction / one undo step. An empty selection is refused
    /// (`laymch.selection`), a selection
    /// of one is refused (`laymch.single_selection`, there is nothing to move), and
    /// a payload, a foreign/instance/sub-element ref, or a block-definition member
    /// (`laymch.block_space`) is refused before any write. A destination the
    /// database refuses (locked layer) keeps the whole command refused by the
    /// database's own entity-write rule.
    fn laymch(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        ensure_no_payload(command, "laymch", "LAYMCH")?;
        let references = selection_snapshot(session, "laymch", "LAYMCH")?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        if references.len() < 2 {
            return Err(invalid(
                "laymch",
                "single_selection",
                "LAYMCH needs at least two selected objects: the first pick names the destination \
                 layer and the rest are moved onto it",
            ));
        }
        for reference in &references {
            ensure_drawing_space_addressable(drawing.as_ref(), command, reference, "laymch")?;
        }

        let destination = drawing
            .entity(references[0].entity)
            .expect("preflight verified the entity resolves")
            .layer;
        let layer_name = drawing
            .layer(destination)
            .map(|row| row.name.clone())
            .ok_or_else(|| {
                invalid(
                    "laymch",
                    "destination_layer_missing",
                    format!(
                        "the first selected entity's layer ({}) does not exist in this drawing",
                        destination.0
                    ),
                )
            })?;

        let mut changed_before: Vec<DbEntity> = Vec::new();
        for reference in &references[1..] {
            let entity = drawing
                .entity(reference.entity)
                .expect("preflight verified the entity resolves");
            if entity.layer != destination {
                changed_before.push(entity.clone());
            }
        }
        if changed_before.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "laymch.unchanged".into(),
                    message: format!(
                        "LAYMCH: every selected entity is already on layer '{layer_name}'"
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("laymch", transaction)?;
            for before in &changed_before {
                let mut after = before.clone();
                after.layer = destination;
                staged.update_entity(after)?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changed_before.len());
        let mut objects = Vec::with_capacity(changed_before.len());
        for before in changed_before {
            let id = before.id;
            let after = candidate
                .entity(id)
                .cloned()
                .ok_or_else(|| CadError::Invariant("LAYMCH: edited entity vanished".into()))?;
            patches.push(drawing_patch(id, Some(before), Some(after)));
            objects.push(ObjectId(id.0));
        }
        let count = patches.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "laymch".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "laymch.applied".into(),
                message: format!(
                    "LAYMCH: moved {count} entities onto the layer of the first selected object \
                     ('{layer_name}')"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `LAYMRG` / `-LAYMRG`: merge the selection's layers into the **active** layer.
    ///
    /// Declared deviation: AutoCAD asks for a source and a target layer; this build
    /// has no in-command prompts, so the sources are the distinct layers of the
    /// current selection and the target is the session's active layer. Every
    /// entity on a source layer (model space, paper space or block member) is
    /// rewritten to the active layer in one transaction / one undo step; each
    /// source layer is then deleted from the layer table in the same transaction
    /// and the same undo record (entity patches + one layer patch per source row).
    /// Every paper viewport override keyed by a source layer is pruned there too
    /// (one layout patch per pruned layout), so no override outlives its layer.
    /// Sources
    /// equal to the active layer (`laymrg.source_is_active`) and the default layer
    /// `0` (`laymrg.default_layer`) are refused because the layer table cannot
    /// represent either merge. Empty selection is `laymrg.selection`.
    fn laymrg(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        ensure_no_payload(command, "laymrg", "LAYMRG")?;
        let references = selection_snapshot(session, "laymrg", "LAYMRG")?;
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let sources = selected_distinct_layers(drawing.as_ref(), command, &references, "laymrg")?;

        let active_layer = session.active_layer;
        let active_name = drawing
            .layer(active_layer)
            .map(|row| row.name.clone())
            .ok_or_else(|| {
                invalid(
                    "laymrg",
                    "active_layer_missing",
                    format!(
                        "the session's current layer ({}) does not exist in this drawing",
                        active_layer.0
                    ),
                )
            })?;
        if sources.contains(&active_layer) {
            return Err(invalid(
                "laymrg",
                "source_is_active",
                format!(
                    "layer '{active_name}' is both the target (current) layer and a source; switch \
                     the current layer first"
                ),
            ));
        }
        for source in &sources {
            let row = drawing.layer(*source).ok_or_else(|| {
                invalid(
                    "laymrg",
                    "unknown_layer",
                    format!("layer {} does not exist in this drawing", source.0),
                )
            })?;
            if row.name == DEFAULT_LAYER_NAME {
                return Err(invalid(
                    "laymrg",
                    "default_layer",
                    format!(
                        "layer '{}' is the drawing's default layer and cannot be a merge source",
                        DEFAULT_LAYER_NAME
                    ),
                ));
            }
        }

        let changed_before: Vec<DbEntity> = drawing
            .entities()
            .filter(|entity| sources.contains(&entity.layer))
            .cloned()
            .collect();

        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("laymrg", transaction)?;
            for before in &changed_before {
                let mut after = before.clone();
                after.layer = active_layer;
                staged.update_entity(after)?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changed_before.len());
        let mut objects = Vec::with_capacity(changed_before.len());
        for before in changed_before {
            let id = before.id;
            let after = candidate
                .entity(id)
                .cloned()
                .ok_or_else(|| CadError::Invariant("LAYMRG: edited entity vanished".into()))?;
            patches.push(drawing_patch(id, Some(before), Some(after)));
            objects.push(ObjectId(id.0));
        }
        let entity_count = patches.len();
        let before_revision = drawing.revision();
        let layout_patches = prune_views(drawing.as_ref(), &mut candidate, &sources, transaction)?;
        // Each source row is recorded as a layer patch in the same undo step, so
        // undo restores the row before the entity rows are put back onto it.
        let mut layer_patches = Vec::with_capacity(sources.len());
        for source in &sources {
            let before = layer_row(drawing.as_ref(), *source);
            candidate.delete_layer(*source, transaction, "merge layer")?;
            layer_patches.push(cad_history::layer_patch(*source, before, None));
        }
        let after_revision = candidate.revision();
        for source in &sources {
            session.layer_overrides.remove(*source);
        }
        // The published change set spans the entity write, the viewport prune and
        // the layer deletes; none of those tables is an entity change, so the
        // dirty scope must be unioned explicitly.
        let mut scope: ChangeScope = change_set.scope.clone();
        scope.table(TableKind::Layers);
        if !layout_patches.is_empty() {
            scope.table(TableKind::Layouts);
        }
        let combined = ChangeSet {
            database: candidate.id(),
            before: before_revision,
            after: after_revision,
            transaction,
            reason: "laymrg".to_string(),
            changes: change_set.changes.clone(),
            scope,
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "laymrg".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches,
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(combined)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "laymrg.applied".into(),
                message: format!(
                    "LAYMRG: merged {entity_count} entities from {} source layer(s) into the \
                     current layer '{active_name}'; the source rows were deleted (one \
                     transaction / one undo step)",
                    sources.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
