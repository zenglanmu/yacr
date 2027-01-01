// file-size-exempt: single function exceeds the limit; splitting requires refactoring its body
//! Builder-independent runtime xref merge plan.
//!
//! The open-time importer splices a referenced drawing through
//! [`ImporterBuilder`](crate::ImporterBuilder); runtime `-XREF RELOAD` /
//! `-XREF PATH` merge the same referenced [`ImportedDrawing`] into an existing
//! [`DrawingDatabase`](cad_db::DrawingDatabase) without a builder, and
//! `-XREF ATTACH` merges a newly referenced drawing into a fresh xref block
//! plus a model-space placement `INSERT`. This module produces the exact row
//! replacement (fresh ids, namespaced layers/blocks, nested xref rows) and
//! validates the stable refusals before anything mutates:
//!
//! * a referenced drawing with a dynamic block definition is refused
//!   (`xref.<op>_unsupported`);
//! * a namespaced layer colliding with a non-xref host layer is refused
//!   (`xref.<op>_layer_collision`); a locked xref-dependent layer is refused
//!   (`xref.<op>_locked`);
//! * a host xref-dependent layer row is kept unchanged when the drawing's
//!   `VISRETAIN` is true and overwritten in place (same `LayerId`/name) when
//!   false; a non-xref host name is never overwritten, and stale old rows are
//!   reported (referenced retained, unreferenced removed);
//! * a namespaced block or nested xref row name colliding with a surviving
//!   row is refused (`xref.<op>_block_collision` /
//!   `xref.<op>_xref_collision`); for a new attachment the host must not
//!   already have a block or reference row under the requested name;
//! * a nested row with a cycle/depth status was already rejected by the loader.
//!
//! The merge reuses old namespaced `<name>$0$...` block ids and existing host
//! xref-dependent layers (including old owned rows the replace plan scheduled
//! for removal that the source still defines) instead of deleting and
//! recreating them, so one combined batch updates the content atomically.
//! `VISRETAIN` decides whether a reused row keeps its host override or takes
//! the source attributes. Directly referencing top-level `INSERT` instances
//! are never touched by RELOAD/PATH; ATTACH adds one placement `INSERT`
//! carrying the caller's transform (`SemanticGeometry::Insert.transform`, never
//! the xref row); `path_type` is omitted for the legacy `Full` shape. When a
//! job's `xref_override` is true, every merged entity's colour, linetype,
//! lineweight and transparency are treated as ByLayer.

use super::*;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use cad_db::{
    BlockDefinition, BlockMetadata, BlockRow, DbEntity, DbObject, EntityDisplayState,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, LayerRow, XrefPathType,
    XrefReplacePlan,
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
    /// The `path_type` to store on the updated row (`None` keeps the legacy
    /// omitted-key `Full` shape).
    pub path_type: Option<XrefPathType>,
    /// The drawing's `VISRETAIN` value: `true` keeps overrides on existing
    /// host xref-dependent layers across the reload; `false` replaces those
    /// rows' attributes with the referenced drawing's layer attributes while
    /// keeping the host row id and name.
    pub visretain: bool,
    /// The user's `VISRETAINMODE` bitcode (`0..=2047`, initial `0`). Applied
    /// only when `visretain` is `true`: each set bit reloads that one layer
    /// property from the referenced drawing, while every unset bit keeps the
    /// host value. `visretain = false` replaces the whole row regardless.
    pub visretain_mode: u16,
    /// `XREFOVERRIDE`: `true` treats merged entities' visual properties as ByLayer.
    pub xref_override: bool,
}

