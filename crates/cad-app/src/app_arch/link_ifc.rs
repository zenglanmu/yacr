//! `LINKIFC`: link one IFC model into the current drawing as a **real external
//! reference**.
//!
//! The session reads the IFC file itself and passes `LinkIfcCommand { path,
//! bytes }`; this module never opens `path` on disk and never reads any other
//! referenced file. The file is parsed by `cad_connector_ifc::IfcImporter` and
//! the resulting `ImportedDrawing` is merged through the same runtime xref
//! planner `-XREF ATTACH` uses:
//!
//! 1. validate the payload before touching the host drawing — trimmed non-empty
//!    path without control characters and with a case-insensitive `.ifc`
//!    extension (`linkifc.path`), non-empty bytes (`linkifc.payload`) within the
//!    64 MiB link import budget (`linkifc.import`);
//! 2. pick a legal, unique link name from the file stem (`LINK_<stem>`, with
//!    `_2`, `_3`, … appended while an existing xref row, block or layer name
//!    (including a namespaced `<name>|…` layer or `<name>$…` block) would
//!    collide);
//! 3. import the bytes with `IfcImporter` (no file access, entity limit 200,000);
//!    an importer refusal — including "no geometry-bearing products" — becomes
//!    the stable `linkifc.import: …` refusal with the importer's own reason and
//!    writes nothing;
//! 4. [`plan_xref_attach`] plans the new `<name>` xref block, the
//!    `<name>|…` xref-dependent layers, the merged member entities and the
//!    model-space placement `INSERT` on the host's existing layer `"0"` with an
//!    identity transform, plus the `tables/xrefs.json` row (`raw_path` =
//!    `resolved_path` = the validated path, `block` = the new xref block,
//!    `status` = `loaded`);
//! 5. only after every refusal point is passed does one combined batch create
//!    the rows and record the undo entry. One revision, one `ChangeSet`, one
//!    undo step: undo removes the placement INSERT, the merged member entities,
//!    the xref block, the xref-dependent layers and the xref row; redo restores
//!    them.
//!
//! `LINKIFC` never overwrites an existing link: linking the same file again
//! produces a new unique name and a new xref row/block.
//!
//! # Honest limits
//!
//! * The import/merge runs synchronously with hard limits (64 MiB payload,
//!   200,000 IFC products, matching the xref attach carve-out) rather than an
//!   unbounded parse; moving it to a background worker with progress is a
//!   follow-up.
//! * The xref planner merges the imported drawing's geometry, blocks, layers,
//!   display state and xref row. It does not merge IFC BIM side tables
//!   (`tables/bim*`), textures, constraints, vendor records or source style
//!   tables; the merge emits the standard `xref.merge_tables_not_merged`
//!   diagnostic, and this command adds `linkifc.side_tables_not_merged` when
//!   the IFC source carried BIM/texture/constraint/vendor content, instead of
//!   pretending they were carried over. The IFC importer's own report
//!   diagnostics are forwarded on the outcome.
//! * No new persisted table and no format-minor change: the link reuses the
//!   existing xref row, block, layer and entity rows.

use super::*;

use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use crate::command_payload::LinkIfcCommand;
use cad_connector_acadrust::{plan_xref_attach, XrefAttachJob, XrefMergeOutcome};
use cad_connector_core::{ImportLimits, ImportRequest, ImportedDrawing};
use cad_db::{
    BlockPatch, BlockRow, DbEntity, DrawingDatabase, EntityDisplayState, ExternalReference,
    LayerPatch, LayerRow, XrefPatch,
};
use cad_domain::{
    BlockId, CadError, CadResult, DatabaseId, Diagnostic, EntityId, LayerId, ObjectId,
    SemanticGeometry, SpaceId, Transform3,
};
use cad_history::{DrawingPatch, DrawingUndoRecord};
use std::collections::BTreeMap;
use std::sync::Arc;

