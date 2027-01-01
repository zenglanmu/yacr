#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// The shared create funnel: one transaction, one undo step, all-or-nothing.
    ///
    /// `insert.type_key` is the **only** variation between an ordinary creation and
    /// a typed one: `None` stamps [`class_name`] (every pre-existing caller), and
    /// `Some(key)` stamps that key instead. The override is refused for a batch —
    /// sharing one key across entities it was not meant for would mis-label them —
    /// so it can only describe a single created entity.
    ///
    /// `insert.color` is the session `COLOR` colour. `None` (ByLayer, also the
    /// default token) stages **no** display state, so the inserted rows are
    /// byte-identical to what they were before the token had a consumer. A
    /// concrete colour is staged for **every** inserted row and recorded on that
    /// row's patch, so an undo removes it with the entity and a redo re-applies it
    /// exactly like the rest of the row.
    pub(crate) fn insert_new_entities(
        &mut self,
        command: &Command,
        geometries: Vec<SemanticGeometry>,
        insert: NewEntityInsert<'_>,
    ) -> CadResult<CommandOutcome> {
        let NewEntityInsert {
            layer,
            space,
            display,
            style,
            type_key,
            construct,
            label,
        } = insert;
        if geometries.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{label} needs at least one entity to insert"
            )));
        }
        if type_key.is_some() && geometries.len() != 1 {
            return Err(CadError::InvalidInput(format!(
                "{label} can stamp an explicit type key on exactly one entity, got {}",
                geometries.len()
            )));
        }
        if construct.is_some() && geometries.len() != 1 {
            return Err(CadError::InvalidInput(format!(
                "{label} can store a construct-line record on exactly one entity, got {}",
                geometries.len()
            )));
        }
        if let Some(construct) = &construct {
            let expected = construct.type_key();
            if type_key != Some(expected) {
                return Err(CadError::InvalidInput(format!(
                    "construct_line.type_key_mismatch: {label} stores a construct record for \
                     {expected} but stamps type_key {type_key:?}"
                )));
            }
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        if drawing.layer(layer).is_none() {
            return Err(CadError::InvalidInput(format!(
                "layer {} does not exist",
                layer.0
            )));
        }
        // The new rows go one past the highest **model-space** draw order. This is
        // a single pass over the stored rows: `model_space()` allocates a `Vec` of
        // every model entity and sorts it (`O(N log N)`) only to take the maximum.
        // The filter is exactly `model_space()`'s (`SpaceId::Model`), so paper-space
        // and block-definition rows never raise the base order — this deliberately
        // stays model-space based even when the inserted row targets another space
        // (OFFSET preserves the source space).
        let base_order = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let mut entities: Vec<DbEntity> = Vec::with_capacity(geometries.len());
        for (index, geometry) in geometries.into_iter().enumerate() {
            let entity_id = drawing.allocate_entity_id();
            entities.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(entity_id.0),
                    type_key: type_key
                        .map(str::to_string)
                        .unwrap_or_else(|| class_name(&geometry).to_string()),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: entity_id,
                layer,
                space: space.clone(),
                geometry,
                draw_order: base_order + index as i64,
            });
        }

        let transaction = next_transaction_id();
        // One display state per inserted row: the captured OFFSET state applies to
        // the first (single) entity, the session current-property style
        // (COLOR/CELTYPE/CELWEIGHT) to every row, and `None` stages nothing at all.
        let display_states: Vec<Option<cad_db::EntityDisplayState>> = (0..entities.len())
            .map(|index| {
                let mut state = match (&display, &style) {
                    (Some(display), Some(style)) if index == 0 => {
                        let mut merged = display.clone();
                        merged.attributes.color = style.attributes.color;
                        merged.attributes.linetype = style.attributes.linetype.clone();
                        merged.attributes.lineweight = style.attributes.lineweight;
                        merged.attributes.transparency = style.attributes.transparency;
                        Some(merged)
                    }
                    (Some(display), _) if index == 0 => Some(display.clone()),
                    (_, Some(style)) => Some(style.clone()),
                    _ => None,
                };
                if let (0, Some(construct)) = (index, &construct) {
                    let mut with_construct = state
                        .take()
                        .unwrap_or_else(cad_db::EntityDisplayState::default);
                    with_construct.construct_line = Some(construct.clone());
                    state = Some(with_construct);
                }
                state
            })
            .collect();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction(label, transaction)?;
            for entity in &entities {
                staged.insert_entity(entity.clone())?;
            }
            // OFFSET copies the source's display state and the session `COLOR`
            // token colours the new rows; both are applied after the insert in the
            // same revision.
            for (entity, state) in entities.iter().zip(display_states.iter()) {
                if let Some(state) = state {
                    staged.update_entity_display_state(entity.id, state)?;
                }
            }
            staged.commit()?
        };
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .enumerate()
            .map(|(index, entity)| DrawingPatch {
                id: entity.id,
                before: None,
                after: Some(entity.clone()),
                before_state: None,
                // The captured display state applies only to the first (single)
                // entity; a batch records none. The session colour is recorded on
                // every row it was staged for, so a redo restores it exactly.
                after_state: display_states[index].clone(),
            })
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.to_string(),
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
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: Vec::new(),
            measurement: None,
            point_report: None,
        })
    }

    /// Record a committed candidate before publishing it as authoritative state.
    ///
    /// `record_drawing` validates before mutating history. Therefore a failure
    /// leaves both the current drawing (including its ID allocator) and history
    /// unchanged; after it succeeds, publishing the already-built candidate is
    /// infallible.
    pub(crate) fn publish_candidate(
        &mut self,
        document_id: DocumentId,
        candidate: DrawingDatabase,
        mut record: DrawingUndoRecord,
    ) -> CadResult<()> {
        // The shared database write path already rebuilt/degraded any
        // associated HATCH inside the candidate. Record the hatch patch beside
        // the command's own patches so one undo step restores both rows.
        if let Some(before) = self
            .workspace
            .documents
            .get(&document_id)
            .map(|document| document.drawing.clone())
        {
            crate::app_drawing::hatch_rebind::append_undo_patches(
                before.as_ref(),
                &candidate,
                &mut record,
            );
            // R58: the shared write path also rebuilt/degraded any associated
            // dimension; record its patch so one undo step restores both rows.
            crate::app_drawing::dimension_rebind::append_undo_patches(
                before.as_ref(),
                &candidate,
                &mut record,
            );
            fill_construct_undo_states(before.as_ref(), &candidate, &mut record.patches);
        }
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        self.history
            .entry(document_id)
            .or_default()
            .record_drawing(record)?;
        document.drawing = Arc::new(candidate);
        Ok(())
    }

    /// [`Self::publish_candidate`] for a step that also wrote linetype-table rows.
    ///
    /// The linetype row is validated and recorded **with** the record, before
    /// the candidate is published, so a refused step leaves the open document,
    /// its revision and history untouched — the same contract as the plain
    /// variant.
    pub(crate) fn publish_candidate_with_linetypes(
        &mut self,
        document_id: DocumentId,
        candidate: DrawingDatabase,
        mut record: DrawingUndoRecord,
        linetype_patches: Vec<cad_db::LinetypePatch>,
    ) -> CadResult<()> {
        if let Some(before) = self
            .workspace
            .documents
            .get(&document_id)
            .map(|document| document.drawing.clone())
        {
            crate::app_drawing::hatch_rebind::append_undo_patches(
                before.as_ref(),
                &candidate,
                &mut record,
            );
            // R58: the shared write path also rebuilt/degraded any associated
            // dimension; record its patch so one undo step restores both rows.
            crate::app_drawing::dimension_rebind::append_undo_patches(
                before.as_ref(),
                &candidate,
                &mut record,
            );
            fill_construct_undo_states(before.as_ref(), &candidate, &mut record.patches);
        }
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        self.history
            .entry(document_id)
            .or_default()
            .record_drawing_with_linetypes(record, linetype_patches)?;
        document.drawing = Arc::new(candidate);
        Ok(())
    }
}