/// One new attachment request: the parsed referenced drawing plus the placement
/// of its new model-space `INSERT` instance.
pub struct XrefAttachJob {
    /// Reference name and name of the new host xref block.
    pub name: String,
    /// Whether this is an overlay (`OVERLAY`) rather than a regular attachment
    /// (`ATTACH`).
    pub overlay: bool,
    /// The raw path to store on the reference row.
    pub new_raw_path: String,
    /// The lexically normalized path the loader approved.
    pub resolved_path: String,
    /// The `path_type` to store on the new row (`Some(Relative)`/`Some(None)`
    /// written by the command, `None` for the legacy `Full` shape).
    pub path_type: Option<XrefPathType>,
    /// The drawing's `VISRETAIN` value; applied when an attachment reuses an
    /// existing host xref-dependent layer row under the target name.
    pub visretain: bool,
    /// The user's `VISRETAINMODE` bitcode; applied only when `visretain` is
    /// `true` and an existing xref-dependent row is reused.
    pub visretain_mode: u16,
    /// `XREFOVERRIDE`: `true` treats merged entities' visual properties as ByLayer.
    pub xref_override: bool,
    /// The parsed referenced drawing (not yet merged into the host).
    pub drawing: ImportedDrawing,
    /// Host layer for the placement `INSERT`; the caller must pass an existing
    /// host layer id (the planner refuses a missing row before any write).
    pub placement_layer: LayerId,
    /// Placement transform `T(insertion) · Rz(rotation) · S(scale)`. The new
    /// xref block's base point is the origin (the importer does not read the
    /// referenced drawing's `$INSBASE` either), so no separate base translation
    /// is needed here.
    pub placement_transform: Transform3,
}

/// The row changes one runtime merge needs. The application turns this into
/// combined drawing changes, history patches and one `ChangeSet`.
pub struct XrefMergeOutcome {
    /// Old owned namespaced block rows that are not reused and must be deleted.
    pub removed_blocks: Vec<(BlockId, BlockRow)>,
    /// New namespaced block rows (`before == None`) or updated reused block rows.
    /// For ATTACH this also carries the new host xref block row.
    pub block_rows: Vec<(BlockId, Option<BlockRow>, BlockRow)>,
    /// Updated target xref blocks: `(id, before, after)` (RELOAD/PATH only).
    pub target_block_rows: Vec<(BlockId, BlockRow, BlockRow)>,
    /// New member entities (and, for ATTACH, the placement `INSERT`).
    pub entity_rows: Vec<DbEntity>,
    /// Display state (render attributes, empty visibility membership) for each
    /// new entity.
    pub display_states: Vec<(EntityId, EntityDisplayState)>,
    /// New xref-dependent layer rows.
    pub new_layers: Vec<LayerRow>,
    /// Existing host xref-dependent layer rows overwritten in place
    /// (`VISRETAIN = 0`): `(id, before, after)`. The layer id is preserved so
    /// host entities and viewport layer overrides keep referencing the row.
    pub updated_layers: Vec<(LayerId, LayerRow, LayerRow)>,
    /// Old owned xref-dependent layer rows to delete (shared layers are kept
    /// and are not listed here).
    pub removed_layers: Vec<(LayerId, LayerRow)>,
    /// Old nested xref rows that disappear entirely.
    pub removed_xref_rows: Vec<(String, ExternalReference)>,
    /// New/updated nested xref rows (and, for ATTACH, the new target row):
    /// `before == None` inserts, `before == Some(_)` updates.
    pub xref_rows: Vec<(String, Option<ExternalReference>, ExternalReference)>,
    /// Target reference rows updated in place: `(before, after)` (RELOAD/PATH
    /// only).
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

struct PlacementInsert {
    layer: LayerId,
    transform: Transform3,
}

/// One internal merge target: the common fields RELOAD/PATH and ATTACH share.
struct MergeJobCore<'a> {
    prefix: &'a str,
    /// Existing target block id (RELOAD/PATH), or `None` to allocate a new
    /// xref block id for ATTACH.
    host_block: Option<BlockId>,
    /// Existing host block row (RELOAD/PATH) or `None` for a new attachment.
    host_block_before: Option<BlockRow>,
    /// The target block's metadata after the merge.
    host_block_metadata: Option<BlockMetadata>,
    /// Existing target reference row (RELOAD/PATH) or `None` for ATTACH.
    reference_before: Option<&'a ExternalReference>,
    overlay: bool,
    depth: u32,
    drawing: &'a ImportedDrawing,
    new_raw_path: &'a str,
    resolved_path: &'a str,
    path_type: Option<XrefPathType>,
    visretain: bool,
    visretain_mode: u16,
    xref_override: bool,
    owned_block_rows: &'a [(BlockId, BlockRow)],
    layer_rows: &'a [(LayerId, LayerRow)],
    nested_xref_rows: &'a [(String, ExternalReference)],
    placement: Option<PlacementInsert>,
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
    let cores: Vec<MergeJobCore<'_>> = jobs
        .iter()
        .map(|job| MergeJobCore {
            prefix: &job.replace.reference.name,
            host_block: Some(job.replace.block_id),
            host_block_before: Some(job.replace.block_row.clone()),
            host_block_metadata: job.replace.block_row.metadata.clone(),
            reference_before: Some(&job.replace.reference),
            overlay: job.replace.reference.overlay,
            depth: job.replace.reference.depth,
            drawing: &job.drawing,
            new_raw_path: &job.new_raw_path,
            resolved_path: &job.resolved_path,
            path_type: job.path_type,
            visretain: job.visretain,
            visretain_mode: job.visretain_mode,
            xref_override: job.xref_override,
            owned_block_rows: &job.replace.owned_block_rows,
            layer_rows: &job.replace.layer_rows,
            nested_xref_rows: &job.replace.nested_xref_rows,
            placement: None,
        })
        .collect();
    plan_merge_core(host, operation, &cores)
}

