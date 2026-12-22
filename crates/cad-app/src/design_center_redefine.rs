//! The `REDEFINE` branch of `ADCINSERT`: replace one existing block definition's
//! members in place while keeping its `BlockId` and stored name.
//!
//! Every existing `INSERT` continues to point at the same block id, so all
//! references pick up the new definition without being rewritten. The old member
//! entities are deleted (they live in `SpaceId::Block(target)` and are listed by
//! this block only) and new member entities with fresh ids are installed in the
//! same space. The target's base point becomes the source base point; its stored
//! name (including the original spelling) is kept.
//!
//! Nested source blocks follow one explicit rule: a nested block that does not
//! exist locally is copied with a fresh id; a nested block whose name already
//! exists locally is **refused** with `adcinsert.block_exists` and zero writes
//! (the same conflict rule the insert path uses for blocks). Reusing a different
//! local definition silently would change the referenced geometry.
//!
//! All work happens on a candidate clone; the combined write records one
//! `ChangeSet` and one undo record carrying the old members, old block row and
//! any newly created nested blocks, so undo restores them and redo reapplies the
//! redefinition in one step.

use super::*;
use std::collections::HashMap;
use std::sync::Arc;

use cad_connector_acadrust::design_center_insert::DesignCenterBlockBundle;
use cad_db::{
    BlockDefinition, BlockMetadata, BlockPatch, BlockRow, DbEntity, DrawingDatabase,
    EntityDisplayState,
};
use cad_domain::{BlockId, EntityId, ObjectId, SpaceId};
use cad_history::DrawingPatch;

use crate::design_center_insert::{
    copy_design_center_block_members, merge_design_center_dependencies,
};

