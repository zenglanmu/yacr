//! Builder-independent runtime xref merge plan.
//!
//! The open-time importer splices a referenced drawing through
//! [`ImporterBuilder`](crate::ImporterBuilder); runtime `-XREF RELOAD` /
//! `-XREF PATH` merge the same referenced [`ImportedDrawing`] into an existing
//! [`DrawingDatabase`](cad_db::DrawingDatabase) without a builder. This module
//! produces the exact row replacement for that merge (fresh entity/block/layer
//! ids, namespaced layers/blocks, nested xref rows) and validates the stable
//! refusal cases before anything mutates:
//!
//! * a referenced drawing with a dynamic block definition is refused
//!   (`xref.<op>_unsupported`): a runtime-created block row cannot carry a
//!   dynamic-visibility descriptor, so the merge must not silently drop it;
//! * a namespaced layer that collides with a non-xref host layer is refused
//!   (`xref.<op>_layer_collision`); a locked xref-dependent layer is refused
//!   (`xref.<op>_locked`);
//! * a namespaced block name or nested xref row name that collides with a
//!   surviving row is refused (`xref.<op>_block_collision` /
//!   `xref.<op>_xref_collision`);
//! * a nested row with a cycle/depth status was already rejected by the loader.
//!
//! The merge reuses the old namespaced `<name>$0$...` block ids for blocks whose
//! namespaced name matches a new source block, and reuses surviving
//! xref-dependent layers instead of deleting and recreating them, so one
//! combined batch can update the content atomically. Directly referencing
//! top-level `INSERT` instances are never touched. The persisted xref row shape
//! is unchanged.

use super::*;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use cad_db::{
    BlockDefinition, BlockMetadata, BlockRow, DbEntity, DbObject, EntityDisplayState,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, LayerRow, XrefReplacePlan,
};
use cad_domain::{BlockId, Diagnostic, EntityId, LayerId, ObjectId, Point3, SpaceId};

/// One reference replacement request: the parsed referenced drawing plus the
/// rows the `cad-db` replace plan scheduled for removal.
pub struct XrefMergeJob {
    pub replace: XrefReplacePlan,
    pub drawing: ImportedDrawing,
    /// The `raw_path` to store on the reference row (unchanged for RELOAD, the
    /// new spelling for PATH).
    pub new_raw_path: String,
    /// The lexically normalized path the loader approved.
    pub resolved_path: String,
}

/// The row changes one runtime merge needs. The application turns this into
/// combined drawing changes, history patches and one `ChangeSet`.
pub struct XrefMergeOutcome {
    /// Old owned namespaced block rows that are not reused and must be deleted.
    pub removed_blocks: Vec<(BlockId, BlockRow)>,
    /// New namespaced block rows (`before == None`) or updated reused block rows.
    pub block_rows: Vec<(BlockId, Option<BlockRow>, BlockRow)>,
    /// Updated target xref blocks: `(id, before, after)`.
    pub target_block_rows: Vec<(BlockId, BlockRow, BlockRow)>,
    /// New member entities.
    pub entity_rows: Vec<DbEntity>,
    /// Display state (render attributes, empty visibility membership) for each
    /// new entity.
    pub display_states: Vec<(EntityId, EntityDisplayState)>,
    /// New xref-dependent layer rows.
    pub new_layers: Vec<LayerRow>,
    /// Old owned xref-dependent layer rows to delete (shared layers are kept
    /// and are not listed here).
    pub removed_layers: Vec<(LayerId, LayerRow)>,
    /// Old nested xref rows that disappear entirely.
    pub removed_xref_rows: Vec<(String, ExternalReference)>,
    /// Nested xref rows to insert (`before == None`) or update.
    pub xref_rows: Vec<(String, Option<ExternalReference>, ExternalReference)>,
    /// Target reference rows: `(before, after)`.
    pub target_references: Vec<(ExternalReference, ExternalReference)>,
    /// Stable diagnostics propagated from the referenced import and from the
    /// merge itself.
    pub diagnostics: Vec<Diagnostic>,
}

struct IdAlloc {
    next_entity: u128,
    next_object: u128,
    next_block: u128,
    next_layer: u128,
}

struct PendingBlock {
    new: BlockId,
    name: String,
    base: Point3,
    before: Option<BlockRow>,
}

