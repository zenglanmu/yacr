//! `-XREF RELOAD <name...>` and `-XREF PATH <name> <newpath>`.
//! `-XREF ATTACH` shares the same payload and runtime load/merge entry and is
//! handled in [`crate::app_xref_attach`].
//!
//! Both commands re-read one or more directly attached external references and
//! replace their merged content in **one transaction / one revision / one
//! `ChangeSet` / one undo step**:
//!
//! 1. [`cad_db::DrawingDatabase::plan_xref_replace`] computes the removal half
//!    (old member entities, namespaced blocks, unshared xref-dependent layers,
//!    nested xref rows) before anything mutates;
//! 2. the host read policy supplied in the payload re-reads and parses each
//!    referenced drawing (`cad_connector_acadrust::load_runtime_xref`) under the
//!    same lexical path policy, byte budget, cycle stack and depth rule as the
//!    open-time importer;
//! 3. [`cad_connector_acadrust::plan_xref_merge`] produces the namespaced new
//!    content without touching the host until the application applies one
//!    combined batch.
//!
//! Any refusal (unknown/ambiguous/nested/locked/collision/cycle/depth/missing/
//! refused-path/browser-unavailable/unsupported/budget/unreadable) leaves the
//! drawing, revision, history and session untouched. When several names are
//! given, all are loaded and planned first: one failing name refuses the whole
//! line (the classic "-XREF Reload undoes the entire reloading sequence" rule).
//!
//! # Change Path
//!
//! `-XREF PATH <name> <newpath>` is RELOAD against the **new** path: the new
//! path is lexically checked, read, parsed and merged first. Only after all of
//! that succeeds is the row's `raw_path`/`resolved_path`/`status` updated. A
//! failing new path keeps the old path, content and status verbatim.
//!
//! The persisted `tables/xrefs.json` row shape is unchanged and no minor is
//! bumped: success writes the existing `loaded` status with the re-resolved
//! `resolved_path` and clears `reason`.
//!
//! # Bounded synchronous carve-out
//!
//! The re-read/parse/merge runs synchronously on the command thread with hard
//! limits instead of an unbounded parse: 64 MiB per referenced file, 128 MiB per
//! reload tree and 200,000 materialized entities (exceeding any of them is a
//! stable `xref.<op>_budget` refusal, never a truncated merge). Moving this to a
//! background worker with progress/cancellation is a follow-up; this carve-out
//! is deliberate and bounded.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use crate::command_payload::{XrefRuntimeAction, XrefRuntimeCommand};
use cad_connector_acadrust::{
    load_runtime_xref_with_path_type, plan_xref_merge, RuntimeXrefLoadError, XrefMergeJob,
    XrefMergeOutcome,
};
use cad_db::{
    BlockPatch, BlockRow, DbEntity, EntityDisplayState, ExternalReference, LayerPatch, LayerRow,
    XrefPatch, XrefPathType, XrefReplacePlan,
};
use cad_domain::{BlockId, EntityId, LayerId};
use cad_history::{DrawingPatch, DrawingUndoRecord};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// One resolved target of a runtime replace command.
struct XrefReplaceTarget {
    name: String,
    /// `Some` for `-XREF PATH` (the new raw path), `None` for `-XREF RELOAD`.
    raw_path: Option<String>,
    /// The explicit `PATHTYPE` the typed line named, or `None` to keep the
    /// reference row's own path type.
    path_type: Option<XrefPathType>,
}

impl Application {
    /// Dispatch one typed runtime xref write payload.
    pub(crate) fn xref_runtime(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        payload: &XrefRuntimeCommand,
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        match &payload.action {
            XrefRuntimeAction::Reload { names } => {
                if names.is_empty() {
                    return Err(CadError::InvalidInput(
                        "xref.reload_name_empty: -XREF RELOAD needs at least one reference name"
                            .into(),
                    ));
                }
                if names.iter().any(|name| name.trim().is_empty()) {
                    return Err(CadError::InvalidInput(
                        "xref.reload_name_empty: -XREF RELOAD names must not be empty".into(),
                    ));
                }
                let targets: Vec<XrefReplaceTarget> = names
                    .iter()
                    .map(|name| XrefReplaceTarget {
                        name: name.clone(),
                        raw_path: None,
                        path_type: None,
                    })
                    .collect();
                self.xref_replace(session, command, payload, "reload", "XREF RELOAD", targets)
            }
            XrefRuntimeAction::Path {
                name,
                new_path,
                path_type,
            } => {
                if name.trim().is_empty() {
                    return Err(CadError::InvalidInput(
                        "xref.path_name_empty: -XREF PATH needs a non-empty reference name".into(),
                    ));
                }
                if new_path.trim().is_empty() {
                    return Err(CadError::InvalidInput(
                        "xref.path_empty: -XREF PATH needs a non-empty new path".into(),
                    ));
                }
                if *path_type == Some(XrefPathType::None) {
                    return Err(CadError::InvalidInput(
                        "xref.path_no_path: -XREF PATH cannot set PATHTYPE NONE on an attached \
                         reference; the content would remain loaded without a path. Use -XREF \
                         UNLOAD or detach and attach again with PATHTYPE NONE; the drawing is \
                         unchanged"
                            .into(),
                    ));
                }
                let targets = vec![XrefReplaceTarget {
                    name: name.clone(),
                    raw_path: Some(new_path.clone()),
                    path_type: *path_type,
                }];
                self.xref_replace(session, command, payload, "path", "XREF PATH", targets)
            }
            // `-XREF ATTACH` has its own handler: it creates a new xref row,
            // block, namespaced layers/members and placement INSERT instead of
            // replacing an existing reference's content.
            XrefRuntimeAction::Attach(spec) => self.xref_attach(session, command, payload, spec),
        }
    }

