//! `LINKREVIT` / `LINKREVITMODEL`: merge one Revit model (`.rvt`/`.rte`) into
//! the current drawing as a **real external reference** (an xref row plus its
//! xref block, namespaced layers/blocks, merged member entities and one
//! placement `INSERT`).
//!
//! The command is deliberately split into two independently testable halves:
//!
//! 1. **payload + RVT import** — validate the host-supplied path (trimmed,
//!    non-empty, no control characters, `.rvt`/`.rte` extension, case
//!    insensitive; `linkrevit.path`), refuse empty bytes (`linkrevit.payload`)
//!    and bytes over the `ImportLimits` file budget (`linkrevit.import`), then
//!    call `cad_connector_rvt::RvtImporter` on the *provided* bytes. The
//!    command never opens the path: the host owns the file read. Every importer
//!    refusal (no drawable geometry, metadata/scaffold-only scaffold result,
//!    corrupt container, release without a reader, upstream limits, ...) is
//!    wrapped as `linkrevit.import: ...` with the upstream refusal text kept
//!    verbatim, so `import.rvt.no_geometry` and its explanation survive.
//!    An import that reports success but yields no entity is also refused — a
//!    geometry-less result is never a linked empty model.
//! 2. **xref merge** — a successful import with geometry is handed to
//!    [`cad_connector_acadrust::plan_xref_attach`] as an [`XrefAttachJob`]:
//!    regular attachment (`overlay: false`), identity placement on the host
//!    layer `0`, `path_type: None` (legacy `Full` spelling), `visretain: false`
//!    and `xref_override: false`, with `new_raw_path`/`resolved_path` both set
//!    to the validated path. The planned outcome is applied in one combined
//!    batch exactly like `-XREF ATTACH` (`app_xref_attach.rs`): one revision,
//!    one `ChangeSet` and one undo step that removes the placement INSERT, the
//!    merged member entities, the namespaced block definitions, the
//!    xref-dependent layers and the xref row together.
//!
//! # Unique link name
//!
//! The reference name is `LINK_<stem>` where `<stem>` is the path's file name
//! without its `.rvt`/`.rte` extension (characters that cannot appear in a
//! block/layer namespace are replaced with `_`, and an empty stem becomes
//! `RVT`). A name already taken by an external-reference row, a block
//! definition or an existing namespaced `LINK_...|` layer / `LINK_...$` block
//! gets the next free `_2`, `_3`, ... suffix, so linking the same file twice
//! creates two distinct xrefs instead of colliding.
//!
//! No shared registration file, no `cad-db` table and no `.ymodel` format minor
//! is touched: the link reuses the existing `tables/xrefs.json` row shape and
//! the existing xref block/placement representation. The command is bounded
//! and synchronous only in the sense that it is one host-supplied payload
//! already in memory; the RVT decode itself is bounded by the importer's
//! `ImportLimits` and upstream `rvt` limits, and a refusal writes nothing.

#![allow(unused_imports, unused_macros)]

use super::*;

use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use crate::command_payload::LinkRevitCommand;
use cad_connector_acadrust::{plan_xref_attach, XrefAttachJob, XrefMergeOutcome};
use cad_connector_core::ImportedDrawing;
use cad_db::{
    BlockPatch, BlockRow, DbEntity, EntityDisplayState, ExternalReference, LayerPatch, LayerRow,
    XrefPatch,
};
use cad_domain::{
    BlockId, DatabaseId, EntityId, LayerId, ObjectId, SemanticGeometry, SpaceId, Transform3,
};
use cad_history::{DrawingPatch, DrawingUndoRecord};
use std::collections::BTreeMap;
use std::sync::Arc;

