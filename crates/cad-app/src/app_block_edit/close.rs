//! `BCLOSE SAVE|DISCARD`: close the block-definition edit.
//!
//! `SAVE` writes the working set back into the block definition through the
//! single combined block/entity write path as **one** transaction / one undo
//! step: updated members, removed members, adopted model-space entities moved
//! into the block, the working copies deleted and the block row replaced (member
//! list plus pruned dynamic-visibility descriptor). `DISCARD` deletes the
//! working copies (one transaction when there is anything to delete) and leaves
//! the definition untouched.

use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_refedit::{
    capture_before, expected_block_members, patches_after, planned_member_draw_orders,
};
use cad_db::{BlockDefinition, BlockPatch, BlockRow, DbEntity, EntityDisplayState};
use cad_history::DrawingUndoRecord;
use std::collections::{BTreeMap, BTreeSet};

impl Application {
    /// `BCLOSE SAVE|DISCARD`.
    pub(super) fn bclose(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let option = match &command.payload {
            CommandPayload::BClose(option) => *option,
            CommandPayload::None => {
                return Err(invalid(
                    "bclose",
                    "needs_option",
                    "BCLOSE needs SAVE or DISCARD",
                ))
            }
            _ => {
                return Err(invalid(
                    "bclose",
                    "invalid_option",
                    "BCLOSE takes SAVE or DISCARD; no other payload is accepted",
                ))
            }
        };
        match option {
            BCloseOption::Save => self.bclose_save(session, command),
            BCloseOption::Discard => self.bclose_discard(session, command),
        }
    }

    /// `BCLOSE SAVE`: replace the block definition's working set with the
    /// model-space working copies and the entities created during the session.
    fn bclose_save(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let active =
            session.block_edit.active().cloned().ok_or_else(|| {
                invalid("bclose", "no_session", "no active block-definition edit")
            })?;
        let document_id = command.document;
        if active.document != document_id {
            return Err(invalid(
                "bclose",
                "no_session",
                "the active block-definition edit belongs to another document",
            ));
        }
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("bclose", "no_session", "document not open"))?
            .drawing
            .as_ref()
            .clone();
        let current_definition = candidate.block(active.block).cloned().ok_or_else(|| {
            invalid(
                "bclose",
                "block_missing",
                format!("block {} is not in the database", active.block.0),
            )
        })?;
        let current_metadata = candidate.block_metadata(active.block).cloned();
        if current_definition != active.definition || current_metadata != active.metadata {
            return Err(invalid(
                "bclose",
                "block_changed",
                format!(
                    "block {} was redefined while the block editor was open; nothing was written \
                     (close with BCLOSE DISCARD to keep the current definition)",
                    active.block.0
                ),
            ));
        }
        let old_row = BlockRow {
            definition: current_definition,
            metadata: current_metadata,
        };

