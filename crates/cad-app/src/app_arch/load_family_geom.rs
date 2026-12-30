//! `LOADFAMILYGEOM <path.rfa|.rvt>`: load one Revit family/model file's
//! **real geometry** into the current drawing as a **local block definition**
//! plus one model-space placement `INSERT` (no external-reference row).
//!
//! The command is deliberately split into two independently testable halves:
//!
//! 1. **payload + RVT import** — validate the host-supplied path (trimmed,
//!    non-empty, no control characters, `.rfa`/`.rvt` extension, case
//!    insensitive; `loadfamilygeom.path`), refuse empty bytes
//!    (`loadfamilygeom.payload`) and bytes over the `ImportLimits` file budget
//!    (`loadfamilygeom.import`), then call `cad_connector_rvt::RvtImporter` on
//!    the *provided* bytes. The command never opens the path: the host owns the
//!    file read. Every importer refusal (corrupt container, release without a
//!    reader, upstream limits, geometry-less scaffold, ...) is wrapped as
//!    `loadfamilygeom.import: ...` with the upstream refusal text kept verbatim,
//!    so `import.rvt.no_geometry` and its explanation survive. A readable
//!    PartAtom family whose importer result is *success with zero entities* is
//!    refused as `loadfamilygeom.no_geometry: import.rvt.no_geometry: ...` and
//!    never becomes an empty block.
//! 2. **local block merge** — a successful import with geometry is merged into
//!    the host drawing without registering an external reference:
//!    * every source layer is reused by name when the host already has it;
//!      a missing source layer becomes a new local (non-xref-dependent) layer
//!      with its source attributes;
//!    * every model-space source entity becomes a fresh host entity in
//!      `SpaceId::Block(<new block>)` with a fresh id/object id and its render
//!      attributes preserved;
//!    * the new block definition is `FAMILY_<stem>` (sanitised, `_2`/`_3`/...
//!      on collision, and never a name an xref row or block already uses) and
//!      one identity placement `INSERT` lands in model space on host layer `0`;
//!    * the whole write is one combined batch: one revision, one `ChangeSet`,
//!      one undo step that removes the placement INSERT, the member entities,
//!      the new block and the new layers together; redo restores them.
//!
//! # Honest limits
//!
//! * The RVT decode/merge runs synchronously on the host-read payload, bounded
//!   by the importer's `ImportLimits` (and the host's 1 MiB named-file read
//!   budget); a refusal writes nothing.
//! * The import runs on the *family template / project* geometry the RVT
//!   adapter exposes. That adapter's own completeness/diagnostics are forwarded
//!   verbatim (preview geometry, unverified release, ...); this command does not
//!   upgrade them.
//! * Source paper-space entities (an RVT import has none) are not merged and
//!   are reported as `loadfamilygeom.paper_skipped`; a source with nested block
//!   definitions, block-space content or block references is refused by name
//!   (`loadfamilygeom.blocks_unsupported`) instead of aliasing host block ids.
//! * The local block merge copies geometry, layers, blocks and render
//!   attributes only. Source BIM element/definition/relation rows, textures,
//!   constraint rows and vendor records are counted and reported as
//!   `loadfamilygeom.side_tables_not_merged` when present; they are not carried
//!   over.
//! * No new persisted table and no `.ymodel` format-minor change: the block,
//!   layer and entity rows already exist.

#![allow(unused_imports, unused_macros)]

use super::*;

use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use crate::command_payload::LoadFamilyGeomCommand;
use cad_connector_core::ImportedDrawing;
use cad_db::{
    BlockDefinition, BlockMetadata, BlockPatch, BlockRow, DbEntity, DbObject, DrawingDatabase,
    EntityDisplayState, Layer, LayerPatch, LayerRow, ILLEGAL_LAYER_NAME_CHARS,
};
use cad_domain::{
    BlockId, CadError, CadResult, DatabaseId, Diagnostic, EntityId, LayerId, ObjectId, Point3,
    Revision, SemanticGeometry, SpaceId, Transform3,
};
use cad_history::{DrawingPatch, DrawingUndoRecord};
use std::collections::HashMap;
use std::sync::Arc;

