//! `-XREF DETACH <name...>` and `-XREF UNLOAD <name...>`: runtime
//! external-reference writes.
//!
//! The external-reference table is no longer import-only: detach is the one
//! post-import write, and it goes through the database's combined
//! drawing-changes path so the cascade lands in **one revision / one
//! `ChangeSet`** and is recorded as **one undo step**:
//!
//! 1. every INSERT instance of the xref block (model or paper space),
//! 2. the xref block definition, its block members and every namespaced
//!    `<name>$0$...` block the xref splice created,
//! 3. every `<name>|...` xref-dependent layer that no surviving entity or
//!    layout viewport uses (shared host layers and shared xref layers are kept,
//!    never deleted),
//! 4. the xref metadata row itself plus any nested reference rows owned by the
//!    deleted blocks.
//!
//! Every refusal (`xref.detach_unknown`, `xref.detach_ambiguous`,
//! `xref.detach_name_empty`, `xref.detach_nested`, `xref.detach_in_use`,
//! `xref.detach_locked`) is decided by [`cad_db::DrawingDatabase::plan_xref_detach`]
//! before anything mutates, so a refused name writes nothing and produces no
//! revision or history entry. A command naming several references is still one
//! transaction: any refused name refuses the whole line.
//!
//! **Unload** is not detach: it keeps the external-reference row, every owned
//! block definition (`<name>` and `<name>$0$...`), every xref-dependent layer,
//! every member entity and every INSERT instance row. Only the row's stored
//! status changes to `unloaded` (one revision / one `ChangeSet` / one undo
//! step); the display rule in `cad_db` hides the instances of a non-loaded
//! reference, so the content is not drawn as if it were loaded and undo/reopen
//! restore the previous display without rewriting any entity. Refusals
//! (`xref.unload_unknown`, `xref.unload_ambiguous`, `xref.unload_name_empty`,
//! `xref.unload_already`, `xref.unload_nested`, `xref.unload_locked`) are
//! decided by [`cad_db::DrawingDatabase::plan_xref_unload`] before anything
//! mutates.
//!
//! `-XREF RELOAD <name...>` and `-XREF PATH <name> <newpath>` live in
//! [`crate::app_xref_reload`]: they re-read and re-splice the referenced
//! drawing through the runtime merge entry in one transaction / one undo step.
//! `-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz]
//! [ROTATE deg] [INSERT x y [z]]` lives in [`crate::app_xref_attach`]: it re-reads one
//! referenced drawing and creates a new reference row, block, namespaced
//! layers/members and placement `INSERT` in one transaction / one undo step.
//! `-XREF BIND <name...>` lives in [`crate::app_xref_bind`]: it keeps the xref
//! namespace (blocks keep/advance `<prefix>$<n>$...`, layers become
//! `<prefix>$<n>$...`) and removes its row in one transaction / one undo step;
//! `-XREF INSERT <name...>` lives in [`crate::app_xref_insert`]: it strips the
//! xref name to local names (reusing same-name local objects without
//! incrementing) and removes its row in one transaction / one undo step.
//! The bare `XREF`/`-XREF` report stays read-only.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use cad_db::{
    BlockPatch, BlockRow, DbEntity, ExternalReference, LayerPatch, LayerRow, XrefDetachPlan,
    XrefPatch, XrefUnloadPlan,
};
use cad_domain::{BlockId, EntityId, LayerId};
use cad_history::DrawingUndoRecord;
use std::collections::BTreeSet;