impl Application {
    /// `LINKREVIT` / `LINKREVITMODEL`: link one Revit model as an external
    /// reference in the current document.
    pub(crate) fn link_revit(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
        payload: &LinkRevitCommand,
    ) -> CadResult<CommandOutcome> {
        // A wrong payload shape is refused by name before any read/write; the
        // dispatch layer also guards this, and the explicit check keeps a direct
        // call honest.
        let CommandPayload::LinkRevit(command_payload) = &command.payload else {
            return Err(CadError::InvalidInput(
                "linkrevit.payload: LINKREVIT/LINKREVITMODEL need a LinkRevit payload".into(),
            ));
        };
        if command_payload != payload {
            return Err(CadError::InvalidInput(
                "linkrevit.payload: the LinkRevit payload does not match the command's \
                 payload; nothing was linked"
                    .into(),
            ));
        }

        let path = validate_link_revit_path(&payload.path)?;
        if payload.bytes.is_empty() {
            return Err(CadError::InvalidInput(
                "linkrevit.payload: LINKREVIT/LINKREVITMODEL need non-empty .rvt/.rte file \
                 bytes; the host reads the file and this command never touches the filesystem"
                    .into(),
            ));
        }
        let limits = cad_connector_core::ImportLimits::default();
        if payload.bytes.len() > limits.max_file_bytes {
            return Err(CadError::InvalidInput(format!(
                "linkrevit.import: the Revit file is {} bytes, over the {} byte import \
                 limit; nothing was linked",
                payload.bytes.len(),
                limits.max_file_bytes
            )));
        }

        #[cfg(feature = "formats-rvt")]
        {
            self.link_revit_bytes(command, path, payload.bytes.clone(), limits)
        }
        #[cfg(not(feature = "formats-rvt"))]
        {
            let _ = (command, path, limits);
            Err(CadError::Unsupported(
                "unsupported-runtime: linkrevit: this build has no RVT reader; \
                 LINKREVIT/LINKREVITMODEL link nothing"
                    .into(),
            ))
        }
    }
}

#[cfg(feature = "formats-rvt")]
impl Application {
    /// Decode the host-supplied RVT bytes with the RVT connector, then merge the
    /// resulting drawing as an external reference.
    fn link_revit_bytes(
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
            .map_err(link_revit_import_error)?;
        // The RVT adapter already refuses a geometry-less decode, but a family
        // metadata-only result is a documented *success* shape with zero
        // entities. Linking that as an xref would be a silent empty success, so
        // it is refused here with the upstream no-geometry code.
        if imported.database.entities().next().is_none() {
            return Err(CadError::Unsupported(format!(
                "linkrevit.import: {}: the RVT importer returned no drawable entity (a \
                 metadata-only or geometry-less result is a refusal, not a linked model)",
                cad_connector_rvt::NO_GEOMETRY
            )));
        }
        self.link_revit_imported(command, &path, imported)
    }
}