impl Application {
    /// `LOADFAMILYGEOM <path.rfa|.rvt>`: import one family/model file's real
    /// geometry into the current document as a local block.
    pub(crate) fn load_family_geom(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
        payload: &LoadFamilyGeomCommand,
    ) -> CadResult<CommandOutcome> {
        // A wrong payload shape is refused by name before any read/write; the
        // dispatch layer also guards this, and the explicit check keeps a direct
        // call honest.
        let CommandPayload::LoadFamilyGeom(command_payload) = &command.payload else {
            return Err(CadError::InvalidInput(
                "loadfamilygeom.payload: LOADFAMILYGEOM needs a LoadFamilyGeom payload".into(),
            ));
        };
        if command_payload != payload {
            return Err(CadError::InvalidInput(
                "loadfamilygeom.payload: the LoadFamilyGeom payload does not match the \
                 command's payload; nothing was loaded"
                    .into(),
            ));
        }

        let path = validate_load_family_geom_path(&payload.path)?;
        if payload.bytes.is_empty() {
            return Err(CadError::InvalidInput(
                "loadfamilygeom.payload: LOADFAMILYGEOM needs non-empty .rfa/.rvt file bytes; \
                 the host reads the file and this command never touches the filesystem"
                    .into(),
            ));
        }
        let limits = cad_connector_core::ImportLimits::default();
        if payload.bytes.len() > limits.max_file_bytes {
            return Err(CadError::InvalidInput(format!(
                "loadfamilygeom.import: the Revit family/model file is {} bytes, over the {} \
                 byte import limit; nothing was loaded",
                payload.bytes.len(),
                limits.max_file_bytes
            )));
        }

        #[cfg(feature = "formats-rvt")]
        {
            self.load_family_geom_bytes(command, path, payload.bytes.clone(), limits)
        }
        #[cfg(not(feature = "formats-rvt"))]
        {
            let _ = (command, path, limits);
            Err(CadError::Unsupported(
                "unsupported-runtime: loadfamilygeom: this build has no RVT reader; \
                 LOADFAMILYGEOM loads nothing"
                    .into(),
            ))
        }
    }
}

#[cfg(feature = "formats-rvt")]
impl Application {
    /// Decode the host-supplied RVT bytes with the RVT connector, then merge the
    /// resulting drawing as one local block definition.
    fn load_family_geom_bytes(
        &mut self,
        command: &Command,
        path: String,
        bytes: Vec<u8>,
        limits: cad_connector_core::ImportLimits,
    ) -> CadResult<CommandOutcome> {
        use cad_connector_core::{ImportRequest, Importer};

        let request = ImportRequest {
            document: command.document,
            // The imported drawing's own database id is replaced by the host
            // merge; `DatabaseId(1)` matches the host open path.
            database: DatabaseId(1),
            bytes: Arc::from(bytes.into_boxed_slice()),
            limits,
            generation: 0,
            xref: None,
        };
        let imported = cad_connector_rvt::RvtImporter::new()
            .import(&request, &|| false)
            .map_err(load_family_geom_import_error)?;
        // The RVT adapter already refuses a geometry-less decode, but a family
        // metadata-only result is a documented *success* shape with zero
        // entities. Loading that as an empty block would be a silent empty
        // success, so it is refused here with the upstream no-geometry code.
        if imported.database.entities().next().is_none() {
            let codes = diagnostic_codes(&imported.report.diagnostics);
            return Err(CadError::Unsupported(format!(
                "loadfamilygeom.no_geometry: {}: the RVT importer returned no drawable entity \
                 for '{path}' (a metadata-only PartAtom or geometry-less scaffold result is a \
                 refusal, not an empty family block); importer diagnostics: {codes}",
                cad_connector_rvt::NO_GEOMETRY
            )));
        }
        self.load_family_geom_imported(command, &path, imported)
    }
}