/// Replace the members and base point of `target_id` with `bundle`'s top block.
pub(crate) fn merge_design_center_redefine(
    app: &mut Application,
    command: &Command,
    drawing: &DrawingDatabase,
    bundle: &DesignCenterBlockBundle,
    source_path: &str,
    target_id: BlockId,
    target_name: &str,
) -> CadResult<CommandOutcome> {
    let mut candidate = drawing.clone();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();

    let top = bundle
        .blocks
        .iter()
        .find(|block| block.name == bundle.top_block)
        .or_else(|| bundle.blocks.first())
        .ok_or_else(|| {
            CadError::Invariant(
                "adcinsert.internal: the extracted bundle has no top block".into(),
            )
        })?;
    let top_source_id = top.source_id;

    // Nested block conflicts are refused before any dependency row is copied.
    for block in &bundle.blocks {
        if block.source_id == top_source_id {
            continue;
        }
        if let Some(existing) = candidate.block_by_name(&block.name) {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.block_exists: nested block '{}' already exists in this drawing (id \
                 {}); redefinition does not overwrite nested block definitions",
                block.name, existing.id.0
            )));
        }
    }

    let deps = merge_design_center_dependencies(&mut candidate, bundle, &mut diagnostics);
    let layer_count = deps.layer_changes.len();
    let linetype_count = deps.linetype_changes.len();
    let style_count = deps.style_changes.len();
    let dim_style_count = deps.dim_style_changes.len();

    let mut block_map: HashMap<BlockId, BlockId> = HashMap::new();
    block_map.insert(top_source_id, target_id);
    let mut nested_block_count = 0usize;
    for block in &bundle.blocks {
        if block.source_id == top_source_id {
            continue;
        }
        let target = candidate.allocate_block_id();
        block_map.insert(block.source_id, target);
        nested_block_count += 1;
    }

    // Snapshot the old row and members for the reversible patch before any
    // candidate mutation replaces them.
    let old_definition = drawing.block(target_id).cloned().ok_or_else(|| {
        CadError::Invariant(format!(
            "adcinsert.internal: redefine target block {} is missing",
            target_id.0
        ))
    })?;
    let old_metadata = drawing.block_metadata(target_id).cloned().ok_or_else(|| {
        CadError::Invariant(format!(
            "adcinsert.internal: redefine target block {} has no metadata",
            target_id.0
        ))
    })?;
    let old_member_count = old_definition.entities.len();
    let old_row = BlockRow {
        definition: old_definition.clone(),
        metadata: Some(old_metadata),
    };

    let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
    let mut entity_patches: Vec<DrawingPatch> = Vec::new();
    let mut display_changes: Vec<(EntityId, Option<EntityDisplayState>)> = Vec::new();
    let mut objects: Vec<ObjectId> = Vec::new();
    let mut block_changes: Vec<(BlockId, Option<BlockRow>)> = Vec::new();
    let mut block_patches: Vec<BlockPatch> = Vec::new();

    // Delete the old members (their display state is captured for undo).
    for member_id in &old_definition.entities {
        let entity = candidate.entity(*member_id).cloned().ok_or_else(|| {
            CadError::Invariant(format!(
                "adcinsert.internal: redefine target block {} lists missing member entity {}",
                target_id.0, member_id.0
            ))
        })?;
        // A member row may be removed only when it belongs to this block's own
        // space and no other block lists it; a corrupt aliased row is refused
        // instead of deleting geometry another definition still references.
        if entity.space != SpaceId::Block(target_id)
            || drawing
                .blocks()
                .any(|block| block.id != target_id && block.entities.contains(member_id))
        {
            return Err(CadError::InvalidInput(format!(
                "adcinsert.block_unsupported: redefine target block {} lists member entity {} \
                 that is not owned exclusively by it",
                target_id.0, member_id.0
            )));
        }
        let state = candidate.entity_display_state(*member_id);
        entity_changes.push((*member_id, None));
        entity_patches.push(DrawingPatch {
            id: *member_id,
            before: Some(entity),
            after: None,
            before_state: Some(state),
            after_state: None,
        });
    }

    // Install the new top-level members in the target's own space.
    let new_members = copy_design_center_block_members(
        &mut candidate,
        top,
        target_id,
        &deps,
        &block_map,
        &mut entity_changes,
        &mut display_changes,
        &mut entity_patches,
        &mut objects,
    )?;
    let new_row = BlockRow {
        definition: BlockDefinition {
            id: target_id,
            entities: new_members,
            dynamic_visibility: None,
        },
        metadata: Some(BlockMetadata {
            name: target_name.to_string(),
            base_point: top.base_point,
        }),
    };
    block_changes.push((target_id, Some(new_row.clone())));
    block_patches.push(BlockPatch {
        id: target_id,
        before: Some(old_row),
        after: Some(new_row),
    });

    // Copy every nested source block that was proven absent locally.
    for block in &bundle.blocks {
        if block.source_id == top_source_id {
            continue;
        }
        let target_block = *block_map.get(&block.source_id).ok_or_else(|| {
            CadError::Invariant(format!(
                "adcinsert.internal: nested block {:?} has no target id",
                block.source_id
            ))
        })?;
        let target_members = copy_design_center_block_members(
            &mut candidate,
            block,
            target_block,
            &deps,
            &block_map,
            &mut entity_changes,
            &mut display_changes,
            &mut entity_patches,
            &mut objects,
        )?;
        let row = BlockRow {
            definition: BlockDefinition {
                id: target_block,
                entities: target_members,
                dynamic_visibility: None,
            },
            metadata: Some(BlockMetadata {
                name: block.name.clone(),
                base_point: block.base_point,
            }),
        };
        block_changes.push((target_block, Some(row.clone())));
        block_patches.push(BlockPatch {
            id: target_block,
            before: None,
            after: Some(row),
        });
    }
    let copied_entity_count = objects.len();

    // ---- One combined write (one revision / ChangeSet / undo) --------
    let change_set = app.commit_design_center_write(
        command,
        candidate,
        block_changes,
        entity_changes,
        display_changes,
        entity_patches,
        block_patches,
        deps,
    )?;

    diagnostics.push(Diagnostic {
        object: None,
        code: "adcinsert.summary".into(),
        message: format!(
            "ADCINSERT: redefined block '{target_name}' in place (block id {} kept) from \
             '{source_path}': replaced {old_member_count} old member row(s) with \
             {copied_entity_count} new member row(s), created {nested_block_count} nested \
             block(s), {layer_count} layer(s), {linetype_count} linetype(s), {style_count} text \
             style(s), {dim_style_count} dimension style(s) in one transaction (one revision and \
             one ChangeSet); undo restores the old members, old block row and removes newly \
             created rows in one step",
            target_id.0,
        ),
    });
    Ok(CommandOutcome {
        objects,
        changes: Some(Arc::new(change_set)),
        diagnostics,
        measurement: None,
        point_report: None,
    })
}