/// Plan the merge of one or more new external-reference attachments into
/// `host`: a fresh `<name>` xref block, namespaced layers/blocks/members, the
/// new external-reference row and one model-space placement `INSERT` per job.
///
/// All refusals happen before any row is produced, exactly like
/// [`plan_xref_merge`]. No minor bump is needed: the new row uses the existing
/// `tables/xrefs.json` shape and the placement lives in the `INSERT` transform.
pub fn plan_xref_attach(
    host: &cad_db::DrawingDatabase,
    operation: &str,
    jobs: &[XrefAttachJob],
) -> cad_domain::CadResult<XrefMergeOutcome> {
    let cores: Vec<MergeJobCore<'_>> = jobs
        .iter()
        .map(|job| MergeJobCore {
            prefix: &job.name,
            host_block: None,
            host_block_before: None,
            host_block_metadata: Some(BlockMetadata {
                name: job.name.clone(),
                // The referenced drawing's `$INSBASE` is not read by this build;
                // the new xref block base point is the origin, matching the
                // open-time splice's default block metadata.
                base_point: Point3::default(),
            }),
            reference_before: None,
            overlay: job.overlay,
            depth: 0,
            drawing: &job.drawing,
            new_raw_path: &job.new_raw_path,
            resolved_path: &job.resolved_path,
            path_type: job.path_type,
            visretain: job.visretain,
            visretain_mode: job.visretain_mode,
            xref_override: job.xref_override,
            owned_block_rows: &[],
            layer_rows: &[],
            nested_xref_rows: &[],
            placement: Some(PlacementInsert {
                layer: job.placement_layer,
                transform: job.placement_transform,
            }),
        })
        .collect();
    plan_merge_core(host, operation, &cores)
}