#[cfg(any(feature = "formats-rvt", test))]
impl Application {
    /// Merge one already-imported drawing into the current drawing as a local
    /// block definition plus one model-space placement `INSERT`.
    ///
    /// The RVT command path calls this only after the importer produced real
    /// geometry. It is crate-visible so contract tests can exercise the block
    /// merge and one-step undo with a synthetic [`ImportedDrawing`] (the
    /// repository has no redistributable RVT family fixture with geometry).
    ///
    /// Every refusal (zero entities, nested blocks, a missing host layer `0`,
    /// any combined-batch validation) happens before the combined batch is
    /// staged, so a failed call leaves the drawing, revision and undo history
    /// untouched.
    pub(crate) fn load_family_geom_imported(
        &mut self,
        command: &Command,
        path: &str,
        imported: ImportedDrawing,
    ) -> CadResult<CommandOutcome> {
        let imported_entity_count = imported.database.entities().count();
        let import_codes = diagnostic_codes(&imported.report.diagnostics);
        if imported_entity_count == 0 {
            return Err(CadError::Unsupported(format!(
                "loadfamilygeom.no_geometry: {}: the importer returned no drawable entity for \
                 '{path}' (a metadata-only PartAtom or geometry-less scaffold result is a \
                 refusal, not an empty family block); importer diagnostics: {import_codes}",
                cad_connector_rvt::NO_GEOMETRY
            )));
        }

        let drawing = document_drawing(self, command)?.as_ref().clone();
        let placement_layer = drawing.layer_id_by_name("0").ok_or_else(|| {
            CadError::InvalidInput(
                "loadfamilygeom.host: the host drawing has no layer '0' to place the family \
                 geometry on; nothing was loaded"
                    .into(),
            )
        })?;

        // Nested block definitions / block-space content / block references are
        // refused instead of being copied with unremapped block ids (which could
        // alias an unrelated host block). The RVT adapter emits none of these.
        let source_block_count = imported.database.blocks().count();
        let has_block_content = source_block_count > 0
            || imported.database.entities().any(|entity| {
                matches!(entity.space, SpaceId::Block(_))
                    || geometry_references_block(&entity.geometry)
            });
        if has_block_content {
            return Err(CadError::Unsupported(format!(
                "loadfamilygeom.blocks_unsupported: the source drawing carries {source_block_count} \
                 nested block definition(s) or block reference(s); LOADFAMILYGEOM loads \
                 model-space geometry into one local block and does not merge nested block \
                 definitions; nothing was loaded"
            )));
        }

        let import_diagnostics: Vec<Diagnostic> = imported
            .report
            .diagnostics
            .iter()
            .map(|diagnostic| Diagnostic {
                // The imported database's object ids are foreign to the host;
                // keep the stable code/message, drop the stale id.
                object: None,
                code: diagnostic.code.clone(),
                message: diagnostic.message.clone(),
            })
            .collect();

        let name = unique_family_block_name(&drawing, path);
        let block_id = BlockId(drawing.next_block_id().0);
        let next_entity = drawing.next_entity_id().0;
        let next_object = drawing
            .entities()
            .map(|entity| entity.object.id.0.saturating_add(1))
            .max()
            .unwrap_or(1)
            .max(next_entity)
            .max(1);
        let mut alloc = IdAlloc {
            next_entity,
            next_object,
            next_layer: drawing.next_layer_id().0,
        };

        let mut merge_diagnostics: Vec<Diagnostic> = Vec::new();
        // ---- Layers -----------------------------------------------------
        let host_layers: Vec<(String, LayerId)> = drawing
            .layers()
            .map(|layer| (layer.name.trim().to_ascii_lowercase(), layer.id))
            .collect();
        let mut layer_map: HashMap<LayerId, LayerId> = HashMap::new();
        let mut new_layers: Vec<LayerRow> = Vec::new();
        let mut new_layer_names: Vec<(String, LayerId)> = Vec::new();
        let mut fallback_layers: Vec<String> = Vec::new();
        for layer in imported.database.layers() {
            let trimmed = layer.name.trim();
            let key = trimmed.to_ascii_lowercase();
            let existing = host_layers
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, id)| *id)
                .or_else(|| {
                    new_layer_names
                        .iter()
                        .find(|(name, _)| *name == key)
                        .map(|(_, id)| *id)
                });
            let target = if let Some(id) = existing {
                id
            } else {
                let legal = !trimmed.is_empty()
                    && !trimmed
                        .chars()
                        .any(|c| c.is_control() || ILLEGAL_LAYER_NAME_CHARS.contains(&c));
                if legal {
                    let id = LayerId(alloc.next_layer);
                    alloc.next_layer += 1;
                    let mut attributes = imported.database.layer_attributes(layer.id);
                    attributes.xref_dependent = false;
                    new_layer_names.push((key, id));
                    new_layers.push(LayerRow {
                        layer: Layer {
                            id,
                            name: trimmed.to_string(),
                            visible: layer.visible,
                        },
                        attributes,
                    });
                    id
                } else {
                    fallback_layers.push(layer.name.clone());
                    placement_layer
                }
            };
            layer_map.insert(layer.id, target);
        }
        if !fallback_layers.is_empty() {
            merge_diagnostics.push(Diagnostic {
                object: None,
                code: "loadfamilygeom.layer_fallback".into(),
                message: format!(
                    "LOADFAMILYGEOM: source layer name(s) {:?} cannot be created as a local \
                     layer; their entities use the host layer '0' instead",
                    fallback_layers
                ),
            });
        }

        // ---- Members in the new local block ------------------------------
        let mut members: Vec<(i64, EntityId)> = Vec::new();
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut entity_patches: Vec<DrawingPatch> = Vec::new();
        let mut display_changes: Vec<(EntityId, Option<EntityDisplayState>)> = Vec::new();
        let mut objects: Vec<ObjectId> = Vec::new();
        let mut skipped_paper = 0usize;
        let mut hidden_dropped = 0usize;
        for entity in imported.database.entities() {
            if matches!(entity.space, SpaceId::Paper(_)) {
                skipped_paper += 1;
                continue;
            }
            let old_id = entity.id;
            let new_id = EntityId(alloc.next_entity);
            let new_object = ObjectId(alloc.next_object);
            alloc.next_entity += 1;
            alloc.next_object += 1;
            let layer = layer_map
                .get(&entity.layer)
                .copied()
                .unwrap_or(placement_layer);
            let new_entity = DbEntity {
                object: DbObject {
                    id: new_object,
                    type_key: entity.object.type_key.clone(),
                    revision: entity.object.revision,
                    source_handle: entity.object.source_handle.clone(),
                },
                id: new_id,
                layer,
                space: SpaceId::Block(block_id),
                geometry: entity.geometry.clone(),
                draw_order: entity.draw_order,
            };
            if imported.database.entity_hidden(old_id) {
                hidden_dropped += 1;
            }
            let attributes = imported.database.entity_render_attributes(old_id);
            let state = EntityDisplayState {
                attributes,
                visibility: Default::default(),
            };
            members.push((new_entity.draw_order, new_id));
            entity_changes.push((new_id, Some(new_entity.clone())));
            display_changes.push((new_id, Some(state.clone())));
            entity_patches.push(DrawingPatch {
                id: new_id,
                before: None,
                after: Some(new_entity),
                before_state: None,
                after_state: Some(state),
            });
            objects.push(new_object);
        }
        if members.is_empty() {
            return Err(CadError::Unsupported(format!(
                "loadfamilygeom.no_geometry: {}: the importer returned {imported_entity_count} \
                 entity row(s) but none in model space for '{path}'; a paper-only or block-only \
                 source is not a family geometry load",
                cad_connector_rvt::NO_GEOMETRY
            )));
        }
        if skipped_paper > 0 {
            merge_diagnostics.push(Diagnostic {
                object: None,
                code: "loadfamilygeom.paper_skipped".into(),
                message: format!(
                    "LOADFAMILYGEOM: {skipped_paper} paper-space source entity row(s) were not \
                     loaded (family geometry is model-space content)"
                ),
            });
        }
        if hidden_dropped > 0 {
            merge_diagnostics.push(Diagnostic {
                object: None,
                code: "loadfamilygeom.hidden_dropped".into(),
                message: format!(
                    "LOADFAMILYGEOM: {hidden_dropped} source-hidden entity row(s) lost their \
                     baked hidden flag in the local block merge"
                ),
            });
        }
        members.sort_by_key(|(order, id)| (*order, id.0));
        let member_ids: Vec<EntityId> = members.into_iter().map(|(_, id)| id).collect();
        let member_count = member_ids.len();

        // ---- Placement INSERT -------------------------------------------
        let placement_order = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let placement_id = EntityId(alloc.next_entity);
        let placement_object = ObjectId(alloc.next_object);
        alloc.next_entity += 1;
        alloc.next_object += 1;
        let placement_entity = DbEntity {
            object: DbObject {
                id: placement_object,
                type_key: "AcDbBlockReference".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: placement_id,
            layer: placement_layer,
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: block_id,
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            draw_order: placement_order,
        };
        let placement_state = EntityDisplayState {
            attributes: Default::default(),
            visibility: Default::default(),
        };
        entity_changes.push((placement_id, Some(placement_entity.clone())));
        display_changes.push((placement_id, Some(placement_state.clone())));
        entity_patches.push(DrawingPatch {
            id: placement_id,
            before: None,
            after: Some(placement_entity),
            before_state: None,
            after_state: Some(placement_state),
        });
        objects.push(placement_object);

        // ---- Block row ---------------------------------------------------
        let block_row = BlockRow {
            definition: BlockDefinition {
                id: block_id,
                entities: member_ids,
                dynamic_visibility: None,
            },
            metadata: Some(BlockMetadata {
                name: name.clone(),
                base_point: Point3::default(),
            }),
        };

        // ---- Side tables not carried over --------------------------------
        let unmerged_bim_rows = imported.database.bim_elements().len()
            + imported.database.bim_definitions().len()
            + imported.database.bim_relations().len();
        let unmerged_textures = imported.database.textures().count();
        let unmerged_constraints = imported.constraint_rows.len();
        let unmerged_vendor_records = imported.vendor_records.len();
        if unmerged_bim_rows > 0
            || unmerged_textures > 0
            || unmerged_constraints > 0
            || unmerged_vendor_records > 0
        {
            merge_diagnostics.push(Diagnostic {
                object: None,
                code: "loadfamilygeom.side_tables_not_merged".into(),
                message: format!(
                    "LOADFAMILYGEOM: the family/model source also carried {unmerged_bim_rows} BIM \
                     row(s), {unmerged_textures} texture(s), {unmerged_constraints} constraint \
                     row(s) and {unmerged_vendor_records} vendor record(s) that the local block \
                     merge does not copy; the loaded geometry, block and layers are real, these \
                     side tables are not loaded"
                ),
            });
        }

        // ---- One combined batch ------------------------------------------
        let label = "LOADFAMILYGEOM";
        let transaction = next_transaction_id();
        let block_changes = vec![(block_id, Some(block_row.clone()))];
        let block_patches = vec![BlockPatch {
            id: block_id,
            before: None,
            after: Some(block_row),
        }];
        let layer_changes: Vec<(LayerId, Option<LayerRow>)> = new_layers
            .iter()
            .map(|row| (row.layer.id, Some(row.clone())))
            .collect();
        let layer_patches: Vec<LayerPatch> = new_layers
            .into_iter()
            .map(|row| LayerPatch {
                id: row.layer.id,
                before: None,
                after: Some(row),
            })
            .collect();
        let mut candidate = drawing;
        let change_set = candidate.apply_drawing_changes_with_blocks_display_and_layers(
            label,
            transaction,
            &block_changes,
            entity_changes,
            &display_changes,
            &layer_changes,
        )?;
        let record = DrawingUndoRecord {
            transaction,
            label: label.to_string(),
            patches: entity_patches,
            block_patches,
            layer_patches,
            layout_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            merge_key: None,
        };
        self.history
            .entry(command.document)
            .or_default()
            .record_drawing(record)?;
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);

        let mut diagnostics: Vec<Diagnostic> = import_diagnostics;
        diagnostics.extend(merge_diagnostics);
        let summary = diagnostics_summary(diagnostics.iter());
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(placement_id.0)),
            code: "loadfamilygeom.applied".into(),
            message: format!(
                "LOADFAMILYGEOM: loaded family geometry '{name}' from '{path}' as a local block \
                 definition (no external-reference row) with {member_count} member entity row(s) \
                 in block #{block_id} and one model-space placement INSERT #{placement_id} on \
                 layer '0'; imported {imported_entity_count} entity row(s) in one revision/undo \
                 step; diagnostics: {summary}",
                block_id = block_id.0,
                placement_id = placement_id.0,
                summary = summary,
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
}

