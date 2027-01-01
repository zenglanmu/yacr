//! `BSAVE` / `BSAVEAS`: save the block-editor working set without closing.
//!
//! `BSAVE` (no payload) writes the working set back into the edited block
//! definition with the same rules `BCLOSE SAVE` uses — member geometry, layer,
//! slot-permuted draw order and changed render attributes, deleted working
//! copies removing their members (and pruning them from the dynamic-visibility
//! descriptor), model-space entities created during the session moving into the
//! block, the block row replaced and every working copy deleted — as **one**
//! transaction / one undo step through
//! [`cad_db::DrawingDatabase::apply_drawing_changes_with_blocks_and_display`].
//! The editor then stays open: the write-back transaction **also** rebuilds the
//! working copies from the saved definition (fresh entity ids, one per member,
//! above every model-space row) and the session's baseline is updated to that
//! new copy → member map, definition/metadata snapshot, begin-watermark and
//! selected copies. A `BSAVE` with nothing to write is the named no-op
//! `bsave.unchanged` (no transaction, no revision, no history).
//!
//! `BSAVEAS <new-name>` saves the current working set as a **new** block
//! definition: a fresh block id, fresh member entity rows (the surviving
//! working copies' geometry/layer/render attributes, the adopted entities moved
//! into the new block at the planned draw order) and the block name/base-point
//! metadata; the edited block definition and its member rows are left untouched.
//! A runtime-created block cannot carry a dynamic-visibility descriptor
//! (`cad-db`'s `block.dynamic_visibility_unsupported`), so the new definition
//! is a plain block (the original block's descriptor stays with the original).
//! The session then switches to the new block with freshly rebuilt working
//! copies. One transaction / one undo step.
//!
//! # Undo
//!
//! Both writes are one undo step. Undoing `BSAVE`/`BSAVEAS` restores the
//! pre-save definition (and member rows) and the pre-save working copies in
//! model space, but the derived session does not survive: the rebuilt copies
//! are gone, so `reconcile_block_edit` drops the stale session after UNDO/REDO
//! exactly like undoing the `BEDIT` extraction. Redo restores the saved state
//! without a session; a new `BEDIT` reopens the block.
//!
//! # Refusals (all before any write; no revision, no history)
//!
//! | code | meaning |
//! | --- | --- |
//! | `bsave.no_session` | no active block edit (or one for another document) |
//! | `bsave.invalid_option` | `BSAVE` received a payload |
//! | `bsave.unchanged` | not a refusal: no changes to write (no transaction) |
//! | `bsave.block_missing` | the edited block no longer exists |
//! | `bsave.block_changed` | the definition changed while the editor was open |
//! | `bsave.clone_failed` | a working copy or member is not in the expected space |
//! | `bsave.self_reference` | an adopted entity is a reference to the edited block |
//! | `bsave.order_exhausted` | the planned draw order would overflow `i64` |
//! | `bsaveas.needs_name` | bare `BSAVEAS` |
//! | `bsaveas.invalid_option` | a payload other than `BSaveAs(name)` |
//! | `bsaveas.no_session` | no active block edit (or one for another document) |
//! | `bsaveas.invalid_name` | empty, multi-line, over-long or illegal name |
//! | `bsaveas.name_exists` | a block of that name already exists (case-insensitive) |
//! | `bsaveas.block_missing` | the edited block no longer exists |
//! | `bsaveas.block_changed` | the definition changed while the editor was open |
//! | `bsaveas.clone_failed` | a working copy or member is not in the expected space |
//! | `bsaveas.order_exhausted` | the planned draw order would overflow `i64` |

use super::*;
use crate::app_drawing::{class_name, next_transaction_id};
use crate::app_refedit::{
    capture_before, expected_block_members, patches_after, planned_member_draw_orders,
};
use cad_db::{
    BlockDefinition, BlockMetadata, BlockPatch, BlockRow, DbEntity, DbObject, DrawingDatabase,
    EntityDisplayState, VisibilityMembership,
};
use cad_domain::{EntityId, ObjectId, Point3, Revision, SpaceId};
use cad_history::DrawingUndoRecord;
use std::collections::{BTreeMap, BTreeSet};