impl Application {
    /// `-XREF DETACH <name...>`: detach directly attached external references.
    ///
    /// The whole invocation (all names) is planned first; any refusal leaves
    /// the database, revision, history and session untouched. Duplicate names
    /// (including two spellings that resolve to the same reference) apply once.
    pub(crate) fn xref_detach(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        names: &[String],
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        if names.is_empty() {
            return Err(CadError::InvalidInput(
                "xref.detach_name_empty: -XREF DETACH needs at least one reference name".into(),
            ));
        }
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut block_changes: Vec<(BlockId, Option<BlockRow>)> = Vec::new();
        let mut block_patches: Vec<BlockPatch> = Vec::new();
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut entity_patches: Vec<cad_history::DrawingPatch> = Vec::new();
        let mut layer_changes: Vec<(LayerId, Option<LayerRow>)> = Vec::new();
        let mut layer_patches: Vec<LayerPatch> = Vec::new();
        let mut xref_changes: Vec<(String, Option<ExternalReference>)> = Vec::new();
        let mut xref_patches: Vec<XrefPatch> = Vec::new();
        let mut deleted_entities: BTreeSet<EntityId> = BTreeSet::new();
        let mut deleted_layers: BTreeSet<LayerId> = BTreeSet::new();
        let mut staged_names: BTreeSet<String> = BTreeSet::new();
        let mut detached: Vec<(String, usize, usize)> = Vec::new();
        for name in names {
            let plan = drawing.plan_xref_detach(name)?;
            let XrefDetachPlan {
                reference,
                block_rows,
                entity_rows,
                layer_rows,
                xref_rows,
                instance_count,
            } = plan;
            if !staged_names.insert(reference.name.clone()) {
                // A duplicate name (or two case variants of one reference) is
                // applied once, not refused.
                continue;
            }
            for (id, row) in block_rows {
                if block_changes.iter().any(|(staged, _)| *staged == id) {
                    continue;
                }
                block_changes.push((id, None));
                block_patches.push(BlockPatch {
                    id,
                    before: Some(row),
                    after: None,
                });
            }
            for (id, entity) in entity_rows {
                if !deleted_entities.insert(id) {
                    continue;
                }
                let state = drawing.entity_display_state(id);
                entity_patches.push(cad_history::drawing_patch_deleted(id, entity, state));
                entity_changes.push((id, None));
            }
            let layer_count = layer_rows.len();
            for (id, row) in layer_rows {
                if !deleted_layers.insert(id) {
                    continue;
                }
                layer_changes.push((id, None));
                layer_patches.push(LayerPatch {
                    id,
                    before: Some(row),
                    after: None,
                });
            }
            for (row_name, row) in xref_rows {
                if xref_changes.iter().any(|(staged, _)| *staged == row_name) {
                    continue;
                }
                xref_changes.push((row_name.clone(), None));
                xref_patches.push(XrefPatch {
                    name: row_name,
                    before: Some(row),
                    after: None,
                });
            }
            detached.push((reference.name, instance_count, layer_count));
        }
        if xref_changes.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "xref.detach_none".into(),
                    message: "XREF: nothing was detached; the drawing is unchanged".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let label = "XREF DETACH";
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            label,
            transaction,
            &block_changes,
            entity_changes,
            &[],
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
        // Session-derived state: drop hidden/selected references to deleted
        // rows and fall back to layer 0 if the active layer was detached.
        if !deleted_entities.is_empty() {
            session
                .hidden_entities
                .retain(|reference| !deleted_entities.contains(&reference.entity));
            session
                .selection
                .retain(|reference| !deleted_entities.contains(&reference.entity));
        }
        if deleted_layers.contains(&session.active_layer) {
            session.active_layer = LayerId(0);
        }
        let mut diagnostics = Vec::new();
        for (name, instances, layers) in &detached {
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.detached".into(),
                message: format!(
                    "XREF: detached '{name}' ({instances} INSERT instance(s), {layers} \
                     xref-dependent layer(s), block definitions and xref rows removed)"
                ),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.detach_summary".into(),
            message: format!(
                "XREF: detached {} external reference(s) in one transaction; undo restores the \
                 instances, block definitions, xref-dependent layers and xref rows",
                detached.len()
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

    /// `-XREF UNLOAD <name...>`: unload directly attached external references.
    ///
    /// The whole invocation (all names) is planned first; any refusal leaves
    /// the database, revision, history and session untouched. Duplicate names
    /// (including two spellings that resolve to the same reference) apply once.
    /// The row, owned blocks, layers and member entities are kept; only the
    /// stored status changes and the instances stop being displayed through
    /// the shared non-loaded-reference rule.
    pub(crate) fn xref_unload(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        names: &[String],
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        if names.is_empty() {
            return Err(CadError::InvalidInput(
                "xref.unload_name_empty: -XREF UNLOAD needs at least one reference name".into(),
            ));
        }
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut xref_changes: Vec<(String, Option<ExternalReference>)> = Vec::new();
        let mut xref_patches: Vec<XrefPatch> = Vec::new();
        let mut staged_names: BTreeSet<String> = BTreeSet::new();
        let mut unloaded: Vec<(String, usize)> = Vec::new();
        let mut hidden_instances: BTreeSet<EntityId> = BTreeSet::new();
        for name in names {
            let plan = drawing.plan_xref_unload(name)?;
            let XrefUnloadPlan {
                reference,
                unloaded: row,
                instance_entities,
            } = plan;
            if !staged_names.insert(reference.name.clone()) {
                // A duplicate name (or two case variants of one reference) is
                // applied once, not refused.
                continue;
            }
            hidden_instances.extend(instance_entities.iter().copied());
            let row_name = row.name.clone();
            xref_changes.push((row_name.clone(), Some(row.clone())));
            xref_patches.push(XrefPatch {
                name: row_name.clone(),
                before: Some(reference),
                after: Some(row),
            });
            unloaded.push((row_name, instance_entities.len()));
        }
        if xref_changes.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "xref.unload_none".into(),
                    message: "XREF: nothing was unloaded; the drawing is unchanged".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let label = "XREF UNLOAD";
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            label,
            transaction,
            &[],
            Vec::new(),
            &[],
            &[],
            &xref_changes,
        )?;
        let record = DrawingUndoRecord {
            transaction,
            label: label.to_string(),
            patches: Vec::new(),
            block_patches: Vec::new(),
            layer_patches: Vec::new(),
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
        // The instances are hidden by the stored status; drop them from the
        // session selection/hidden set so no stale overlay reference survives.
        if !hidden_instances.is_empty() {
            session
                .hidden_entities
                .retain(|reference| !hidden_instances.contains(&reference.entity));
            session
                .selection
                .retain(|reference| !hidden_instances.contains(&reference.entity));
        }
        let mut diagnostics = Vec::new();
        for (name, instances) in &unloaded {
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.unloaded".into(),
                message: format!(
                    "XREF: unloaded '{name}' ({instances} INSERT instance(s) hidden; the \
                     external-reference row, owned block definitions, xref-dependent layers and \
                     member entities are kept, and reloading is not implemented)"
                ),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.unload_summary".into(),
            message: format!(
                "XREF: unloaded {} external reference(s) in one transaction; undo restores the \
                 previous status and instance display (nothing was detached)",
                unloaded.len()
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
