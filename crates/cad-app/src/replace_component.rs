
impl Application {
    /// `REPLACECOMPONENT <name>`: retarget every selected component `INSERT` to
    /// the named block definition.
    ///
    /// The selection must be whole model-space `INSERT` components (repeated refs
    /// are deduplicated); a sub-element, a non-`INSERT`, a non-model-space entity
    /// or an empty selection is refused by name before anything is staged. Each
    /// changed reference keeps its id, layer, space, draw-order, object metadata,
    /// transform and attribute values — only the block id changes. One
    /// transaction / one `ChangeSet` / one entity-only undo step covers every
    /// changed row; a selection whose components already use the block writes
    /// nothing.
    pub(crate) fn replace_component(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let name = match &command.payload {
            CommandPayload::ReplaceComponent(input) => input.name.trim().to_string(),
            CommandPayload::None => String::new(),
            _ => {
                return Err(CadError::InvalidInput(
                    "REPLACECOMPONENT needs a ReplaceComponent { name } payload".into(),
                ))
            }
        };
        if name.is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
            return Err(CadError::InvalidInput(
                "assembly.replace.name: the block name must be non-empty, at most 128 bytes and free of control characters"
                    .into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "assembly.replace.selection: REPLACECOMPONENT needs at least one selected component"
                    .into(),
            ));
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let resolved_id = document
            .drawing
            .block_by_name(&name)
            .ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "assembly.replace.unknown_block: no block named `{name}`"
                ))
            })?
            .id;
        let stored_name = document
            .drawing
            .block_name(resolved_id)
            .filter(|stored| !stored.trim().is_empty())
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "assembly.replace.unnamed_block: the resolved block has no name".into(),
                )
            })?
            .to_string();
        // Validate and deduplicate the selection before staging anything.
        let mut targets: Vec<EntityId> = Vec::new();
        for reference in &refs {
            if targets.contains(&reference.entity) {
                continue;
            }
            if reference.sub_element.is_some() {
                return Err(CadError::InvalidInput(
                    "assembly.replace.not_component: a component is a whole INSERT, not a face/edge sub-element"
                        .into(),
                ));
            }
            let entity = document.drawing.entity(reference.entity);
            let is_component = reference.document == command.document
                && entity.is_some_and(|entity| {
                    entity.space == SpaceId::Model
                        && matches!(entity.geometry, SemanticGeometry::Insert { .. })
                });
            if !is_component {
                return Err(CadError::InvalidInput(
                    "assembly.replace.not_component: select model-space INSERT components only"
                        .into(),
                ));
            }
            targets.push(reference.entity);
        }
        // Only references pointing at another block change; the rest are left
        // exactly as they are.
        let mut changed: Vec<(cad_db::DbEntity, cad_db::DbEntity)> = Vec::new();
        for id in &targets {
            let before = document
                .drawing
                .entity(*id)
                .cloned()
                .ok_or_else(|| CadError::Invariant(format!("component {} vanished", id.0)))?;
            let SemanticGeometry::Insert {
                block,
                transform,
                attributes,
            } = &before.geometry
            else {
                continue;
            };
            if *block == resolved_id {
                continue;
            }
            let after = cad_db::DbEntity {
                geometry: SemanticGeometry::Insert {
                    block: resolved_id,
                    transform: *transform,
                    attributes: attributes.clone(),
                },
                ..before.clone()
            };
            changed.push((before, after));
        }
        if changed.is_empty() {
            return Ok(crate::app_layout::paper_writes::unchanged_outcome(
                "assembly.replace.unchanged",
                format!("REPLACECOMPONENT: all selected components already use {stored_name}"),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = document.drawing.as_ref().clone();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("replace component", transaction)?;
            for (_, after) in &changed {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changed.len());
        let mut objects = Vec::with_capacity(changed.len());
        for (before, after) in &changed {
            patches.push(drawing_patch(
                after.id,
                Some(before.clone()),
                Some(after.clone()),
            ));
            objects.push(ObjectId(after.id.0));
        }
        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "replace component", patches),
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "assembly.replace.applied".into(),
                message: format!(
                    "REPLACECOMPONENT retargeted {} component(s) to block `{stored_name}`",
                    changed.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