/// The characters this build refuses in a block name (the same list `BLOCK` uses).
const ILLEGAL_BLOCK_NAME_CHARS: &[char] = &[
    '<', '>', '/', '\\', '"', ':', ';', '?', '*', '|', '=', '`', '\'',
];

/// The resolved groups of one save write-back, shared by `BSAVE` and `BSAVEAS`.
///
/// It is a pure read of the candidate database: nothing is allocated or staged
/// until the caller has passed every named refusal.
struct BlockSavePlan {
    /// The block row exactly as stored now (already compared with the snapshot).
    old_row: BlockRow,
    /// Surviving working copies: block member id → model-space copy id.
    written: BTreeMap<EntityId, EntityId>,
    /// Members whose working copy was deleted: they leave the definition.
    removed: BTreeSet<EntityId>,
    /// Model-space entities created during the session: adopted as new members.
    added: Vec<EntityId>,
    /// The planned block-space draw order for every written member and every
    /// adopted entity (the `REFCLOSE SAVE` / `BCLOSE SAVE` slot rule).
    draw_orders: BTreeMap<EntityId, i64>,
}

/// Validate the session against the stored definition and resolve the member
/// groups of one save. Every refusal happens here, before any allocation or
/// staging. `prefix` is `bsave` or `bsaveas` and only names the refusals.
fn plan_block_save(
    prefix: &str,
    candidate: &DrawingDatabase,
    active: &BlockEditActive,
) -> CadResult<BlockSavePlan> {
    let current_definition = candidate.block(active.block).cloned().ok_or_else(|| {
        invalid(
            prefix,
            "block_missing",
            format!("block {} is not in the database", active.block.0),
        )
    })?;
    let current_metadata = candidate.block_metadata(active.block).cloned();
    if current_definition != active.definition || current_metadata != active.metadata {
        return Err(invalid(
            prefix,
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

    // A written member has a surviving working copy in model space, its member
    // row must still be a member row of this block, and a member whose copy is
    // gone (the user deleted it) leaves the block on save.
    let mut written: BTreeMap<EntityId, EntityId> = BTreeMap::new();
    for (&clone_id, &original) in &active.clone_of {
        let Some(clone) = candidate.entity(clone_id).cloned() else {
            continue;
        };
        if clone.space != SpaceId::Model {
            return Err(invalid(
                prefix,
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
                prefix,
                "clone_failed",
                format!(
                    "block member {} of block {} is no longer in the database",
                    original.0, active.block.0
                ),
            )
        })?;
        if original_row.space != SpaceId::Block(active.block) {
            return Err(invalid(
                prefix,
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
        if original_row.space != SpaceId::Block(active.block) {
            return Err(invalid(
                prefix,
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
    let draw_orders =
        planned_member_draw_orders(prefix, candidate, active.block, &written, &removed, &added)?;
    Ok(BlockSavePlan {
        old_row,
        written,
        removed,
        added,
        draw_orders,
    })
}

/// The entity row a batch leaves behind (`None` when the batch deletes it), for
/// an id the batch has not applied yet.
fn row_after(
    candidate: &DrawingDatabase,
    changes: &[(EntityId, Option<DbEntity>)],
    id: EntityId,
) -> Option<DbEntity> {
    match changes.iter().find(|(changed, _)| *changed == id) {
        Some((_, change)) => change.clone(),
        None => candidate.entity(id).cloned(),
    }
}

/// The display state an entity will have after the batch: the staged state when
/// the batch names the entity, otherwise its stored display state.
fn post_batch_display(
    candidate: &DrawingDatabase,
    display: &[(EntityId, EntityDisplayState)],
    id: EntityId,
) -> EntityDisplayState {
    match display.iter().find(|(changed, _)| *changed == id) {
        Some((_, state)) => state.clone(),
        None => candidate.entity_display_state(id),
    }
}

/// The first model-space draw order above every current model-space row.
///
/// The rebuilt working copies take `base + member_index`; the old working
/// copies are deleted in the same batch, so counting them in the maximum is
/// harmless and keeps the plan independent of the deletion set.
fn model_copy_base_order(candidate: &DrawingDatabase, prefix: &str) -> CadResult<i64> {
    match candidate
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .map(|entity| entity.draw_order)
        .max()
    {
        Some(order) => order.checked_add(1).ok_or_else(|| {
            invalid(
                prefix,
                "order_exhausted",
                "the model draw order would overflow i64, so nothing was written",
            )
        }),
        None => Ok(0),
    }
}

/// Why `raw` is not a usable new block name, or the trimmed name when it is.
///
/// The grammar mirrors `BLOCK`'s (`block.invalid_name`): one trimmed,
/// non-empty, single-line name of at most [`MAX_TOOL_TEXT_CHARS`] characters
/// without the AutoCAD-illegal punctuation. Duplicate checking happens against
/// the authoritative drawing after this syntax pass.
fn validated_new_block_name(raw: &str) -> CadResult<&str> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(invalid(
            "bsaveas",
            "invalid_name",
            "BSAVEAS needs a non-empty block name",
        ));
    }
    if name.contains('\r') || name.contains('\n') {
        return Err(invalid(
            "bsaveas",
            "invalid_name",
            "BSAVEAS block name must be a single line",
        ));
    }
    let characters = name.chars().count();
    if characters > MAX_TOOL_TEXT_CHARS {
        return Err(invalid(
            "bsaveas",
            "invalid_name",
            format!("BSAVEAS allows at most {MAX_TOOL_TEXT_CHARS} characters, got {characters}"),
        ));
    }
    if let Some(illegal) = name
        .chars()
        .find(|character| ILLEGAL_BLOCK_NAME_CHARS.contains(character))
    {
        return Err(invalid(
            "bsaveas",
            "invalid_name",
            format!("BSAVEAS block name must not contain '{illegal}'"),
        ));
    }
    Ok(name)
}

/// One fresh model-space working copy of a block member, allocated in the
/// candidate's allocator (so its id is above every existing entity).
fn working_copy(candidate: &mut DrawingDatabase, member: &DbEntity, draw_order: i64) -> DbEntity {
    let new_id = candidate.allocate_entity_id();
    DbEntity {
        object: DbObject {
            id: ObjectId(new_id.0),
            type_key: class_name(&member.geometry).to_string(),
            revision: Revision(0),
            source_handle: None,
        },
        id: new_id,
        layer: member.layer,
        space: SpaceId::Model,
        geometry: member.geometry.clone(),
        draw_order,
    }
}

impl Application {
    /// `BSAVE`: write the working set back into the block definition and keep
    /// the editor open on freshly rebuilt working copies.
    pub(super) fn bsave(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(&command.payload, CommandPayload::None) {
            return Err(invalid(
                "bsave",
                "invalid_option",
                "BSAVE takes no payload; it saves the working set of the active block edit",
            ));
        }
        let active = session
            .block_edit
            .active()
            .cloned()
            .ok_or_else(|| invalid("bsave", "no_session", "no active block-definition edit"))?;
        let document_id = command.document;
        if active.document != document_id {
            return Err(invalid(
                "bsave",
                "no_session",
                "the active block-definition edit belongs to another document",
            ));
        }
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("bsave", "no_session", "document not open"))?
            .drawing
            .as_ref()
            .clone();
        let plan = plan_block_save("bsave", &candidate, &active)?;

        // An adopted entity that references the edited block would make the
        // block contain itself. Refuse by name before any write.
        for &id in &plan.added {
            let entity = candidate.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save: adopted entity {} vanished before the save",
                    id.0
                ))
            })?;
            if let SemanticGeometry::Insert {
                block: referenced, ..
            } = &entity.geometry
            {
                if *referenced == active.block {
                    return Err(invalid(
                        "bsave",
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

        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut display: Vec<(EntityId, EntityDisplayState)> = Vec::new();

        // 1. Surviving working copies: the member takes the copy's geometry
        //    (block coordinates), layer and planned draw order; a changed render
        //    attribute set is written back while the member's visibility
        //    membership stays the block's.
        for (&original, &clone_id) in &plan.written {
            let clone = candidate.entity(clone_id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save: working copy {} vanished before the save",
                    clone_id.0
                ))
            })?;
            let original_row = candidate.entity(original).cloned().ok_or_else(|| {
                invalid(
                    "bsave",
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
            after.draw_order = *plan.draw_orders.get(&original).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save: no draw order planned for member {}",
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

        // 2. Members whose working copy was deleted leave the block.
        for &original in &plan.removed {
            changes.push((original, None));
        }

        // 3. Entities created during the session move into the block at a
        //    block-relative draw order, keeping their layer and geometry.
        for &id in &plan.added {
            let entity = candidate.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save: adopted entity {} vanished before the save",
                    id.0
                ))
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "bsave",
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
            after.draw_order = *plan.draw_orders.get(&id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save: no draw order planned for adopted entity {}",
                    id.0
                ))
            })?;
            changes.push((id, Some(after)));
        }

        let entities = expected_block_members(&candidate, active.block, &changes);
        // A removed member leaves the dynamic-visibility descriptor too;
        // adopted entities are ungoverned (always visible).
        let surviving: BTreeSet<EntityId> = entities.iter().copied().collect();
        let mut dynamic_visibility = plan.old_row.definition.dynamic_visibility.clone();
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
            // The name/base point metadata stays the block's.
            metadata: active.metadata.clone(),
        };

        // Zero write-back differences: no transaction, no history, no session
        // change. The working copies stay exactly as they are.
        let member_rows_unchanged = changes.iter().all(|(id, change)| match change {
            Some(row) => candidate.entity(*id) == Some(row),
            None => candidate.entity(*id).is_none(),
        });
        let attributes_unchanged = display
            .iter()
            .all(|(id, state)| state == &candidate.entity_display_state(*id));
        if member_rows_unchanged && attributes_unchanged && block_row == plan.old_row {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "bsave.unchanged".into(),
                    message: format!(
                        "BSAVE: block {} '{}' has no changes to save; nothing was written and \
                         the block editor stays open",
                        active.block.0, active.block_name
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }

        // Rebuild the baseline: one fresh working copy per saved member, in the
        // saved definition's own member order. The old working copies are
        // deleted in the same transaction.
        let member_ids = block_row.definition.entities.clone();
        let base_order = model_copy_base_order(&candidate, "bsave")?;
        let mut new_clones: Vec<DbEntity> = Vec::with_capacity(member_ids.len());
        let mut clone_of: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        for (index, &member) in member_ids.iter().enumerate() {
            let row = row_after(&candidate, &changes, member).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save: member {} vanished before the working copy was rebuilt",
                    member.0
                ))
            })?;
            let draw_order = base_order.checked_add(index as i64).ok_or_else(|| {
                invalid(
                    "bsave",
                    "order_exhausted",
                    "the model draw order would overflow i64, so nothing was written",
                )
            })?;
            let attributes = post_batch_display(&candidate, &display, member).attributes;
            let clone = working_copy(&mut candidate, &row, draw_order);
            clone_of.insert(clone.id, member);
            display.push((
                clone.id,
                EntityDisplayState {
                    attributes,
                    visibility: VisibilityMembership::default(),
                    construct_line: None,
                },
            ));
            new_clones.push(clone);
        }
        for &id in active.clone_of.keys() {
            if candidate.entity(id).is_some() {
                changes.push((id, None));
            }
        }
        for clone in &new_clones {
            changes.push((clone.id, Some(clone.clone())));
        }

        let captured = capture_before(&candidate, &changes);
        let transaction = next_transaction_id();
        let change_set = candidate.apply_drawing_changes_with_blocks_and_display(
            "block edit save",
            transaction,
            &[(active.block, Some(block_row.clone()))],
            changes,
            &display,
        )?;
        let patches = patches_after(&candidate, captured);
        let written_count = patches.len();

        // Read the rebuilt baseline back from the committed candidate.
        let members: Vec<BlockEditMember> = member_ids
            .iter()
            .map(|&id| BlockEditMember {
                original: id,
                display: candidate.entity_display_state(id),
            })
            .collect();
        let preexisting: BTreeSet<EntityId> = candidate
            .entities()
            .map(|entity| entity.id)
            .filter(|id| !clone_of.contains_key(id))
            .collect();
        let next_entity_id = candidate.next_entity_id();

        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "block edit save".into(),
                patches,
                block_patches: vec![BlockPatch {
                    id: active.block,
                    before: Some(plan.old_row),
                    after: Some(block_row.clone()),
                }],
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        if let Some(active_mut) = session.block_edit.active_mut() {
            active_mut.definition = block_row.definition.clone();
            active_mut.metadata = block_row.metadata.clone();
            active_mut.clone_of = clone_of;
            active_mut.preexisting = preexisting;
            active_mut.next_entity_id = next_entity_id;
            active_mut.members = members;
        }
        session.selection = SelectionSet::from_refs(new_clones.iter().map(|clone| SelectionRef {
            document: document_id,
            entity: clone.id,
            instance: InstancePath::default(),
            sub_element: None,
        }));

        Ok(CommandOutcome {
            objects: new_clones
                .iter()
                .map(|clone| ObjectId(clone.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "bsave.applied".into(),
                message: format!(
                    "BSAVE: wrote the working set back into block {} '{}' ({written_count} \
                     entity row(s) changed); the block editor stays open on {} rebuilt working \
                     copy(ies)",
                    active.block.0,
                    active.block_name,
                    new_clones.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `BSAVEAS <new-name>`: save the working set as a new named block
    /// definition and switch the editor session to it.
    pub(super) fn bsaveas(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let raw_name = match &command.payload {
            CommandPayload::BSaveAs(name) => name.clone(),
            CommandPayload::None => {
                return Err(invalid(
                    "bsaveas",
                    "needs_name",
                    "BSAVEAS needs a new block name (BSAVEAS <new-name>)",
                ))
            }
            _ => {
                return Err(invalid(
                    "bsaveas",
                    "invalid_option",
                    "BSAVEAS takes one new block name; no other payload is accepted",
                ))
            }
        };
        let active =
            session.block_edit.active().cloned().ok_or_else(|| {
                invalid("bsaveas", "no_session", "no active block-definition edit")
            })?;
        let document_id = command.document;
        if active.document != document_id {
            return Err(invalid(
                "bsaveas",
                "no_session",
                "the active block-definition edit belongs to another document",
            ));
        }
        let name = validated_new_block_name(&raw_name)?;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid("bsaveas", "no_session", "document not open"))?
            .drawing
            .as_ref()
            .clone();
        // Names are unique case-insensitively (exact match first, then the
        // ASCII-case-insensitive fallback — the same resolution `block_by_name`
        // uses, and the rule the db enforces for a created block).
        if candidate.block_by_name(name).is_some() {
            return Err(invalid(
                "bsaveas",
                "name_exists",
                format!(
                    "this drawing already has a block named '{name}'; names are unique \
                     case-insensitively"
                ),
            ));
        }
        let plan = plan_block_save("bsaveas", &candidate, &active)?;

        let new_block = candidate.allocate_block_id();
        let base_point = active
            .metadata
            .as_ref()
            .map(|metadata| metadata.base_point)
            .unwrap_or(Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            });

        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut display: Vec<(EntityId, EntityDisplayState)> = Vec::new();

        // 1. Surviving working copies become fresh member rows of the new block
        //    (the original member ids stay with the original definition).
        for (&original, &clone_id) in &plan.written {
            let clone = candidate.entity(clone_id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save as: working copy {} vanished before the save",
                    clone_id.0
                ))
            })?;
            let draw_order = *plan.draw_orders.get(&original).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save as: no draw order planned for member {}",
                    original.0
                ))
            })?;
            let member_id = candidate.allocate_entity_id();
            let row = DbEntity {
                object: DbObject {
                    id: ObjectId(member_id.0),
                    type_key: class_name(&clone.geometry).to_string(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: member_id,
                layer: clone.layer,
                space: SpaceId::Block(new_block),
                geometry: clone.geometry,
                draw_order,
            };
            display.push((
                member_id,
                EntityDisplayState {
                    attributes: candidate.entity_render_attributes(clone_id),
                    visibility: VisibilityMembership::default(),
                    construct_line: None,
                },
            ));
            changes.push((member_id, Some(row)));
        }

        // 2. Entities created during the session move into the new block at the
        //    planned block-relative draw order, keeping their layer and geometry.
        for &id in &plan.added {
            let entity = candidate.entity(id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save as: adopted entity {} vanished before the save",
                    id.0
                ))
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "bsaveas",
                    "clone_failed",
                    format!(
                        "entity {} created during the block edit is not in model space and \
                         cannot move into block {}",
                        id.0, new_block.0
                    ),
                ));
            }
            let mut after = entity;
            after.space = SpaceId::Block(new_block);
            after.draw_order = *plan.draw_orders.get(&id).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save as: no draw order planned for adopted entity {}",
                    id.0
                ))
            })?;
            changes.push((id, Some(after)));
        }

        let entities = expected_block_members(&candidate, new_block, &changes);
        let new_block_row = BlockRow {
            definition: BlockDefinition {
                id: new_block,
                entities,
                // A runtime-created block cannot carry a dynamic-visibility
                // descriptor; the original block's descriptor stays with it.
                dynamic_visibility: None,
            },
            metadata: Some(BlockMetadata {
                name: name.to_string(),
                base_point,
            }),
        };
        let member_ids = new_block_row.definition.entities.clone();
        let base_order = model_copy_base_order(&candidate, "bsaveas")?;
        let mut new_clones: Vec<DbEntity> = Vec::with_capacity(member_ids.len());
        let mut clone_of: BTreeMap<EntityId, EntityId> = BTreeMap::new();
        for (index, &member) in member_ids.iter().enumerate() {
            let row = row_after(&candidate, &changes, member).ok_or_else(|| {
                CadError::Invariant(format!(
                    "block save as: member {} vanished before the working copy was rebuilt",
                    member.0
                ))
            })?;
            let draw_order = base_order.checked_add(index as i64).ok_or_else(|| {
                invalid(
                    "bsaveas",
                    "order_exhausted",
                    "the model draw order would overflow i64, so nothing was written",
                )
            })?;
            let attributes = post_batch_display(&candidate, &display, member).attributes;
            let clone = working_copy(&mut candidate, &row, draw_order);
            clone_of.insert(clone.id, member);
            display.push((
                clone.id,
                EntityDisplayState {
                    attributes,
                    visibility: VisibilityMembership::default(),
                    construct_line: None,
                },
            ));
            new_clones.push(clone);
        }
        // Delete the old working copies from model space.
        for &id in active.clone_of.keys() {
            if candidate.entity(id).is_some() {
                changes.push((id, None));
            }
        }
        for clone in &new_clones {
            changes.push((clone.id, Some(clone.clone())));
        }

        let captured = capture_before(&candidate, &changes);
        let transaction = next_transaction_id();
        let change_set = candidate.apply_drawing_changes_with_blocks_and_display(
            "block edit save as",
            transaction,
            &[(new_block, Some(new_block_row.clone()))],
            changes,
            &display,
        )?;
        let patches = patches_after(&candidate, captured);

        let members: Vec<BlockEditMember> = member_ids
            .iter()
            .map(|&id| BlockEditMember {
                original: id,
                display: candidate.entity_display_state(id),
            })
            .collect();
        let preexisting: BTreeSet<EntityId> = candidate
            .entities()
            .map(|entity| entity.id)
            .filter(|id| !clone_of.contains_key(id))
            .collect();
        let next_entity_id = candidate.next_entity_id();

        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "block edit save as".into(),
                patches,
                block_patches: vec![BlockPatch {
                    id: new_block,
                    before: None,
                    after: Some(new_block_row.clone()),
                }],
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        let previous_block = active.block;
        let previous_name = active.block_name.clone();
        if let Some(active_mut) = session.block_edit.active_mut() {
            active_mut.block = new_block;
            active_mut.block_name = name.to_string();
            active_mut.definition = new_block_row.definition.clone();
            active_mut.metadata = new_block_row.metadata.clone();
            active_mut.clone_of = clone_of;
            active_mut.preexisting = preexisting;
            active_mut.next_entity_id = next_entity_id;
            active_mut.members = members;
        }
        session.selection = SelectionSet::from_refs(new_clones.iter().map(|clone| SelectionRef {
            document: document_id,
            entity: clone.id,
            instance: InstancePath::default(),
            sub_element: None,
        }));

        Ok(CommandOutcome {
            objects: new_clones
                .iter()
                .map(|clone| ObjectId(clone.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "bsaveas.applied".into(),
                message: format!(
                    "BSAVEAS: saved the working set as new block {} '{name}'; the block editor \
                     now edits the new block (original block {} '{}' is unchanged)",
                    new_block.0, previous_block.0, previous_name
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