/// Bump allocator local to one family-geometry merge.
#[cfg(any(feature = "formats-rvt", test))]
struct IdAlloc {
    next_entity: u128,
    next_object: u128,
    next_layer: u128,
}

/// Validate the typed source path without touching the filesystem.
///
/// The returned spelling is the trimmed path used for block naming and
/// diagnostics.
fn validate_load_family_geom_path(raw: &str) -> CadResult<String> {
    // Reject any control character before trimming so a leading/trailing
    // newline or NUL can never be silently stripped into an accepted path.
    if raw.chars().any(char::is_control) {
        return Err(CadError::InvalidInput(
            "loadfamilygeom.path: the Revit family/model file path must not contain control \
             characters"
                .into(),
        ));
    }
    let path = raw.trim();
    if path.is_empty() {
        return Err(CadError::InvalidInput(
            "loadfamilygeom.path: LOADFAMILYGEOM needs a non-empty .rfa or .rvt file path".into(),
        ));
    }
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let Some((stem, extension)) = file.rsplit_once('.') else {
        return Err(CadError::InvalidInput(format!(
            "loadfamilygeom.path: '{path}' has no .rfa or .rvt extension"
        )));
    };
    let extension_is_family_or_model =
        extension.eq_ignore_ascii_case("rfa") || extension.eq_ignore_ascii_case("rvt");
    if stem.is_empty() || !extension_is_family_or_model {
        return Err(CadError::InvalidInput(format!(
            "loadfamilygeom.path: '{path}' must name a Revit family or model (.rfa/.rvt)"
        )));
    }
    Ok(path.to_string())
}