    /// Shared implementation of RELOAD and PATH: plan all targets, load/parse
    /// all referenced drawings, merge into one combined batch, commit once.
    #[allow(clippy::too_many_arguments)]
    fn xref_replace(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        payload: &XrefRuntimeCommand,
        operation: &'static str,
        label: &'static str,
        targets: Vec<XrefReplaceTarget>,
    ) -> CadResult<CommandOutcome> {
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut selected: Vec<(XrefReplacePlan, Option<String>, Option<XrefPathType>)> = Vec::new();
        for target in targets {
            let reference = drawing.resolve_xref_named(&target.name, operation)?;
            if reference.effective_path_type() == XrefPathType::None {
                return Err(CadError::InvalidInput(format!(
                    "xref.{operation}_no_path: external reference '{}' was attached with path \
                     type No path and has no path to reload; detach it and attach it again with \
                     a path type; the drawing is unchanged",
                    reference.name
                )));
            }
            let plan = drawing.plan_xref_replace(&target.name, operation)?;
            if !seen.insert(plan.reference.name.clone()) {
                // Duplicate name (or two spellings of one reference) applies once.
                continue;
            }
            selected.push((plan, target.raw_path, target.path_type));
        }
        if selected.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: format!("xref.{operation}_none"),
                    message: format!("{label}: nothing was replaced; the drawing is unchanged"),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let mut jobs: Vec<XrefMergeJob> = Vec::new();
        // The session is the live owner of the drawing's `VISRETAIN` value
        // (`SETVAR`/`SYSVDLG` write it there; the host header sync persists
        // it). Every target of this command sees the same current value.
        let visretain = session.visretain();
        let visretain_mode = session.vis_retain_mode();
        let xref_override = session.xrefoverride();
        // The referenced drawing's own nested xrefs resolve through this policy,
        // so carry the live value into the load as well as into the merge job.
        let xref_options = payload
            .options
            .as_ref()
            .map(|options| Arc::new(options.with_xref_override(xref_override)));
        for (plan, new_raw, target_type) in selected {
            let existing_path_type = plan.reference.effective_path_type();
            let effective_path_type = target_type.unwrap_or(existing_path_type);
            if effective_path_type == XrefPathType::None {
                return Err(CadError::InvalidInput(format!(
                    "xref.{operation}_no_path: external reference '{}' cannot be reloaded with \
                     path type No path; the drawing is unchanged",
                    plan.reference.name
                )));
            }
            let raw_to_load = new_raw.unwrap_or_else(|| plan.reference.raw_path.clone());
            let (saved_path, loaded) = load_runtime_xref_with_path_type(
                effective_path_type,
                &raw_to_load,
                xref_options.as_ref(),
                payload.host_path.as_deref(),
            )
            .map_err(|error| {
                runtime_load_error(operation, &plan.reference.name, &raw_to_load, error)
            })?;
            // `Full` is the legacy omitted-key shape; an explicit `Full` on a
            // legacy row keeps the key omitted, while `Relative`/`None` are
            // stored explicitly.
            let stored_path_type = match target_type {
                Some(XrefPathType::Full) => None,
                Some(other) => Some(other),
                None => plan.reference.path_type,
            };
            jobs.push(XrefMergeJob {
                replace: plan,
                drawing: loaded.drawing,
                new_raw_path: saved_path,
                resolved_path: loaded.normalized_path,
                path_type: stored_path_type,
                visretain,
                visretain_mode,
                xref_override,
            });
        }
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
        } = plan_xref_merge(&drawing, operation, &jobs)?;
        let new_entity_count = entity_rows.len();
        let mut block_changes: Vec<(BlockId, Option<BlockRow>)> = Vec::new();
        let mut block_patches: Vec<BlockPatch> = Vec::new();
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut entity_patches: Vec<DrawingPatch> = Vec::new();
        let mut display_changes: Vec<(EntityId, Option<EntityDisplayState>)> = Vec::new();
        let mut layer_changes: Vec<(LayerId, Option<LayerRow>)> = Vec::new();
        let mut layer_patches: Vec<LayerPatch> = Vec::new();
        let mut xref_changes: Vec<(String, Option<ExternalReference>)> = Vec::new();
        let mut xref_patches: Vec<XrefPatch> = Vec::new();
        let mut deleted_entities: BTreeSet<EntityId> = BTreeSet::new();
        // Deletions first, then insertions/updates; the combined validator sees
        // the whole final table either way.
        for job in &jobs {
            for (id, entity) in &job.replace.member_entity_rows {
                if !deleted_entities.insert(*id) {
                    continue;
                }
                let state = drawing.entity_display_state(*id);
                entity_patches.push(cad_history::drawing_patch_deleted(
                    *id,
                    entity.clone(),
                    state,
                ));
                entity_changes.push((*id, None));
            }
        }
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
        // Session-derived state: drop hidden/selected references to replaced
        // member entities (the kept placement INSERTs are untouched).
        if !deleted_entities.is_empty() {
            session
                .hidden_entities
                .retain(|reference| !deleted_entities.contains(&reference.entity));
            session
                .selection
                .retain(|reference| !deleted_entities.contains(&reference.entity));
        }
        let mut diagnostics = merge_diagnostics;
        for job in &jobs {
            let name = &job.replace.reference.name;
            let old_members = job.replace.member_entity_rows.len();
            if operation == "reload" {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "xref.reloaded".into(),
                    message: format!(
                        "XREF: reloaded '{name}' from '{}' ({old_members} old member entity \
                         row(s) replaced, {new_entity_count} new member entity row(s) merged in \
                         this transaction; the placement INSERT and the provenance block are kept)",
                        job.resolved_path
                    ),
                });
            } else {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "xref.path_changed".into(),
                    message: format!(
                        "XREF: changed the path of '{name}' to '{}' and reloaded it \
                         ({old_members} old member entity row(s) replaced, {new_entity_count} new \
                         member entity row(s) merged in this transaction; undo restores the old \
                         path, status and content)",
                        job.new_raw_path
                    ),
                });
            }
        }
        let summary_code = if operation == "reload" {
            "xref.reload_summary"
        } else {
            "xref.path_summary"
        };
        diagnostics.push(Diagnostic {
            object: None,
            code: summary_code.into(),
            message: format!(
                "XREF: {label} replaced {} external reference(s) in one transaction; undo \
                 restores the previous member entities, block definitions, xref-dependent \
                 layers and reference rows",
                jobs.len()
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

/// Map a runtime load failure to the command's stable `xref.<op>_*` refusal.
pub(crate) fn runtime_load_error(
    operation: &str,
    name: &str,
    raw_path: &str,
    error: RuntimeXrefLoadError,
) -> CadError {
    let detail = match error {
        RuntimeXrefLoadError::BrowserUnavailable => format!(
            "xref.{operation}_browser_unavailable: this runtime has no external-reference file \
             source; '{name}' was not loaded and the drawing is unchanged"
        ),
        RuntimeXrefLoadError::Missing(reason) => format!(
            "xref.{operation}_missing: external reference '{name}' could not be found at \
             '{raw_path}': {reason}; the drawing is unchanged"
        ),
        RuntimeXrefLoadError::RefusedPath(reason) => format!(
            "xref.{operation}_refused_path: external reference '{name}' path '{raw_path}' was \
             refused ({reason}); the drawing is unchanged"
        ),
        RuntimeXrefLoadError::RelativeNoHost => format!(
            "xref.{operation}_relative_no_host: external reference '{name}' uses path type \
             Relative, but the open drawing has no local directory to resolve '{raw_path}' \
             against; save the drawing or use PATHTYPE FULL; the drawing is unchanged"
        ),
        RuntimeXrefLoadError::Cycle => format!(
            "xref.{operation}_cycle: external reference '{name}' at '{raw_path}' would form a \
             reference cycle; the drawing is unchanged"
        ),
        RuntimeXrefLoadError::DepthExceeded => format!(
            "xref.{operation}_depth: external reference '{name}' at '{raw_path}' exceeds the \
             nested-reference depth limit; the drawing is unchanged"
        ),
        RuntimeXrefLoadError::Budget(reason) => format!(
            "xref.{operation}_budget: external reference '{name}' at '{raw_path}' exceeds the \
             bounded runtime xref budget ({reason}); the drawing is unchanged"
        ),
        RuntimeXrefLoadError::Unreadable(reason) => format!(
            "xref.{operation}_unreadable: external reference '{name}' at '{raw_path}' could not \
             be read ({reason}); the drawing is unchanged"
        ),
        RuntimeXrefLoadError::Unsupported(reason) => format!(
            "xref.{operation}_unsupported: external reference '{name}' at '{raw_path}' could not \
             be decoded ({reason}); the drawing is unchanged"
        ),
    };
    CadError::InvalidInput(detail)
}