        // Resolve the member groups before any row is built: a written member
        // has a surviving working copy, a removed member's copy is gone (the
        // user deleted it), and an adopted entity is a model-space id that did
        // not exist when the editor opened.
        let mut written: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        for (&clone_id, &original) in &active.clone_of {
            let Some(clone) = candidate.entity(clone_id).cloned() else {
                continue;
            };
            if clone.space != SpaceId::Model {
                return Err(invalid(
                    "bclose",
                    "clone_failed",
                    format!(
                        "working copy {} of block {} is no longer in model space; close with \
                         BCLOSE DISCARD or move it back",
                        clone_id.0, active.block.0
                    ),
                ));
            }
            let original_row = candidate.entity(original).ok_or_else(|| {
                invalid(
                    "bclose",
                    "clone_failed",
                    format!(
                        "block member {} of block {} is no longer in the database",
                        original.0, active.block.0
                    ),
                )
            })?;
            if original_row.space != SpaceId::Block(active.block) {
                return Err(invalid(
                    "bclose",
                    "clone_failed",
                    format!(
                        "block member {} of block {} is no longer a member entity",
                        original.0, active.block.0
                    ),
                ));
            }
            written.insert(original, clone_id);
        }
        let mut removed: BTreeSet<EntityId> = BTreeSet::new();
        for &original in active.clone_of.values() {
            if written.contains_key(&original) {
                continue;
            }
            let Some(original_row) = candidate.entity(original) else {
                continue;
            };
            // A member whose working copy the user deleted leaves the block on
            // save; it must still be a member row of this block. Deleting a row
            // some other command moved into another block would corrupt that
            // definition.
            if original_row.space != SpaceId::Block(active.block) {
                return Err(invalid(
                    "bclose",
                    "clone_failed",
                    format!(
                        "block member {} of block {} is no longer a member entity",
                        original.0, active.block.0
                    ),
                ));
            }
            removed.insert(original);
        }
        let added: Vec<EntityId> = candidate
            .entities()
            .filter(|entity| {
                entity.space == SpaceId::Model
                    && entity.id.0 >= active.next_entity_id.0
                    && !active.clone_of.contains_key(&entity.id)
            })
            .map(|entity| entity.id)
            .collect();
        // An adopted entity that references the edited block would make the
        // block contain itself. Refuse by name before any write.
        for &id in &added {
            let entity = candidate.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block edit: adopted entity {} vanished before the save",
                    id.0
                ))
            })?;
            if let SemanticGeometry::Insert {
                block: referenced, ..
            } = &entity.geometry
            {
                if *referenced == active.block {
                    return Err(invalid(
                        "bclose",
                        "self_reference",
                        format!(
                            "entity {} is a reference to block {} itself; a block cannot \
                             contain an instance of itself",
                            id.0, active.block.0
                        ),
                    ));
                }
            }
        }
        let draw_orders = planned_member_draw_orders(
            "bclose",
            &candidate,
            active.block,
            &written,
            &removed,
            &added,
        )?;

        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut display: Vec<(EntityId, EntityDisplayState)> = Vec::new();

        // 1. Surviving working copies: the member takes the copy's geometry
        //    (the copy is already in block coordinates), layer and planned draw
        //    order. A changed render attribute set is written back while the
        //    member's block/visibility membership stays the block's.
        for (&original, &clone_id) in &written {
            let clone = candidate.entity(clone_id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block edit: working copy {} vanished before the save",
                    clone_id.0
                ))
            })?;
            let original_row = candidate.entity(original).cloned().ok_or_else(|| {
                invalid(
                    "bclose",
                    "clone_failed",
                    format!(
                        "block member {} of block {} is no longer in the database",
                        original.0, active.block.0
                    ),
                )
            })?;
            let mut after = original_row;
            after.geometry = clone.geometry;
            after.layer = clone.layer;
            after.draw_order = *draw_orders.get(&original).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block edit: no draw order planned for member {}",
                    original.0
                ))
            })?;
            let clone_attributes = candidate.entity_render_attributes(clone_id);
            if clone_attributes != candidate.entity_render_attributes(original) {
                display.push((
                    original,
                    EntityDisplayState {
                        attributes: clone_attributes,
                        visibility: candidate.entity_visibility_membership(original),

                        construct_line: None,
                    },
                ));
            }
            changes.push((original, Some(after)));
        }

        // 2. Members whose working copy was deleted: remove them from the block.
        for &original in &removed {
            changes.push((original, None));
        }

        // 3. Entities created during the session: move them into the block at a
        //    block-relative draw order, keeping their layer and geometry.
        for &id in &added {
            let entity = candidate.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block edit: adopted entity {} vanished before the save",
                    id.0
                ))
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "bclose",
                    "clone_failed",
                    format!(
                        "entity {} created during the block edit is not in model space and \
                         cannot move into block {}",
                        id.0, active.block.0
                    ),
                ));
            }
            let mut after = entity;
            after.space = SpaceId::Block(active.block);
            after.draw_order = *draw_orders.get(&id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block edit: no draw order planned for adopted entity {}",
                    id.0
                ))
            })?;
            changes.push((id, Some(after)));
        }

        // 4. Delete the working copies from model space.
        for &id in active.clone_of.keys() {
            if candidate.entity(id).is_some() {
                changes.push((id, None));
            }
        }

        let entities = expected_block_members(&candidate, active.block, &changes);
        // A removed member leaves the dynamic-visibility descriptor too: the
        // descriptor is member-id keyed and a dangling id is unreachable (and
        // refused by the builder's own validation on the next full build).
        // Adopted entities are ungoverned and therefore always visible.
        let surviving: BTreeSet<EntityId> = entities.iter().copied().collect();
        let mut dynamic_visibility = old_row.definition.dynamic_visibility.clone();
        if let Some(descriptor) = dynamic_visibility.as_mut() {
            descriptor
                .member_entities
                .retain(|id| surviving.contains(id));
            for state in &mut descriptor.states {
                state.entities.retain(|id| surviving.contains(id));
            }
        }
        let block_row = BlockRow {
            definition: BlockDefinition {
                id: active.block,
                entities,
                dynamic_visibility,
            },
            // The name/base point metadata stays the block's (the editor never
            // renames and never moves the insertion base point).
            metadata: active.metadata.clone(),
        };
        let block_changes = vec![(active.block, Some(block_row.clone()))];
        let captured = capture_before(&candidate, &changes);
        let transaction = next_transaction_id();
        let change_set = candidate.apply_drawing_changes_with_blocks_and_display(
            "block edit save",
            transaction,
            &block_changes,
            changes,
            &display,
        )?;
        let patches = patches_after(&candidate, captured);
        let written_count = patches.len();

        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "block edit save".into(),
                patches,
                block_patches: vec![BlockPatch {
                    id: active.block,
                    before: Some(old_row),
                    after: Some(block_row),
                }],
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        session.block_edit.clear();
        session.selection = SelectionSet::new();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "bedit.save".into(),
                message: format!(
                    "BCLOSE SAVE: wrote the model-space working set back into block {} '{}' \
                     ({written_count} entity row(s) changed, including member layer and draw \
                     order); the working copies are gone and every instance draws the new \
                     definition",
                    active.block.0, active.block_name
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `BCLOSE DISCARD`: delete the working copies, keep the definition.
    fn bclose_discard(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let active =
            session.block_edit.active().cloned().ok_or_else(|| {
                invalid("bclose", "no_session", "no active block-definition edit")
            })?;
        let document_id = command.document;
        if active.document != document_id {
            return Err(invalid(
                "bclose",
                "no_session",
                "the active block-definition edit belongs to another document",
            ));
        }
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("bclose", "no_session", "document not open"))?
            .drawing
            .as_ref()
            .clone();
        // Only working copies that are still model-space rows are deleted. A
        // copy the user moved into another space (for example into another
        // block with BLOCK) is left alone: deleting a member of that other
        // block from here would leave its definition dangling.
        let clones: Vec<EntityId> = active
            .clone_of
            .keys()
            .copied()
            .filter(|id| {
                candidate
                    .entity(*id)
                    .is_some_and(|entity| entity.space == SpaceId::Model)
            })
            .collect();

        let change_set = if clones.is_empty() {
            // Nothing to delete: no transaction, no revision bump, no history.
            None
        } else {
            let changes: Vec<(EntityId, Option<DbEntity>)> =
                clones.iter().map(|id| (*id, None)).collect();
            let captured = capture_before(&candidate, &changes);
            let transaction = next_transaction_id();
            let change_set =
                candidate.apply_drawing_changes("block edit discard", transaction, changes)?;
            let patches = patches_after(&candidate, captured);
            self.publish_candidate(
                document_id,
                candidate,
                DrawingUndoRecord {
                    transaction: change_set.transaction,
                    label: "block edit discard".into(),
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
            Some(change_set)
        };

        session.block_edit.clear();
        session.selection = SelectionSet::new();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: change_set.map(Arc::new),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "bedit.discard".into(),
                message: format!(
                    "BCLOSE DISCARD: deleted {} working copy(ies); block {} '{}' is unchanged \
                     (entities created during the edit stay in model space)",
                    clones.len(),
                    active.block.0,
                    active.block_name
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