/// Prefix an importer refusal with the stable `loadfamilygeom.import` marker
/// while keeping the upstream variant and its full original message (including
/// `import.rvt.no_geometry`).
#[cfg(feature = "formats-rvt")]
fn load_family_geom_import_error(error: CadError) -> CadError {
    match error {
        CadError::Cancelled => CadError::Cancelled,
        CadError::InvalidInput(message) => {
            CadError::InvalidInput(format!("loadfamilygeom.import: {message}"))
        }
        CadError::Unsupported(message) => {
            CadError::Unsupported(format!("loadfamilygeom.import: {message}"))
        }
        CadError::CorruptData(message) => {
            CadError::CorruptData(format!("loadfamilygeom.import: {message}"))
        }
        CadError::ResourceMissing(message) => {
            CadError::ResourceMissing(format!("loadfamilygeom.import: {message}"))
        }
        other => CadError::InvalidInput(format!("loadfamilygeom.import: {other:?}")),
    }
}

/// Unique, deterministic local block name `FAMILY_<stem>`.
#[cfg(any(feature = "formats-rvt", test))]
fn family_block_base(path: &str) -> String {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = file.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(file);
    let cleaned: String = stem
        .chars()
        .map(|character| {
            if character.is_control()
                || matches!(
                    character,
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '$'
                )
            {
                '_'
            } else {
                character
            }
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "FAMILY".to_string()
    } else {
        format!("FAMILY_{trimmed}")
    }
}

/// Pick the first free `FAMILY_<stem>` local block name.
///
/// A name is taken when it matches an existing host block name or external
/// reference name case-insensitively, or when an existing host block/layer
/// already occupies its `name$...` / `name|...` namespace.
#[cfg(any(feature = "formats-rvt", test))]
fn unique_family_block_name(drawing: &DrawingDatabase, path: &str) -> String {
    let base = family_block_base(path);
    let taken = |candidate: &str| {
        let lower = candidate.to_ascii_lowercase();
        let block_prefix = format!("{lower}$");
        let layer_prefix = format!("{lower}|");
        drawing
            .external_references()
            .any(|reference| reference.name.eq_ignore_ascii_case(candidate))
            || drawing.block_metadata_entries().any(|(_, metadata)| {
                let name = metadata.name.trim().to_ascii_lowercase();
                name == lower || name.starts_with(&block_prefix)
            })
            || drawing.layers().any(|layer| {
                layer
                    .name
                    .trim()
                    .to_ascii_lowercase()
                    .starts_with(&layer_prefix)
            })
    };
    if !taken(&base) {
        return base;
    }
    let mut suffix = 2u32;
    loop {
        let candidate = format!("{base}_{suffix}");
        if !taken(&candidate) {
            return candidate;
        }
        suffix = suffix.saturating_add(1);
    }
}

/// Whether a copied geometry tree names a block definition (which the local
/// block merge cannot remap without aliasing host ids).
#[cfg(any(feature = "formats-rvt", test))]
fn geometry_references_block(geometry: &SemanticGeometry) -> bool {
    match geometry {
        SemanticGeometry::Insert { .. } => true,
        SemanticGeometry::Compound(children) => {
            children.iter().any(geometry_references_block)
        }
        SemanticGeometry::Dimension(dimension) => {
            dimension.display().iter().any(geometry_references_block)
        }
        _ => false,
    }
}

/// De-duplicated diagnostic-code list in first-seen order (`none` when empty).
#[cfg(any(feature = "formats-rvt", test))]
fn diagnostic_codes(diagnostics: &[Diagnostic]) -> String {
    let mut unique: Vec<&str> = Vec::new();
    for diagnostic in diagnostics {
        if !unique.contains(&diagnostic.code.as_str()) {
            unique.push(diagnostic.code.as_str());
        }
    }
    if unique.is_empty() {
        "none".to_string()
    } else {
        unique.join(", ")
    }
}

/// Compact summary of the diagnostics attached to one load: the total count
/// plus per-code counts in sorted order (or `none`).
#[cfg(any(feature = "formats-rvt", test))]
fn diagnostics_summary<'a>(diagnostics: impl Iterator<Item = &'a Diagnostic>) -> String {
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut total = 0usize;
    for diagnostic in diagnostics {
        total += 1;
        *counts.entry(diagnostic.code.clone()).or_insert(0) += 1;
    }
    if total == 0 {
        return "none".to_string();
    }
    let codes = counts
        .into_iter()
        .map(|(code, count)| {
            if count > 1 {
                format!("{code} x{count}")
            } else {
                code
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("{total} [{codes}]")
}