fn plan_merge_core(
    host: &cad_db::DrawingDatabase,
    operation: &str,
    jobs: &[MergeJobCore<'_>],
) -> cad_domain::CadResult<XrefMergeOutcome> {
    use cad_domain::CadError;
    // Dynamic block definitions cannot be created by the runtime combined path.
    for job in jobs {
        let name = job.prefix;
        if job
            .drawing
            .database
            .blocks()
            .any(|block| block.dynamic_visibility.is_some())
        {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_unsupported: external reference '{name}' contains a dynamic \
                 block definition; runtime attach/reload/path cannot create dynamic visibility, \
                 so nothing was changed"
            )));
        }
    }
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut removed_block_ids: BTreeSet<BlockId> = BTreeSet::new();
    let mut removed_layer_ids: BTreeSet<LayerId> = BTreeSet::new();
    let mut old_blocks_by_name: BTreeMap<String, (BlockId, BlockRow)> = BTreeMap::new();
    let mut old_nested_by_name: BTreeMap<String, ExternalReference> = BTreeMap::new();
    for job in jobs {
        for (id, row) in job.owned_block_rows {
            removed_block_ids.insert(*id);
            let key = row
                .metadata
                .as_ref()
                .map(|metadata| metadata.name.trim().to_ascii_lowercase())
                .unwrap_or_default();
            old_blocks_by_name.entry(key).or_insert((*id, row.clone()));
        }
        for (id, _) in job.layer_rows {
            removed_layer_ids.insert(*id);
        }
        for (name, row) in job.nested_xref_rows {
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
        surviving_xref_names.insert(reference.name.to_ascii_lowercase(), reference.name.clone());
    }
    // A new attachment must not reuse the name of a surviving block or
    // external-reference row: the xref block and the row share the requested
    // name, and either collision would leave two rows claiming it.
    for job in jobs {
        if job.reference_before.is_some() {
            continue;
        }
        let trimmed = job.prefix.trim();
        if trimmed.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_name_empty: -XREF {} needs a non-empty reference name",
                operation.to_ascii_uppercase()
            )));
        }
        let key = trimmed.to_ascii_lowercase();
        if surviving_block_names.contains_key(&key) {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_block_collision: this drawing already has a block named \
                 '{trimmed}'; a new external reference would collide with it"
            )));
        }
        if surviving_xref_names.contains_key(&key) {
            return Err(CadError::InvalidInput(format!(
                "xref.{operation}_xref_collision: this drawing already has an external reference \
                 named '{trimmed}'"
            )));
        }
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
    // The placement INSERT goes one past the highest model-space draw order,
    // matching the shared new-entity create funnel.
    let mut placement_order = host
        .entities()
        .filter(|entity| entity.space == SpaceId::Model)
        .map(|entity| entity.draw_order)
        .max()
        .map(|order| order.saturating_add(1))
        .unwrap_or(0);
    let mut reused_block_ids: BTreeSet<BlockId> = BTreeSet::new();
    let mut added_block_names: BTreeSet<String> = BTreeSet::new();
    let mut added_xref_names: BTreeSet<String> = BTreeSet::new();
    let mut block_rows: Vec<(BlockId, Option<BlockRow>, BlockRow)> = Vec::new();
    let mut target_block_rows: Vec<(BlockId, BlockRow, BlockRow)> = Vec::new();
    let mut entity_rows: Vec<DbEntity> = Vec::new();
    let mut display_states: Vec<(EntityId, EntityDisplayState)> = Vec::new();
    let mut new_layers: Vec<LayerRow> = Vec::new();
    let mut updated_layers: Vec<(LayerId, LayerRow, LayerRow)> = Vec::new();
    let mut reused_old_layer_ids: BTreeSet<LayerId> = BTreeSet::new();
    let mut xref_rows: Vec<(String, Option<ExternalReference>, ExternalReference)> = Vec::new();
    let mut target_references: Vec<(ExternalReference, ExternalReference)> = Vec::new();

    for job in jobs {
        let prefix = job.prefix.to_string();
        let host_block = match job.host_block {
            Some(id) => id,
            None => {
                let id = BlockId(alloc.next_block);
                alloc.next_block += 1;
                id
            }
        };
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
        let mut source_layer_keys: BTreeSet<String> = BTreeSet::new();
        let mut old_owned_layers_by_key: BTreeMap<String, (LayerId, LayerRow)> = BTreeMap::new();
        for (id, row) in job.layer_rows {
            old_owned_layers_by_key.insert(
                row.layer.name.trim().to_ascii_lowercase(),
                (*id, row.clone()),
            );
        }
        let mut layer_map: HashMap<LayerId, LayerId> = HashMap::new();
        for layer in job.drawing.database.layers() {
            let target_name = xref_layer_target_name(&prefix, &layer.name);
            let key = target_name.trim().to_ascii_lowercase();
            source_layer_keys.insert(key.clone());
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
                let existing_layer = host.layer(existing).cloned().ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "xref.{operation}_layer_missing: xref-dependent layer \
                         '{target_name}' ({existing:?}) does not exist in this drawing"
                    ))
                })?;
                let before = LayerRow {
                    layer: existing_layer,
                    attributes,
                };
                let source_attributes = job.drawing.database.layer_attributes(layer.id);
                let (after, kind) = plan_existing_xref_layer(
                    existing,
                    &before,
                    layer,
                    &source_attributes,
                    job.visretain,
                    job.visretain_mode,
                );
                if let Some(after) = after {
                    updated_layers.push((existing, before, after));
                }
                diagnostics.push(existing_layer_diagnostic(
                    kind,
                    &prefix,
                    &layer.name,
                    &target_name,
                    existing.0,
                    job.visretain_mode,
                ));
                existing
            } else if let Some((existing, old_row)) = old_owned_layers_by_key.get(&key).cloned() {
                // The replace plan scheduled this old xref-dependent row for
                // removal, but the reloaded drawing still defines the same
                // namespaced layer: reuse the row (and its id) instead of
                // deleting and recreating it.
                reused_old_layer_ids.insert(existing);
                let source_attributes = job.drawing.database.layer_attributes(layer.id);
                let (after, kind) = plan_existing_xref_layer(
                    existing,
                    &old_row,
                    layer,
                    &source_attributes,
                    job.visretain,
                    job.visretain_mode,
                );
                if let Some(after) = after {
                    updated_layers.push((existing, old_row, after));
                }
                diagnostics.push(existing_layer_diagnostic(
                    kind,
                    &prefix,
                    &layer.name,
                    &target_name,
                    existing.0,
                    job.visretain_mode,
                ));
                layer_names.insert(key, existing);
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
        // Stale old layers: the replacement deletes unreferenced owned rows;
        // a surviving row still referenced by host content or a viewport
        // override is retained and reported, never silently deleted or
        // overwritten (there is no source layer to overwrite it from).
        for (id, row) in job.layer_rows {
            let key = row.layer.name.trim().to_ascii_lowercase();
            if source_layer_keys.contains(&key) {
                continue;
            }
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.layer_stale_removed".into(),
                message: format!(
                    "external reference '{prefix}' no longer defines layer '{}'; the \
                     unreferenced xref-dependent layer '{}' ({id:?}) is removed",
                    row.layer.name, row.layer.name
                ),
            });
        }
        for layer in host.layers() {
            if removed_layer_ids.contains(&layer.id) {
                continue;
            }
            if !host.layer_attributes(layer.id).xref_dependent {
                continue;
            }
            if !layer.name.starts_with(&format!("{prefix}|")) {
                continue;
            }
            if source_layer_keys.contains(&layer.name.trim().to_ascii_lowercase()) {
                continue;
            }
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.layer_stale_retained".into(),
                message: format!(
                    "external reference '{prefix}' no longer defines a source layer for \
                     xref-dependent layer '{}'; the row is kept because host content or a \
                     viewport override still references it",
                    layer.name
                ),
            });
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
            let (new_id, before) = if let Some((reused, old_row)) =
                old_blocks_by_name.get(&key).cloned()
            {
                if !reused_block_ids.insert(reused) {
                    return Err(CadError::InvalidInput(format!(
                        "xref.{operation}_block_collision: two referenced blocks map to the \
                             same namespaced block name '{target_name}'"
                    )));
                }
                (reused, Some(old_row))
            } else {
                if surviving_block_names.contains_key(&key) || added_block_names.contains(&key) {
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
            let mut attributes = job.drawing.database.entity_render_attributes(old_id);
            cad_db::apply_xref_override(&mut attributes, job.xref_override);
            display_states.push((
                new_id,
                EntityDisplayState {
                    attributes,
                    visibility: Default::default(),

                    construct_line: None,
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
        // ---- Placement INSERT (ATTACH only) -----------------------------
        if let Some(placement) = &job.placement {
            if !host.layers().any(|layer| layer.id == placement.layer) {
                return Err(CadError::InvalidInput(format!(
                    "xref.{operation}_placement_layer_missing: external reference '{prefix}' \
                     placement layer {} does not exist in this drawing",
                    placement.layer.0
                )));
            }
            let new_id = EntityId(alloc.next_entity);
            let new_object = ObjectId(alloc.next_object);
            alloc.next_entity += 1;
            alloc.next_object += 1;
            let entity = DbEntity {
                object: DbObject {
                    id: new_object,
                    type_key: "AcDbBlockReference".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: placement.layer,
                space: SpaceId::Model,
                geometry: SemanticGeometry::Insert {
                    block: host_block,
                    transform: placement.transform,
                    attributes: Vec::new(),
                },
                draw_order: placement_order,
            };
            placement_order = placement_order.saturating_add(1);
            display_states.push((
                new_id,
                EntityDisplayState {
                    attributes: Default::default(),
                    visibility: Default::default(),

                    construct_line: None,
                },
            ));
            entity_rows.push(entity);
        }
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
            metadata: job.host_block_metadata.clone(),
        };
        match &job.host_block_before {
            Some(before) => target_block_rows.push((host_block, before.clone(), target_after)),
            None => block_rows.push((host_block, None, target_after)),
        }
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
                path_type: reference.path_type,
            };
            xref_rows.push((name, before, row));
        }
        // ---- New/updated target reference row ---------------------------
        let updated = ExternalReference {
            name: prefix.clone(),
            raw_path: job.new_raw_path.to_string(),
            resolved_path: Some(job.resolved_path.to_string()),
            block: Some(host_block),
            overlay: job.overlay,
            depth: job.depth,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
            path_type: job.path_type,
        };
        match job.reference_before {
            Some(before) => target_references.push((before.clone(), updated)),
            None => xref_rows.push((prefix.clone(), None, updated)),
        }
    }
    let removed_blocks: Vec<(BlockId, BlockRow)> = jobs
        .iter()
        .flat_map(|job| job.owned_block_rows.iter().cloned())
        .filter(|(id, _)| !reused_block_ids.contains(id))
        .collect();
    let removed_layers: Vec<(LayerId, LayerRow)> = jobs
        .iter()
        .flat_map(|job| job.layer_rows.iter().cloned())
        .filter(|(id, _)| !reused_old_layer_ids.contains(id))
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
        updated_layers,
        removed_layers,
        removed_xref_rows,
        xref_rows,
        target_references,
        diagnostics,
    })
}

