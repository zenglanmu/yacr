#![allow(unused_imports, unused_macros)]
use super::*;

/// One deleted row plus the display state the delete pruned (the `OOPS` snapshot
/// entry shape).
pub(crate) type DeletedEntityState = (DbEntity, cad_db::EntityDisplayState);
/// The `delete_entity_refs_with_state` result: the change set, the diagnostics
/// and the deleted rows (with display state) captured for `OOPS`.
pub(crate) type DeleteWithStateResult = (
    Option<Arc<ChangeSet>>,
    Vec<Diagnostic>,
    Vec<DeletedEntityState>,
);
impl Application {
    /// Translate every selected entity by `delta` in one transaction.
    ///
    /// Duplicate entity ids are collapsed (two sub-elements of one entity move
    /// the entity once) and sub-element/instance refs carry an explicit
    /// diagnostic that the whole entity was moved. The INSERT case composes the
    /// translation into the insert's own transform so every referenced instance
    /// moves, matching [`DrawingTransaction::transform_entity`].
    pub(crate) fn move_entities(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        let CommandPayload::Move { refs, delta } = &command.payload else {
            return Err(CadError::InvalidInput(
                "MoveEntities needs a Move { refs, delta } payload".into(),
            ));
        };
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "MoveEntities needs at least one selected reference".into(),
            ));
        }
        if !is_finite_point(*delta) {
            return Err(CadError::InvalidInput(
                "MoveEntities delta must be finite".into(),
            ));
        }
        // P-MESH-2: a MOVE whose refs are mesh face sub-elements moves the face
        // region (and adds side walls) instead of the whole row. `None` keeps the
        // ordinary whole-entity path below.
        if let Some(outcome) = self.move_mesh_faces(command)? {
            return Ok(outcome);
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        // Collapse to unique entities, keeping first-seen order, and capture the
        // before state. Reading is done before the transaction opens so a missing
        // entity is refused before any write.
        let mut seen: Vec<EntityId> = Vec::new();
        let mut before_states: Vec<DbEntity> = Vec::new();
        let mut diagnostics = Vec::new();
        for reference in refs {
            if reference.document != document_id {
                return Err(CadError::InvalidInput(
                    "MoveEntities reference belongs to another document".into(),
                ));
            }
            if seen.contains(&reference.entity) {
                continue;
            }
            seen.push(reference.entity);
            let before = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                CadError::InvalidInput(format!("entity {} does not exist", reference.entity.0))
            })?;
            if reference.sub_element.is_some() {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: "drawing.move.sub_element".into(),
                    message: format!(
                        "子图元 {} 按整实体移动（子图元级编辑未支持）",
                        reference.entity.0
                    ),
                });
            }
            if !reference.instance.0.is_empty() {
                diagnostics.push(Diagnostic {
                    object: Some(ObjectId(reference.entity.0)),
                    code: "drawing.move.instance".into(),
                    message: format!(
                        "实例路径引用的实体 {} 移动其块定义，影响所有实例",
                        reference.entity.0
                    ),
                });
            }
            before_states.push(before);
        }

        let translation = Transform3::translation(*delta);
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("move entities", transaction)?;
            for before in &before_states {
                // Stage through the documented transform entry point so the
                // database owns geometry replacement (including INSERT
                // transform composition).
                staged.transform_entity(before.id, &translation)?;
            }
            staged.commit()?
        };

        // Read each committed entity back so the undo patch's `after` is the
        // exact stored value for every geometry kind, not a re-derivation.
        let patches: Vec<DrawingPatch> = before_states
            .into_iter()
            .map(|before| {
                let after = drawing.entity(before.id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!(
                        "moved entity {} vanished after commit",
                        before.id.0
                    ))
                })?;
                Ok(drawing_patch(before.id, Some(before), Some(after)))
            })
            .collect::<CadResult<Vec<_>>>()?;
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(change_set.transaction, "move entities", patches),
        )?;

        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// Delete every entity in the current selection in one transaction.
    ///
    /// The selection is the session's; an empty selection is an explicit refusal
    /// that changes nothing. Duplicate refs to one entity are collapsed (one
    /// delete), every selected entity must exist before any write, and the whole
    /// erase is one undo step.
    pub(crate) fn erase_entities(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "EraseEntities takes no payload".into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "ERASE needs a non-empty selection".into(),
            ));
        }
        // P-MESH: a selection that resolves to mesh faces edits those faces
        // instead of deleting the row. A whole-object ref is left to the delete
        // path below, including the historical whole-entity fallback for a
        // non-mesh sub-element.
        let erases_mesh_faces =
            self.workspace
                .documents
                .get(&command.document)
                .is_some_and(|document| {
                    refs.iter().any(|reference| {
                        reference.sub_element.is_some()
                            && document
                                .drawing
                                .entity(reference.entity)
                                .is_some_and(|entity| {
                                    crate::app_drawing::mesh_edit::mesh_geometry(entity).is_some()
                                })
                    })
                });
        if erases_mesh_faces {
            return self.erase_mesh_sub_elements(session, command);
        }
        let (changes, diagnostics, states) =
            self.delete_entity_refs_with_state(command.document, &refs, "ERASE")?;
        // OOPS state is recorded **only after** the delete transaction committed
        // (the helper returned successfully) and only by ERASE — the two cut
        // commands use `delete_entity_refs`, which discards this state.
        session.set_last_erase(Some(crate::session_state::EraseSnapshot {
            document: command.document,
            entries: states
                .into_iter()
                .map(|(entity, display)| crate::session_state::EraseEntry { entity, display })
                .collect(),
            restored: Vec::new(),
        }));
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// Delete exactly `refs` in one transaction and one undo step.
    ///
    /// This is the **single** delete body: ERASE passes the session selection,
    /// `CUTCLIP` passes the same snapshot it captured, and `CUTBASE` passes the
    /// payload refs (which need not match the session selection any more). Every
    /// ref is validated **before** the transaction opens — a foreign-document ref,
    /// an entity id that does not exist, or an empty list refuses the whole batch
    /// and writes nothing — and the batch is committed once, so a cut can never
    /// leave a partially deleted selection.
    ///
    /// Sub-element/instance refs are accepted as whole-entity deletes with a
    /// diagnostic (`drawing.erase.sub_element` / `drawing.erase.instance`), exactly
    /// like MOVE/COPY report their whole-entity fallback. The display state pruned
    /// by the delete is captured and recorded on the undo patch, so undo restores
    /// the render attributes and dynamic-visibility membership.
    pub(crate) fn delete_entity_refs(
        &mut self,
        document_id: DocumentId,
        refs: &[SelectionRef],
        operation: &str,
    ) -> CadResult<(Option<Arc<ChangeSet>>, Vec<Diagnostic>)> {
        let (changes, diagnostics, _) =
            self.delete_entity_refs_with_state(document_id, refs, operation)?;
        Ok((changes, diagnostics))
    }

    /// The single delete body, additionally returning the exact deleted rows and
    /// their display state so ERASE can record its `OOPS` snapshot.
    pub(crate) fn delete_entity_refs_with_state(
        &mut self,
        document_id: DocumentId,
        refs: &[SelectionRef],
        operation: &str,
    ) -> CadResult<DeleteWithStateResult> {
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        // The shared resolution collapses duplicates, refuses any unaddressable
        // ref and refuses an empty batch — all before a write.
        let (before_states, diagnostics) = Self::resolve_selection(
            drawing,
            document_id,
            refs,
            "erase",
            operation,
            "删除",
            false,
        )?;
        // Capture the display state the delete will prune, so undo restores it.
        let display_states: Vec<_> = before_states
            .iter()
            .map(|before| drawing.entity_display_state(before.id))
            .collect();

        let transaction = next_transaction_id();
        // Deleting an `AcDbViewport` frame also removes the viewport row(s) that
        // own it, in the same revision and undo step: the frame and its row are
        // one lifecycle unit, and a surviving row would point at a missing
        // entity (refused by `viewport.frame_missing`). Other entity deletes keep
        // the original transaction path.
        let deleted_ids: std::collections::BTreeSet<EntityId> =
            before_states.iter().map(|entity| entity.id).collect();
        let mut layout_changes: Vec<(LayoutId, Option<cad_db::LayoutRow>)> = Vec::new();
        let mut layout_patches: Vec<cad_db::LayoutPatch> = Vec::new();
        for layout in drawing.layouts() {
            let layout_id = layout.id;
            if !layout.viewports.iter().any(|viewport| {
                viewport
                    .frame
                    .is_some_and(|frame| deleted_ids.contains(&frame))
            }) {
                continue;
            }
            let mut before_layout = layout.clone();
            before_layout.viewports.retain(|viewport| {
                !viewport
                    .frame
                    .is_some_and(|frame| deleted_ids.contains(&frame))
            });
            let before_row = cad_db::LayoutRow {
                layout: layout.clone(),
                plot: drawing.plot_settings(layout_id).cloned(),
            };
            let after_row = cad_db::LayoutRow {
                layout: before_layout,
                plot: drawing.plot_settings(layout_id).cloned(),
            };
            layout_patches.push(cad_history::layout_patch(
                layout_id,
                Some(before_row),
                Some(after_row.clone()),
            ));
            layout_changes.push((layout_id, Some(after_row)));
        }
        let change_set = if layout_changes.is_empty() {
            let mut staged = drawing.begin_drawing_transaction("erase entities", transaction)?;
            for before in &before_states {
                staged.delete_entity(before.id)?;
            }
            staged.commit()?
        } else {
            let entity_changes: Vec<(EntityId, Option<DbEntity>)> = before_states
                .iter()
                .map(|before| (before.id, None))
                .collect();
            drawing.apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "erase entities",
                transaction,
                &[],
                entity_changes,
                &[],
                &[],
                &layout_changes,
            )?
        };
        let deleted: Vec<DeletedEntityState> = before_states
            .iter()
            .cloned()
            .zip(display_states.iter().cloned())
            .collect();
        let patches: Vec<DrawingPatch> = before_states
            .into_iter()
            .zip(display_states)
            .map(|(before, state)| drawing_patch_deleted(before.id, before, state))
            .collect();
        let mut record =
            DrawingUndoRecord::entity_only(change_set.transaction, "erase entities", patches);
        record.layout_patches = layout_patches;
        self.publish_candidate(document_id, candidate, record)?;

        Ok((Some(Arc::new(change_set)), diagnostics, deleted))
    }

    /// Reconcile the session selection with the authoritative document after an
    /// edit: drop exactly the refs whose entity no longer exists.
    ///
    /// An edit can remove entities (ERASE, a TRIM that deletes the whole target,
    /// CUT, and undo/redo of a deleting edit). A session selection that still
    /// holds a removed entity is a dangling reference: the status projection
    /// reports it as an `unresolved` row and the render overlay surfaces a
    /// `highlight.unresolved` "… is not present in the document" error that the
    /// user cannot act on. This is the **single** reconciliation point, run after
    /// a successful edit command; it is session state only (no database write,
    /// no history entry, no ChangeSet), so an edit's one transaction and one undo
    /// step are untouched.
    ///
    /// The rule is **drop only the removed refs, keep the rest**: a ref survives
    /// iff it belongs to the open document (`reference.document ==
    /// session.document`) **and** `DrawingDatabase::entity(ref.entity)` still
    /// resolves (which covers model space, paper space and block children).
    /// Sub-element/instance refs whose owning entity survives are kept. When
    /// there is no open document there is nothing to reconcile against, so the
    /// selection is left untouched (never cleared behind the user's back).
    ///
    /// Keying on `(document, entity)` rather than `entity` alone closes a latent
    /// wrong-retention: an entity-only prune would keep a **foreign-document**
    /// ref whenever its id merely coincided with an entity of the open drawing,
    /// attributing it here as though it belonged. The session selection is
    /// single-document (rebuilt per document, and `SelectionSet` dedups without
    /// the document), so no legitimate flow places a foreign-document ref in it;
    /// this only ever drops a ref that was already wrong. Behaviour change: such
    /// a foreign ref is now dropped instead of silently retained.
    ///
    /// Replacement-ids decision: none of the edit commands replace an existing
    /// entity with a new id — MOVE/ROTATE/SCALE and a keeping TRIM mutate the
    /// same entity in place, while COPY/MIRROR/OFFSET/PASTE insert *new* entities
    /// (`objects` in the outcome) and leave the sources intact. So the selection
    /// is never redirected onto a copy; it keeps the original refs, which still
    /// resolve. Following this project's honest convention, a ref that stops
    /// resolving is dropped rather than silently retargeted onto a fresh id.
    pub(crate) fn reconcile_selection(&self, session: &mut SessionState) {
        let Some(document) = self.workspace.documents.get(&session.document) else {
            return;
        };
        let drawing = &document.drawing;
        session.selection.retain(|reference| {
            reference.document == session.document && drawing.entity(reference.entity).is_some()
        });
        // A 2D relation naming a deleted LINE would be persisted as an orphan row
        // and make the archive refuse to reopen (`constraint.orphan`). The
        // relation belongs to its geometry, so it is dropped here with the same
        // reconciliation that drops the selection ref. Session state only: no
        // database write and no undo step. Undo/redo of a deleting edit restores
        // the geometry but not the relation (the relation list is not part of the
        // drawing undo record); that limitation is documented, not faked.
        session.constraint_relations.retain(|relation| {
            relation
                .entities
                .iter()
                .all(|id| drawing.entity(*id).is_some())
        });
        crate::assembly::retain_valid_mates(&mut session.assembly_mates, drawing);
    }
}