/// Make one undo record carry the retained construct-line record of every
/// patched entity it touches.
///
/// The record lives beside the entity row, so a plain `DrawingPatch` (before/after
/// `DbEntity` + optional display state) does not see it. Any step that creates,
/// deletes or transforms an `XLINE`/`RAY` must restore it on undo/redo; this
/// helper fills the patch sides from the two databases *after* the command
/// appended its own patches, so it works for every command funnel:
///
/// * an existing `before_state`/`after_state` is made to carry that side's
///   construct record (or `None` for an ordinary entity);
/// * a side with no state gets a full captured display state (attributes +
///   visibility membership + construct record) — but only when either side of
///   the patch actually holds a construct record, so ordinary undo records stay
///   byte-identical to the pre-132 shape.
fn fill_construct_undo_states(
    before: &DrawingDatabase,
    after: &DrawingDatabase,
    patches: &mut [DrawingPatch],
) {
    for patch in patches {
        let before_construct = before.entity_construct_line(patch.id).cloned();
        let after_construct = after.entity_construct_line(patch.id).cloned();
        if let Some(state) = &mut patch.before_state {
            state.construct_line = before_construct.clone();
        }
        if let Some(state) = &mut patch.after_state {
            state.construct_line = after_construct.clone();
        }
        if before_construct.is_none() && after_construct.is_none() {
            continue;
        }
        if patch.before.is_some() && patch.before_state.is_none() {
            let mut state = before.entity_display_state(patch.id);
            state.construct_line = before_construct;
            patch.before_state = Some(state);
        }
        if patch.after.is_some() && patch.after_state.is_none() {
            let mut state = after.entity_display_state(patch.id);
            state.construct_line = after_construct;
            patch.after_state = Some(state);
        }
    }
}