/// Plan the merge of one or more parsed referenced drawings into `host`.
///
/// All refusals happen before any row is produced for the caller to apply, so
/// the application can treat an error as a zero-write command failure.
pub fn plan_xref_merge(
    host: &cad_db::DrawingDatabase,
    operation: &str,
    jobs: &[XrefMergeJob],
) -> cad_domain::CadResult<XrefMergeOutcome> {
    use cad_domain::CadError;
    // Dynamic block definitions cannot be created by the runtime combined path.
    for job in jobs {
        let name = &job.replace.reference.name;
        if job
            .drawing
            .database
            .blocks()
            .any(|block| block.dynamic_visibility.is_some())
        {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_unsupported: external reference '{name}' contains a dynamic \
                 block definition; runtime reload/path cannot create dynamic visibility, so \
                 nothing was changed"
            )));
        }
    }
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut removed_block_ids: BTreeSet<BlockId> = BTreeSet::new();
    let mut removed_layer_ids: BTreeSet<LayerId> = BTreeSet::new();
    let mut old_blocks_by_name: BTreeMap<String, (BlockId, BlockRow)> = BTreeMap::new();
    let mut old_nested_by_name: BTreeMap<String, ExternalReference> = BTreeMap::new();
    for job in jobs {
        for (id, row) in &job.replace.owned_block_rows {
            removed_block_ids.insert(*id);
            let key = row
                .metadata
                .as_ref()
                .map(|metadata| metadata.name.trim().to_ascii_lowercase())
                .unwrap_or_default();
            old_blocks_by_name.entry(key).or_insert((*id, row.clone()));
        }
        for (id, _) in &job.replace.layer_rows {
            removed_layer_ids.insert(*id);
        }
        for (name, row) in &job.replace.nested_xref_rows {
            old_nested_by_name.insert(name.clone(), row.clone());
        }
    }
    // Surviving names: every row the batch does not remove/replace stays taken.
    let mut surviving_block_names: BTreeMap<String, String> = BTreeMap::new();
    for (id, metadata) in host.block_metadata_entries() {
        if removed_block_ids.contains(&id) {
            continue;
        }
        surviving_block_names.insert(
            metadata.name.trim().to_ascii_lowercase(),
            metadata.name.clone(),
        );
    }
    let mut layer_names: BTreeMap<String, LayerId> = BTreeMap::new();
    for layer in host.layers() {
        if removed_layer_ids.contains(&layer.id) {
            continue;
        }
        layer_names.insert(layer.name.trim().to_ascii_lowercase(), layer.id);
    }
    let mut surviving_xref_names: BTreeMap<String, String> = BTreeMap::new();
    for reference in host.external_references() {
        if old_nested_by_name.contains_key(&reference.name) {
            continue;
        }
        surviving_xref_names.insert(
            reference.name.to_ascii_lowercase(),
            reference.name.clone(),
        );
    }
    let next_entity = host.next_entity_id().0;
    let next_object = host
        .entities()
        .map(|entity| entity.object.id.0.saturating_add(1))
        .max()
        .unwrap_or(1)
        .max(next_entity)
        .max(1);
    let mut alloc = IdAlloc {
        next_entity,
        next_object,
        next_block: host.next_block_id().0,
        next_layer: host.next_layer_id().0,
    };
    let mut reused_block_ids: BTreeSet<BlockId> = BTreeSet::new();
    let mut added_block_names: BTreeSet<String> = BTreeSet::new();
    let mut added_xref_names: BTreeSet<String> = BTreeSet::new();
    let mut block_rows: Vec<(BlockId, Option<BlockRow>, BlockRow)> = Vec::new();
    let mut target_block_rows: Vec<(BlockId, BlockRow, BlockRow)> = Vec::new();
    let mut entity_rows: Vec<DbEntity> = Vec::new();
    let mut display_states: Vec<(EntityId, EntityDisplayState)> = Vec::new();
    let mut new_layers: Vec<LayerRow> = Vec::new();
    let mut xref_rows: Vec<(String, Option<ExternalReference>, ExternalReference)> = Vec::new();
    let mut target_references: Vec<(ExternalReference, ExternalReference)> = Vec::new();

    for job in jobs {
        let prefix = job.replace.reference.name.clone();
        let host_block = job.replace.block_id;
        // Propagate the referenced import's own stable xref diagnostics with
        // foreign object ids dropped (same rule as the open-time splice).
        for diagnostic in &job.drawing.report.diagnostics {
            if diagnostic.code.starts_with("import.xref") {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: diagnostic.code.clone(),
                    message: diagnostic.message.clone(),
                });
            }
        }
        // ---- Layers -----------------------------------------------------
        let mut layer_map: HashMap<LayerId, LayerId> = HashMap::new();
        for layer in job.drawing.database.layers() {
            let target_name = xref_layer_target_name(&prefix, &layer.name);
            let key = target_name.trim().to_ascii_lowercase();
            let id = if let Some(existing) = layer_names.get(&key).copied() {
                let attributes = host.layer_attributes(existing);
                if !attributes.xref_dependent {
                    return Err(CadError::InvalidInput(format!(
                        "xref.{operation}_layer_collision: external reference '{prefix}' layer \
                         '{}' would reuse host layer '{target_name}', which is not \
                         xref-dependent",
                        layer.name
                    )));
                }
                if attributes.locked {
                    return Err(CadError::InvalidInput(format!(
                        "xref.{operation}_locked: external reference '{prefix}' layer '{}' is on \
                         the locked xref-dependent layer '{target_name}'; unlock the layer first",
                        layer.name
                    )));
                }
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.xref_layer_collision".into(),
                    message: format!(
                        "xref '{prefix}' layer '{}' reuses the existing xref-dependent layer \
                         '{target_name}'; the host layer attributes win",
                        layer.name
                    ),
                });
                existing
            } else {
                let id = LayerId(alloc.next_layer);
                alloc.next_layer += 1;
                let mut attributes: LayerAttributes =
                    job.drawing.database.layer_attributes(layer.id);
                attributes.xref_dependent = true;
                new_layers.push(LayerRow {
                    layer: Layer {
                        id,
                        name: target_name.clone(),
                        visible: layer.visible,
                    },
                    attributes,
                });
                layer_names.insert(key, id);
                id
            };
            layer_map.insert(layer.id, id);
        }
        // ---- Blocks -----------------------------------------------------
        let mut block_map: HashMap<BlockId, BlockId> = HashMap::new();
        let mut block_names: HashMap<BlockId, String> = HashMap::new();
        let mut pending_blocks: Vec<PendingBlock> = Vec::new();
        for block in job.drawing.database.blocks() {
            let old_id = block.id;
            let source_name = source_block_name(&job.drawing.database, old_id);
            let target_name = xref_block_target_name(&prefix, &source_name);
            let key = target_name.trim().to_ascii_lowercase();
            let (new_id, before) =
                if let Some((reused, old_row)) = old_blocks_by_name.get(&key).cloned() {
                    if !reused_block_ids.insert(reused) {
                        return Err(CadError::InvalidInput(format!(
                            "xref.{operation}_block_collision: two referenced blocks map to the \
                             same namespaced block name '{target_name}'"
                        )));
                    }
                    (reused, Some(old_row))
                } else {
                    if surviving_block_names.contains_key(&key)
                        || added_block_names.contains(&key)
                    {
                        return Err(CadError::InvalidInput(format!(
                            "xref.{operation}_block_collision: namespaced block '{target_name}' \
                             already exists in this drawing"
                        )));
                    }
                    added_block_names.insert(key);
                    let id = BlockId(alloc.next_block);
                    alloc.next_block += 1;
                    (id, None)
                };
            block_map.insert(old_id, new_id);
            block_names.insert(new_id, target_name.clone());
            let base = job
                .drawing
                .database
                .block_base_point(old_id)
                .unwrap_or_default();
            pending_blocks.push(PendingBlock {
                new: new_id,
                name: target_name,
                base,
                before,
            });
        }
        // ---- Entities ---------------------------------------------------
        let mut members: HashMap<BlockId, Vec<(i64, EntityId)>> = HashMap::new();
        let mut paper_skipped = 0usize;
        let mut block_member_dropped = 0usize;
        let mut hidden_dropped = 0usize;
        let mut unmapped_blocks: Vec<BlockId> = Vec::new();
        for entity in job.drawing.database.entities() {
            let target_block = match entity.space {
                SpaceId::Model => host_block,
                SpaceId::Block(old) => match block_map.get(&old).copied() {
                    Some(block) => block,
                    None => {
                        block_member_dropped += 1;
                        continue;
                    }
                },
                SpaceId::Paper(_) => {
                    paper_skipped += 1;
                    continue;
                }
            };
            let old_id = entity.id;
            let new_id = EntityId(alloc.next_entity);
            let new_object = ObjectId(alloc.next_object);
            alloc.next_entity += 1;
            alloc.next_object += 1;
            let layer = layer_map
                .get(&entity.layer)
                .copied()
                .or_else(|| host.layer_id_by_name("0"))
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "xref.{operation}_default_layer_missing: the host drawing has no layer \
                         '0' for merged xref content"
                    ))
                })?;
            let geometry = remap_geometry(&entity.geometry, &block_map, &mut unmapped_blocks);
            let new_entity = DbEntity {
                object: DbObject {
                    id: new_object,
                    type_key: entity.object.type_key.clone(),
                    revision: entity.object.revision,
                    source_handle: entity.object.source_handle.clone(),
                },
                id: new_id,
                layer,
                space: SpaceId::Block(target_block),
                geometry,
                draw_order: entity.draw_order,
            };
            if job.drawing.database.entity_hidden(old_id) {
                hidden_dropped += 1;
            }
            let attributes = job.drawing.database.entity_render_attributes(old_id);
            display_states.push((
                new_id,
                EntityDisplayState {
                    attributes,
                    visibility: Default::default(),
                },
            ));
            members
                .entry(target_block)
                .or_default()
                .push((new_entity.draw_order, new_id));
            entity_rows.push(new_entity);
        }
        if paper_skipped > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.xref_paper_skipped".into(),
                message: format!(
                    "{paper_skipped} paper-space entities were not merged (an xref is model \
                     content)"
                ),
            });
        }
        if block_member_dropped > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.xref_block_member_dropped".into(),
                message: format!(
                    "{block_member_dropped} block-space entities had no mapped block definition \
                     and were dropped"
                ),
            });
        }
        for old in &unmapped_blocks {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.xref_block_unmapped".into(),
                message: format!(
                    "referenced block '{}' ({old:?}) has no host mapping; replaced with the \
                     unmapped sentinel",
                    source_block_name(&job.drawing.database, *old)
                ),
            });
        }
        if hidden_dropped > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.xref_hidden_dropped".into(),
                message: format!(
                    "{hidden_dropped} source-hidden entities lost their baked hidden flag: the \
                     runtime combined merge path has no hidden-entity write, matching the \
                     open-time splice"
                ),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.merge_tables_not_merged".into(),
            message: format!(
                "external reference '{prefix}': text/dimension/multileader styles and linetypes \
                 of the referenced drawing are not namespaced or merged; entities keep their \
                 source style references"
            ),
        });
        // ---- Block rows -------------------------------------------------
        for pending in pending_blocks {
            let mut entries = members.remove(&pending.new).unwrap_or_default();
            entries.sort_by_key(|(order, id)| (*order, id.0));
            let members: Vec<EntityId> = entries.into_iter().map(|(_, id)| id).collect();
            let row = BlockRow {
                definition: BlockDefinition {
                    id: pending.new,
                    entities: members,
                    dynamic_visibility: None,
                },
                metadata: Some(BlockMetadata {
                    name: pending.name,
                    base_point: pending.base,
                }),
            };
            block_rows.push((pending.new, pending.before, row));
        }
        let mut target_entries = members.remove(&host_block).unwrap_or_default();
        target_entries.sort_by_key(|(order, id)| (*order, id.0));
        let target_members: Vec<EntityId> = target_entries.into_iter().map(|(_, id)| id).collect();
        let target_after = BlockRow {
            definition: BlockDefinition {
                id: host_block,
                entities: target_members,
                dynamic_visibility: None,
            },
            metadata: job.replace.block_row.metadata.clone(),
        };
        target_block_rows.push((host_block, job.replace.block_row.clone(), target_after));
        // ---- Nested xref rows -------------------------------------------
        for reference in job.drawing.database.external_references() {
            let Some(old_block) = reference.block else {
                continue;
            };
            let Some(new_block) = block_map.get(&old_block).copied() else {
                continue;
            };
            let name = block_names
                .get(&new_block)
                .cloned()
                .unwrap_or_else(|| xref_block_target_name(&prefix, &reference.name));
            let key = name.to_ascii_lowercase();
            if surviving_xref_names.contains_key(&key) || added_xref_names.contains(&key) {
                return Err(CadError::InvalidInput(format!(
                    "xref.{operation}_xref_collision: nested external-reference row '{name}' \
                     collides with an existing row"
                )));
            }
            added_xref_names.insert(key);
            let before = old_nested_by_name.remove(&name);
            let row = ExternalReference {
                name: name.clone(),
                raw_path: reference.raw_path.clone(),
                resolved_path: reference.resolved_path.clone(),
                block: Some(new_block),
                overlay: reference.overlay,
                depth: reference.depth,
                status: reference.status,
                reason: reference.reason.clone(),
            };
            xref_rows.push((name, before, row));
        }
        // ---- Updated target reference row -------------------------------
        let updated = ExternalReference {
            name: prefix.clone(),
            raw_path: job.new_raw_path.clone(),
            resolved_path: Some(job.resolved_path.clone()),
            block: Some(host_block),
            overlay: job.replace.reference.overlay,
            depth: job.replace.reference.depth,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
        };
        target_references.push((job.replace.reference.clone(), updated));
    }
    let removed_blocks: Vec<(BlockId, BlockRow)> = jobs
        .iter()
        .flat_map(|job| job.replace.owned_block_rows.iter().cloned())
        .filter(|(id, _)| !reused_block_ids.contains(id))
        .collect();
    let removed_layers: Vec<(LayerId, LayerRow)> = jobs
        .iter()
        .flat_map(|job| job.replace.layer_rows.iter().cloned())
        .collect();
    let removed_xref_rows: Vec<(String, ExternalReference)> =
        old_nested_by_name.into_iter().collect();
    Ok(XrefMergeOutcome {
        removed_blocks,
        block_rows,
        target_block_rows,
        entity_rows,
        display_states,
        new_layers,
        removed_layers,
        removed_xref_rows,
        xref_rows,
        target_references,
        diagnostics,
    })
}