/// What happened to one reused xref-dependent layer row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExistingXrefLayerKind {
    /// `VISRETAIN = 1` with `VISRETAINMODE = 0`: the host row wins unchanged.
    Collision,
    /// `VISRETAIN = 0`: the whole row takes the referenced layer's properties.
    Replaced,
    /// `VISRETAIN = 1` with selected `VISRETAINMODE` bits: only the selected
    /// properties take the referenced layer's values.
    Reloaded,
}

/// Compute the in-place row for one reused xref-dependent layer.
///
/// Returns the replacement row only when the row actually changes; the host
/// `LayerId` and name are always kept. `visible` follows `On/Off` and
/// `Freeze/Thaw` when either bit reloads, otherwise the host row's own
/// visibility is preserved.
fn plan_existing_xref_layer(
    existing: LayerId,
    before: &LayerRow,
    source_layer: &Layer,
    source_attributes: &LayerAttributes,
    visretain: bool,
    visretain_mode: u16,
) -> (Option<LayerRow>, ExistingXrefLayerKind) {
    if !visretain {
        let mut attributes = source_attributes.clone();
        attributes.xref_dependent = true;
        let after = LayerRow {
            layer: Layer {
                id: existing,
                name: before.layer.name.clone(),
                visible: source_layer.visible,
            },
            attributes,
        };
        let changed = after != *before;
        return (changed.then_some(after), ExistingXrefLayerKind::Replaced);
    }
    if visretain_mode == 0 {
        return (None, ExistingXrefLayerKind::Collision);
    }
    let (attributes, visible) = cad_db::merge_xref_layer_attributes(
        &before.attributes,
        before.layer.visible,
        source_attributes,
        visretain_mode,
    );
    let after = LayerRow {
        layer: Layer {
            id: existing,
            name: before.layer.name.clone(),
            visible,
        },
        attributes,
    };
    let changed = after != *before;
    (changed.then_some(after), ExistingXrefLayerKind::Reloaded)
}