#[cfg(any(feature = "formats-rvt", test))]
impl Application {
    /// Merge one already-imported drawing as an external reference.
    ///
    /// The RVT command path calls this only after the importer produced real
    /// geometry. It is crate-visible so contract tests can exercise the xref
    /// merge and one-step undo with a synthetic [`ImportedDrawing`] (the
    /// repository has no redistributable RVT fixture with geometry).
    ///
    /// Every refusal (the planner's `xref.attach_*` validations, a missing
    /// host layer `0`) happens before the combined batch is staged, so a failed
    /// call leaves the drawing, revision and undo history untouched.
    pub(crate) fn link_revit_imported(
        &mut self,
        command: &Command,
        path: &str,
        imported: ImportedDrawing,
    ) -> CadResult<CommandOutcome> {
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let placement_layer = drawing.layer_id_by_name("0").ok_or_else(|| {
            CadError::InvalidInput(
                "linkrevit.host: the host drawing has no layer '0' to place the Revit link \
                 on; nothing was linked"
                    .into(),
            )
        })?;
        let name = unique_link_name(&drawing, path);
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
        let imported_entity_count = imported.database.entities().count();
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
            placement_transform: Transform3::identity(),
        };
        let outcome = plan_xref_attach(&drawing, "attach", &[job])?;
        let entity_count = outcome.entity_rows.len();
        let member_count = entity_count.saturating_sub(1);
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
        let summary =
            diagnostics_summary(import_diagnostics.iter().chain(merge_diagnostics.iter()));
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
        // the whole final table either way (same order as `-XREF ATTACH`).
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
        for entity in entity_rows {
            let id = entity.id;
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
        }
        let label = "LINKREVIT";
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
        let mut diagnostics: Vec<Diagnostic> = Vec::new();
        diagnostics.extend(import_diagnostics);
        diagnostics.extend(merge_diagnostics);
        diagnostics.push(Diagnostic {
            object: placement_entity_id.map(|id| ObjectId(id.0)),
            code: "linkrevit.applied".into(),
            message: format!(
                "LINKREVIT: linked '{name}' from '{path}' as an external reference at the \
                 origin on layer '0'; {member_count} merged member entity row(s) in xref block \
                 {block_text} plus placement INSERT {placement_text}; imported \
                 {imported_entity_count} entity row(s) in one revision/undo step; diagnostics: \
                 {summary}"
            ),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}

/// Validate the typed source path without touching the filesystem.
///
/// The returned spelling is the trimmed path stored on the xref row.
fn validate_link_revit_path(raw: &str) -> CadResult<String> {
    // Reject any control character before trimming so a leading/trailing
    // newline or NUL can never be silently stripped into an accepted path.
    if raw.chars().any(char::is_control) {
        return Err(CadError::InvalidInput(
            "linkrevit.path: the Revit file path must not contain control characters".into(),
        ));
    }
    let path = raw.trim();
    if path.is_empty() {
        return Err(CadError::InvalidInput(
            "linkrevit.path: LINKREVIT/LINKREVITMODEL need a non-empty .rvt or .rte file path"
                .into(),
        ));
    }
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let Some((stem, extension)) = file.rsplit_once('.') else {
        return Err(CadError::InvalidInput(format!(
            "linkrevit.path: '{path}' has no .rvt or .rte extension"
        )));
    };
    let extension_is_revit =
        extension.eq_ignore_ascii_case("rvt") || extension.eq_ignore_ascii_case("rte");
    if stem.is_empty() || !extension_is_revit {
        return Err(CadError::InvalidInput(format!(
            "linkrevit.path: '{path}' must name a Revit project or template (.rvt/.rte)"
        )));
    }
    Ok(path.to_string())
}

/// Prefix an importer refusal with the stable `linkrevit.import` marker while
/// keeping the upstream variant and its full original message (including
/// `import.rvt.no_geometry`).
#[cfg(feature = "formats-rvt")]
fn link_revit_import_error(error: CadError) -> CadError {
    match error {
        CadError::Cancelled => CadError::Cancelled,
        CadError::InvalidInput(message) => {
            CadError::InvalidInput(format!("linkrevit.import: {message}"))
        }
        CadError::Unsupported(message) => {
            CadError::Unsupported(format!("linkrevit.import: {message}"))
        }
        CadError::CorruptData(message) => {
            CadError::CorruptData(format!("linkrevit.import: {message}"))
        }
        CadError::ResourceMissing(message) => {
            CadError::ResourceMissing(format!("linkrevit.import: {message}"))
        }
        other => CadError::InvalidInput(format!("linkrevit.import: {other:?}")),
    }
}

/// A deterministic, safe stem for `LINK_<stem>`.
#[cfg(any(feature = "formats-rvt", test))]
fn link_revit_stem(path: &str) -> String {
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
        "RVT".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Pick the first free `LINK_<stem>` reference name.
///
/// A name is taken when it matches an existing external-reference row or block
/// name case-insensitively, or when a host block/layer already occupies its
/// `name$...` / `name|...` namespace (the xref merge would otherwise refuse a
/// collision). Duplicates get `_2`, `_3`, ...
#[cfg(any(feature = "formats-rvt", test))]
fn unique_link_name(drawing: &cad_db::DrawingDatabase, path: &str) -> String {
    let base = format!("LINK_{}", link_revit_stem(path));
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

/// Compact summary of the diagnostics attached to one link: the total count
/// plus per-code counts in sorted order (or `none`).
#[cfg(any(feature = "formats-rvt", test))]
fn diagnostics_summary<'a>(diagnostics: impl Iterator<Item = &'a Diagnostic>) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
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