#[cfg(feature = "formats-ifc")]
use cad_connector_ifc::IfcImporter;

/// Largest accepted IFC payload for one link (64 MiB), matching the xref
/// attach per-file budget.
const MAX_LINK_IFC_FILE_BYTES: usize = 64 * 1024 * 1024;
/// Largest number of geometry-bearing IFC products one link may import,
/// matching the xref attach materialized-entity budget.
const MAX_LINK_IFC_ENTITIES: usize = 200_000;
/// Longest file stem (in bytes, ASCII after sanitising) kept in a generated
/// link name.
const LINK_NAME_STEM_BYTES: usize = 64;

impl Application {
    /// `LINKIFC`: merge one IFC file's geometry into the current drawing as a
    /// new external reference in one transaction.
    pub(crate) fn link_ifc(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
        payload: &LinkIfcCommand,
    ) -> CadResult<CommandOutcome> {
        let path = validate_link_path(&payload.path)?;
        validate_link_bytes(&payload.bytes)?;
        let drawing = document_drawing(self, command)?.as_ref().clone();
        // The placement INSERT always lands on the host's existing layer `0`
        // (not the session's active layer): a link is a document-level
        // reference and layer `0` is the one layer every valid drawing has.
        let placement_layer = drawing.layer_id_by_name("0").ok_or_else(|| {
            CadError::InvalidInput(
                "linkifc.import: this drawing has no layer '0' to place the IFC reference \
                 INSERT on"
                    .into(),
            )
        })?;
        let name = unique_link_name(&drawing, path);
        let request = ImportRequest {
            document: command.document,
            database: DatabaseId(1),
            bytes: Arc::from(payload.bytes.clone().into_boxed_slice()),
            limits: ImportLimits {
                max_file_bytes: MAX_LINK_IFC_FILE_BYTES,
                max_entities: MAX_LINK_IFC_ENTITIES,
                ..ImportLimits::default()
            },
            generation: 0,
            xref: None,
        };
        let imported = import_ifc_model(&request).map_err(link_import_error)?;
        let import_completeness = imported.report.completeness_label();
        let imported_entity_count = imported.database.entity_count();
        // The xref planner copies geometry, blocks, layers, display state and
        // the xref row; it has no lane for IFC side tables. Count anything the
        // source carried so it is reported instead of silently dropped.
        let unmerged_bim_rows = imported.database.bim_elements().len()
            + imported.database.bim_definitions().len()
            + imported.database.bim_relations().len();
        let unmerged_textures = imported.database.textures().count();
        let unmerged_constraints = imported.constraint_rows.len();
        let unmerged_vendor_records = imported.vendor_records.len();
        let side_tables_diagnostic = if unmerged_bim_rows > 0
            || unmerged_textures > 0
            || unmerged_constraints > 0
            || unmerged_vendor_records > 0
        {
            Some(Diagnostic {
                object: None,
                code: "linkifc.side_tables_not_merged".into(),
                message: format!(
                    "LINKIFC: the IFC source also carried {unmerged_bim_rows} BIM row(s), \
                     {unmerged_textures} texture(s), {unmerged_constraints} constraint row(s) and \
                     {unmerged_vendor_records} vendor record(s) that the external-reference merge \
                     does not copy; the linked geometry, block and layers are real, these side \
                     tables are not linked"
                ),
            })
        } else {
            None
        };
        let source_diagnostics: Vec<Diagnostic> = imported
            .report
            .diagnostics
            .iter()
            .map(|diagnostic| Diagnostic {
                // Source object ids belong to the imported database and mean
                // nothing in the host; keep the stable code and message only.
                object: None,
                code: diagnostic.code.clone(),
                message: diagnostic.message.clone(),
            })
            .collect();
        let job = XrefAttachJob {
            name: name.clone(),
            overlay: false,
            new_raw_path: path.to_string(),
            resolved_path: path.to_string(),
            path_type: None,
            visretain: false,
            visretain_mode: 0,
            xref_override: false,
            drawing: imported,
            placement_layer,
            placement_transform: Transform3::default(),
        };
        let outcome = plan_xref_attach(&drawing, "attach", &[job]).map_err(link_import_error)?;
        // Identify the new rows for the user-facing diagnostics before moving
        // the outcome into the combined batch.
        let xref_block_id = outcome.block_rows.iter().find_map(|(id, before, row)| {
            if before.is_none()
                && row
                    .metadata
                    .as_ref()
                    .is_some_and(|metadata| metadata.name.eq_ignore_ascii_case(&name))
            {
                Some(*id)
            } else {
                None
            }
        });
        let placement_entity_id = xref_block_id.and_then(|block| {
            outcome.entity_rows.iter().find_map(|entity| {
                if entity.space == SpaceId::Model
                    && matches!(
                        &entity.geometry,
                        SemanticGeometry::Insert { block: target, .. } if *target == block
                    )
                {
                    Some(entity.id)
                } else {
                    None
                }
            })
        });
        let entity_count = outcome.entity_rows.len();
        let member_count = entity_count.saturating_sub(1);
        let XrefMergeOutcome {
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
            diagnostics: merge_diagnostics,
        } = outcome;
        let mut block_changes: Vec<(BlockId, Option<BlockRow>)> = Vec::new();
        let mut block_patches: Vec<BlockPatch> = Vec::new();
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut entity_patches: Vec<DrawingPatch> = Vec::new();
        let mut display_changes: Vec<(EntityId, Option<EntityDisplayState>)> = Vec::new();
        let mut layer_changes: Vec<(LayerId, Option<LayerRow>)> = Vec::new();
        let mut layer_patches: Vec<LayerPatch> = Vec::new();
        let mut xref_changes: Vec<(String, Option<ExternalReference>)> = Vec::new();
        let mut xref_patches: Vec<XrefPatch> = Vec::new();
        // Removals first, then insertions/updates; the combined validator sees
        // the whole final table either way.
        for (id, row) in removed_layers {
            if layer_changes.iter().any(|(staged, _)| *staged == id) {
                continue;
            }
            layer_changes.push((id, None));
            layer_patches.push(LayerPatch {
                id,
                before: Some(row),
                after: None,
            });
        }
        for (id, before, after) in updated_layers {
            layer_changes.push((id, Some(after.clone())));
            layer_patches.push(LayerPatch {
                id,
                before: Some(before),
                after: Some(after),
            });
        }
        for (id, row) in removed_blocks {
            block_changes.push((id, None));
            block_patches.push(BlockPatch {
                id,
                before: Some(row),
                after: None,
            });
        }
        for (name, row) in removed_xref_rows {
            xref_changes.push((name.clone(), None));
            xref_patches.push(XrefPatch {
                name,
                before: Some(row),
                after: None,
            });
        }
        for (id, before, after) in target_block_rows {
            block_changes.push((id, Some(after.clone())));
            block_patches.push(BlockPatch {
                id,
                before: Some(before),
                after: Some(after),
            });
        }
        for (id, before, after) in block_rows {
            block_changes.push((id, Some(after.clone())));
            block_patches.push(BlockPatch {
                id,
                before,
                after: Some(after),
            });
        }
        for row in new_layers {
            let id = row.layer.id;
            layer_changes.push((id, Some(row.clone())));
            layer_patches.push(LayerPatch {
                id,
                before: None,
                after: Some(row),
            });
        }
        for (name, before, after) in xref_rows {
            xref_changes.push((name.clone(), Some(after.clone())));
            xref_patches.push(XrefPatch {
                name,
                before,
                after: Some(after),
            });
        }
        for (before, after) in target_references {
            let name = after.name.clone();
            xref_changes.push((name.clone(), Some(after.clone())));
            xref_patches.push(XrefPatch {
                name,
                before: Some(before),
                after: Some(after),
            });
        }
        let display_map: BTreeMap<EntityId, EntityDisplayState> =
            display_states.into_iter().collect();
        let mut objects: Vec<ObjectId> = Vec::with_capacity(entity_count);
        for entity in entity_rows {
            let id = entity.id;
            let object = entity.object.id;
            let state = display_map.get(&id).cloned();
            entity_changes.push((id, Some(entity.clone())));
            display_changes.push((id, state.clone()));
            entity_patches.push(DrawingPatch {
                id,
                before: None,
                after: Some(entity),
                before_state: None,
                after_state: state,
            });
            objects.push(object);
        }
        let label = "LINKIFC";
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            label,
            transaction,
            &block_changes,
            entity_changes,
            &display_changes,
            &layer_changes,
            &xref_changes,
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
            .record_drawing_with_xrefs(record, xref_patches)?;
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);
        let block_text = xref_block_id
            .map(|id| format!("#{}", id.0))
            .unwrap_or_else(|| "<unknown>".to_string());
        let placement_text = placement_entity_id
            .map(|id| format!("#{}", id.0))
            .unwrap_or_else(|| "<unknown>".to_string());
        let source_summary =
            diagnostic_summary(source_diagnostics.iter().map(|entry| entry.code.as_str()));
        let merge_summary =
            diagnostic_summary(merge_diagnostics.iter().map(|entry| entry.code.as_str()));
        let mut diagnostics = source_diagnostics;
        diagnostics.extend(merge_diagnostics);
        if let Some(diagnostic) = side_tables_diagnostic {
            diagnostics.push(diagnostic);
        }
        diagnostics.push(Diagnostic {
            object: placement_entity_id.map(|id| ObjectId(id.0)),
            code: "linkifc.applied".into(),
            message: format!(
                "LINKIFC: linked IFC model '{name}' from '{path}' as an external reference \
                 attachment; added {member_count} entity row(s) in block {block_text} and \
                 placement INSERT {placement_text} on layer '0'; imported {imported_entity_count} \
                 IFC entity row(s) ({import_completeness}); source diagnostics: {source_summary}; \
                 merge diagnostics: {merge_summary}"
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

/// Trim and validate the stored IFC path.
fn validate_link_path(raw: &str) -> CadResult<&str> {
    let path = raw.trim();
    if path.is_empty() {
        return Err(CadError::InvalidInput(
            "linkifc.path: LINKIFC needs a non-empty IFC file path".into(),
        ));
    }
    if path.chars().any(char::is_control) {
        return Err(CadError::InvalidInput(
            "linkifc.path: the IFC file path must not contain control characters".into(),
        ));
    }
    let has_ifc_extension = std::path::Path::new(path)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("ifc"));
    if !has_ifc_extension {
        return Err(CadError::InvalidInput(format!(
            "linkifc.path: LINKIFC needs a file with the .ifc extension (case-insensitive), \
             got '{path}'"
        )));
    }
    Ok(path)
}

/// Validate the IFC bytes before any import work or document write.
fn validate_link_bytes(bytes: &[u8]) -> CadResult<()> {
    if bytes.is_empty() {
        return Err(CadError::InvalidInput(
            "linkifc.payload: LINKIFC needs non-empty IFC file bytes".into(),
        ));
    }
    if bytes.len() > MAX_LINK_IFC_FILE_BYTES {
        return Err(CadError::InvalidInput(format!(
            "linkifc.import: the IFC payload is {} bytes, over the {MAX_LINK_IFC_FILE_BYTES} \
             byte link import budget",
            bytes.len()
        )));
    }
    Ok(())
}

/// Run the IFC adapter when this build carries the `formats-ifc` lane; a slim
/// build refuses by name instead of silently linking nothing.
fn import_ifc_model(request: &ImportRequest) -> CadResult<ImportedDrawing> {
    #[cfg(feature = "formats-ifc")]
    {
        use cad_connector_core::Importer;
        IfcImporter::new().import(request, &|| false)
    }
    #[cfg(not(feature = "formats-ifc"))]
    {
        let _ = request;
        Err(CadError::Unsupported(
            "linkifc.import: this build has no IFC importer (the formats-ifc feature is disabled)"
                .into(),
        ))
    }
}

/// Flatten a [`CadError`] to its message so the stable `linkifc.import` marker
/// can be prefixed without losing the importer's own reason.
fn error_text(error: &CadError) -> String {
    match error {
        CadError::NotImplemented(feature) => (*feature).to_string(),
        CadError::InvalidInput(message)
        | CadError::Unsupported(message)
        | CadError::ResourceMissing(message)
        | CadError::CorruptData(message)
        | CadError::GpuFailure(message)
        | CadError::Invariant(message) => message.clone(),
        CadError::PermissionDenied => "permission denied".to_string(),
        CadError::Cancelled => "cancelled".to_string(),
        CadError::StaleResult => "stale result".to_string(),
    }
}

/// Turn an importer or planner refusal into the stable `linkifc.import: …`
/// error, preserving the original reason.
fn link_import_error(error: CadError) -> CadError {
    let message = format!("linkifc.import: {}", error_text(&error));
    match error {
        CadError::Unsupported(_) => CadError::Unsupported(message),
        _ => CadError::InvalidInput(message),
    }
}

/// Build the legal base link name from the file stem.
fn link_name_base(path: &str) -> String {
    let file_name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = match file_name.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem,
        _ => file_name,
    };
    let mut sanitized = String::new();
    for character in stem.chars() {
        if sanitized.len() >= LINK_NAME_STEM_BYTES {
            break;
        }
        if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.') {
            sanitized.push(character);
        } else {
            sanitized.push('_');
        }
    }
    let trimmed = sanitized.trim_matches('.');
    if trimmed.is_empty() {
        "LINK_IFC".to_string()
    } else {
        format!("LINK_{trimmed}")
    }
}

/// Whether `candidate` collides with an existing external-reference name,
/// block name (including namespaced `<candidate>$…` blocks) or layer name
/// (including namespaced `<candidate>|…` xref-dependent layers).
fn link_name_is_taken(drawing: &DrawingDatabase, candidate: &str) -> bool {
    let key = candidate.trim().to_ascii_lowercase();
    let layer_prefix = format!("{key}|");
    let block_prefix = format!("{key}$");
    if drawing
        .external_references()
        .any(|reference| reference.name.trim().to_ascii_lowercase() == key)
    {
        return true;
    }
    if drawing.block_metadata_entries().any(|(_, metadata)| {
        let name = metadata.name.trim().to_ascii_lowercase();
        name == key || name.starts_with(&block_prefix)
    }) {
        return true;
    }
    drawing.layers().any(|layer| {
        let name = layer.name.trim().to_ascii_lowercase();
        name == key || name.starts_with(&layer_prefix)
    })
}

/// `LINK_<stem>` or the first free `LINK_<stem>_<n>` (n = 2, 3, …).
fn unique_link_name(drawing: &DrawingDatabase, path: &str) -> String {
    let base = link_name_base(path);
    if !link_name_is_taken(drawing, &base) {
        return base;
    }
    let mut suffix: u64 = 2;
    loop {
        let candidate = format!("{base}_{suffix}");
        if !link_name_is_taken(drawing, &candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

/// Compact, de-duplicated diagnostic-code summary for the applied message.
fn diagnostic_summary<'a>(codes: impl Iterator<Item = &'a str>) -> String {
    let mut unique: Vec<&'a str> = Vec::new();
    for code in codes {
        if !unique.contains(&code) {
            unique.push(code);
        }
    }
    if unique.is_empty() {
        "none".to_string()
    } else {
        unique.join(", ")
    }
}