/// The stable diagnostic for one reused xref-dependent layer row.
fn existing_layer_diagnostic(
    kind: ExistingXrefLayerKind,
    prefix: &str,
    source_name: &str,
    target_name: &str,
    layer_id: u128,
    visretain_mode: u16,
) -> Diagnostic {
    match kind {
        ExistingXrefLayerKind::Collision => Diagnostic {
            object: None,
            code: "import.xref_layer_collision".into(),
            message: format!(
                "xref '{prefix}' layer '{source_name}' reuses the existing xref-dependent layer \
                 '{target_name}'; the host layer attributes win"
            ),
        },
        ExistingXrefLayerKind::Replaced => Diagnostic {
            object: None,
            code: "import.xref_layer_replaced".into(),
            message: format!(
                "xref '{prefix}' layer '{source_name}': VISRETAIN is 0, so the referenced \
                 layer's attributes replace the host override on xref-dependent layer \
                 '{target_name}' (layer id {layer_id} is kept)"
            ),
        },
        ExistingXrefLayerKind::Reloaded => Diagnostic {
            object: None,
            code: "import.xref_layer_reloaded".into(),
            message: format!(
                "xref '{prefix}' layer '{source_name}': VISRETAIN is 1 and VISRETAINMODE is \
                 {visretain_mode}, so the selected properties are reloaded from the referenced \
                 layer while unselected properties keep the host values on xref-dependent layer \
                 '{target_name}' (layer id {layer_id} is kept)"
            ),
        },
    }
}
