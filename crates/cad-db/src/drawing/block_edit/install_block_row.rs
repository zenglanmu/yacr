#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// Store one validated block row, keeping the name index in sync.
    ///
    /// The name is trimmed on the way in (the builder does the same); the
    /// validation step already proved it is non-empty and single-line.
    pub(crate) fn install_block_row(&mut self, id: BlockId, row: &BlockRow) {
        self.blocks.insert(id, row.definition.clone());
        match &row.metadata {
            Some(metadata) => {
                let name = metadata.name.trim().to_string();
                self.block_metadata.insert(
                    id,
                    BlockMetadata {
                        name: name.clone(),
                        base_point: metadata.base_point,
                    },
                );
                // A re-registration replaces the previous spelling completely, so
                // no stale name can resolve to the new row.
                self.block_name_order
                    .retain(|(_, existing)| *existing != id);
                self.block_name_order.push((name, id));
            }
            None => {
                self.block_metadata.remove(&id);
                self.block_name_order
                    .retain(|(_, existing)| *existing != id);
            }
        }
    }

    /// Keep the block allocator ahead of every id this batch applied.
    pub(crate) fn bump_block_allocator(&mut self, id: BlockId) {
        self.next_block_id = self.next_block_id.max(id.0.saturating_add(1));
    }
}
/// Validate the whole block batch; returns the staged (created/updated) ids.
pub(crate) fn validate_block_batch(
    db: &DrawingDatabase,
    block_changes: &[(BlockId, Option<BlockRow>)],
    post_batch: &[&DbEntity],
) -> CadResult<BTreeSet<BlockId>> {
    let mut seen = BTreeSet::new();
    let mut staged = BTreeSet::new();
    let mut deleted = Vec::new();
    for (id, change) in block_changes {
        if !seen.insert(*id) {
            return Err(CadError::Invariant(format!(
                "transaction modifies block {id:?} twice"
            )));
        }
        match change {
            Some(row) => {
                let exists = db.blocks.contains_key(id);
                validate_block_row(*id, row, !exists)?;
                if !exists {
                    // Runtime create: a name that already resolves would make
                    // `block_by_name` ambiguous for every later command.
                    let name = row
                        .metadata
                        .as_ref()
                        .map(|metadata| metadata.name.trim())
                        .unwrap_or("");
                    if let Some(resolved) = db.block_id_by_name(name) {
                        return Err(CadError::InvalidInput(format!(
                            "block.duplicate_name: this drawing already has a block named '{}' \
                             (id {}); names are unique case-insensitively",
                            name, resolved.0
                        )));
                    }
                }
                // The member list is authoritative and stored: it must match the
                // post-batch entities exactly, or the block query/bounds would
                // silently see phantom or missing geometry.
                let expected = expected_members(post_batch, *id);
                if row.definition.entities != expected {
                    return Err(CadError::Invariant(format!(
                        "block.member_list_mismatch: block {id:?} lists {:?} but its post-batch \
                         members ordered by draw order are {expected:?}",
                        row.definition.entities
                    )));
                }
                staged.insert(*id);
            }
            None => {
                if !db.blocks.contains_key(id) {
                    return Err(CadError::Invariant(format!(
                        "block.unknown_id: cannot delete block {id:?}; it does not exist"
                    )));
                }
                deleted.push(*id);
            }
        }
    }
    // Delete safety: a surviving reference would be dangling the moment the row
    // disappears, so the delete is refused instead of rewriting the reference.
    for id in deleted {
        if let Some(entity) = post_batch
            .iter()
            .find(|entity| references_block(entity, id))
        {
            return Err(CadError::Invariant(format!(
                "block.in_use: block {id:?} is still referenced by entity {:?}; move or delete \
                 the reference first",
                entity.id
            )));
        }
    }
    Ok(staged)
}
/// The structural rules one block row must satisfy.
///
/// A **create** must name the block (a name that cannot be resolved is useless
/// to a later `INSERT`/`BLOCK`) and must not carry a dynamic-visibility
/// descriptor. An **update** may leave the row unnamed, mirroring imported
/// unnamed definitions; the member-list invariant still applies to both.
pub(crate) fn validate_block_row(id: BlockId, row: &BlockRow, is_create: bool) -> CadResult<()> {
    if row.definition.id != id {
        return Err(CadError::Invariant(format!(
            "change key {id:?} does not match block id {:?}",
            row.definition.id
        )));
    }
    let mut members = BTreeSet::new();
    for member in &row.definition.entities {
        if !members.insert(*member) {
            return Err(CadError::Invariant(format!(
                "block.member_duplicate: block {id:?} lists entity {member:?} twice"
            )));
        }
    }
    if is_create && row.definition.dynamic_visibility.is_some() {
        return Err(CadError::InvalidInput(
            "block.dynamic_visibility_unsupported: a runtime-created block cannot carry a \
             dynamic-visibility descriptor"
                .into(),
        ));
    }
    let Some(metadata) = row.metadata.as_ref() else {
        if is_create {
            return Err(CadError::InvalidInput(format!(
                "block.name_empty: block {id:?} has no name/base-point metadata"
            )));
        }
        return Ok(());
    };
    let name = metadata.name.trim();
    if name.is_empty() {
        return Err(CadError::InvalidInput(
            "block.name_empty: a block name must not be empty or whitespace-only".into(),
        ));
    }
    if name.contains(['\n', '\r']) {
        return Err(CadError::InvalidInput(format!(
            "block.name_multiline: block name '{name}' must be a single line"
        )));
    }
    if !metadata.base_point.x.is_finite()
        || !metadata.base_point.y.is_finite()
        || !metadata.base_point.z.is_finite()
    {
        return Err(CadError::InvalidInput(format!(
            "block.base_point_non_finite: block '{name}' has a non-finite base point"
        )));
    }
    Ok(())
}
/// The entities the batch leaves in `block`, ordered by draw order.
///
/// `post_batch` is already sorted that way by [`post_batch_entities`], so the
/// returned order is the stored member order a block row must reproduce.
pub(crate) fn expected_members(post_batch: &[&DbEntity], block: BlockId) -> Vec<EntityId> {
    post_batch
        .iter()
        .filter(|entity| entity.space == SpaceId::Block(block))
        .map(|entity| entity.id)
        .collect()
}
/// The block row `id` has **after** `block_changes` are applied: the staged row
/// when the batch names the id, the stored row otherwise (`None` when the batch
/// deletes it or it never existed).
pub(crate) fn post_batch_block<'a>(
    db: &'a DrawingDatabase,
    block_changes: &'a [(BlockId, Option<BlockRow>)],
    id: BlockId,
) -> Option<&'a BlockDefinition> {
    match block_changes.iter().find(|(changed, _)| *changed == id) {
        Some((_, Some(row))) => Some(&row.definition),
        Some((_, None)) => None,
        None => db.blocks.get(&id),
    }
}
/// Validate that every block / dynamic-visibility reference a display state
/// names resolves in the post-batch block table.
///
/// [`EntityDisplayState`] also arrives from hand-built patches and history
/// replay. The apply step is additive, so an unresolvable reference would
/// otherwise be skipped silently and a partially written state would be
/// published as a success. Every refusal therefore runs before any mutation and
/// names the entity, the block and (for names) the visibility state.
pub(crate) fn validate_display_state_blocks(
    db: &DrawingDatabase,
    block_changes: &[(BlockId, Option<BlockRow>)],
    id: EntityId,
    state: &EntityDisplayState,
) -> CadResult<()> {
    for block in &state.visibility.blocks {
        if post_batch_block(db, block_changes, *block).is_none() {
            return Err(CadError::Invariant(format!(
                "entity {id:?} display state names block {block:?}, which does not exist after \
                 this transaction"
            )));
        }
    }
    for placement in &state.visibility.visibility {
        let block = placement.block;
        let Some(definition) = post_batch_block(db, block_changes, block) else {
            return Err(CadError::Invariant(format!(
                "entity {id:?} display state names block {block:?} for its visibility \
                 membership, but that block does not exist after this transaction"
            )));
        };
        // A placement that asks for nothing (not a governed member and no named
        // states) is satisfied by an existing plain block: nothing is written.
        if !placement.member && placement.states.is_empty() {
            continue;
        }
        let Some(visibility) = definition.dynamic_visibility.as_ref() else {
            return Err(CadError::Invariant(format!(
                "entity {id:?} display state claims visibility membership in block {block:?}, \
                 which has no dynamic-visibility descriptor"
            )));
        };
        for name in &placement.states {
            if !visibility.states.iter().any(|entry| &entry.name == name) {
                return Err(CadError::Invariant(format!(
                    "entity {id:?} display state names visibility state '{name}' of block \
                     {block:?}, which that block does not have"
                )));
            }
        }
    }
    Ok(())
}
/// The stored rows overlaid with the batch, sorted by `draw_order`.
pub(crate) fn post_batch_entities<'a>(
    db: &'a DrawingDatabase,
    batch: &BTreeMap<EntityId, Option<&'a DbEntity>>,
) -> Vec<&'a DbEntity> {
    let mut entities: Vec<&DbEntity> = db
        .entities
        .iter()
        .filter(|(id, _)| !batch.contains_key(id))
        .map(|(_, entity)| entity)
        .chain(batch.values().filter_map(|change| *change))
        .collect();
    // A stable sort keeps the (deterministic) stored/BTreeMap order for ids that
    // share a `draw_order`, so "exactly this list" is reproducible.
    entities.sort_by_key(|entity| entity.draw_order);
    entities
}
/// Whether `entity` keeps `block` reachable (space ownership or an INSERT).
///
/// The INSERT arm checks the entity's own geometry, the same shape the bounds
/// expansion follows; a nested INSERT (for example inside a compound) is not a
/// block reference this database can expand, so it is not counted as one.
pub(crate) fn references_block(entity: &DbEntity, block: BlockId) -> bool {
    entity.space == SpaceId::Block(block)
        || matches!(
            &entity.geometry,
            SemanticGeometry::Insert { block: referenced, .. } if *referenced == block
        )
}
