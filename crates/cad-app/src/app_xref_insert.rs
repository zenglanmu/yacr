//! `-XREF INSERT <name...>`: insert a loaded, directly attached external
//! reference's symbols into the host drawing with the xref name stripped.
//!
//! This is the official bind-type Insert counterpart of
//! [`crate::app_xref_bind`]: the whole invocation is planned before anything
//! mutates, and the commit is **one revision / one `ChangeSet` / one undo
//! step**:
//!
//! 1. resolve every typed name against the original drawing (unknown /
//!    ambiguous / empty names refuse the whole line);
//! 2. [`cad_db::DrawingDatabase::plan_xref_insert`] plans each unique reference
//!    against a scratch copy that already carries the earlier names' local
//!    rows, so two references that strip to the same local name merge into the
//!    earlier local object (no name incrementing);
//! 3. the combined batch strips the xref name: `<name>|...` layers become
//!    their local names (or merge into an existing local layer, retargeting
//!    entity layer references and removing the xref layer row) and
//!    `<name>$0$...` blocks become their local names (or merge into an
//!    existing local block, retargeting INSERT block references and dropping
//!    the owned member entities with the row). The external-reference row is
//!    removed; one undo step records every block, layer, entity and xref patch.
//!
//! Renamed layers and blocks keep their ids, so references follow automatically.
//! A merged layer/block reuses the local object's id and is retargeted
//! explicitly in the same revision; the local object keeps its properties. The
//! target xref block becomes an ordinary block in this drawing; its top-level
//! placement `INSERT`s are kept (and follow a local block merge).
//!
//! INSERT is a bounded subset with the same rules as BIND: only a `loaded`
//! direct reference with a static provenance block, no owned nested reference
//! rows, no opaque/proxy members, no locked members/layers and fully resolved
//! text/dimstyle/mleader-style and linetype symbols is insertable. Every other
//! case refuses with a stable `xref.insert_*` code and writes nothing. Styles,
//! dimstyles, multileader styles and linetypes are **not** namespaced by the
//! xref import and are therefore never renamed or claimed as inserted.
//!
//! The persisted external-reference row shape is unchanged (no minor bump).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use cad_db::{BlockPatch, LayerPatch, XrefBindPlan, XrefPatch};
use cad_domain::{BlockId, EntityId, LayerId, TransactionId};
use cad_history::{drawing_patch, drawing_patch_deleted, DrawingPatch, DrawingUndoRecord};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

impl Application {
    /// `-XREF INSERT <name...>`: insert loaded directly attached external
    /// references into the host drawing with their xref name stripped and
    /// same-name local objects reused.
    ///
    /// The whole invocation (all names) is planned first; any refusal leaves
    /// the database, revision, history and session untouched. Duplicate names
    /// (including two spellings that resolve to the same reference) apply once.
    pub(crate) fn xref_insert(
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
                "xref.insert_name_empty: -XREF INSERT needs at least one reference name".into(),
            ));
        }
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut staged: BTreeSet<String> = BTreeSet::new();
        let mut plans: Vec<XrefBindPlan> = Vec::new();
        let mut scratch = drawing.clone();
        for name in names {
            // Resolve against the original rows so a duplicate name (or two
            // spellings of one reference) is applied once, then plan on the
            // scratch copy so earlier INSERT layer renames are visible to later
            // names.
            let reference = drawing.resolve_xref_named(name, "insert")?;
            if !staged.insert(reference.name.clone()) {
                continue;
            }
            let plan = scratch.plan_xref_insert(&reference.name)?;
            scratch.apply_xref_insert_plan(&plan, "XREF INSERT", TransactionId(0))?;
            plans.push(plan);
        }
        if plans.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "xref.insert_none".into(),
                    message: "XREF: nothing was inserted; the drawing is unchanged".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let mut block_changes: Vec<(BlockId, Option<cad_db::BlockRow>)> = Vec::new();
        let mut block_patches: Vec<BlockPatch> = Vec::new();
        let mut layer_changes: Vec<(LayerId, Option<cad_db::LayerRow>)> = Vec::new();
        let mut layer_patches: Vec<LayerPatch> = Vec::new();
        let mut xref_changes: Vec<(String, Option<cad_db::ExternalReference>)> = Vec::new();
        let mut xref_patches: Vec<XrefPatch> = Vec::new();
        let mut entity_before: BTreeMap<EntityId, cad_db::DbEntity> = BTreeMap::new();
        let mut entity_after: BTreeMap<EntityId, cad_db::DbEntity> = BTreeMap::new();
        let mut deleted_entities: BTreeSet<EntityId> = BTreeSet::new();
        let mut layer_remaps: Vec<(LayerId, LayerId)> = Vec::new();
        for plan in &plans {
            for (id, before, after) in &plan.renamed_blocks {
                block_changes.push((*id, Some(after.clone())));
                block_patches.push(BlockPatch {
                    id: *id,
                    before: Some(before.clone()),
                    after: Some(after.clone()),
                });
            }
            for (id, before) in &plan.deleted_blocks {
                block_changes.push((*id, None));
                block_patches.push(BlockPatch {
                    id: *id,
                    before: Some(before.clone()),
                    after: None,
                });
            }
            for (id, before, after) in &plan.renamed_layers {
                layer_changes.push((*id, Some(after.clone())));
                layer_patches.push(LayerPatch {
                    id: *id,
                    before: Some(before.clone()),
                    after: Some(after.clone()),
                });
            }
            for (id, before) in &plan.deleted_layers {
                layer_changes.push((*id, None));
                layer_patches.push(LayerPatch {
                    id: *id,
                    before: Some(before.clone()),
                    after: None,
                });
            }
            for (id, before, after) in &plan.updated_entities {
                entity_before.entry(*id).or_insert_with(|| before.clone());
                entity_after.insert(*id, after.clone());
            }
            for (id, before) in &plan.deleted_entities {
                entity_before.entry(*id).or_insert_with(|| before.clone());
                entity_after.remove(id);
                deleted_entities.insert(*id);
            }
            layer_remaps.extend(plan.layer_remaps.iter().copied());
            for (row_name, row) in &plan.removed_xref_rows {
                xref_changes.push((row_name.clone(), None));
                xref_patches.push(XrefPatch {
                    name: row_name.clone(),
                    before: Some(row.clone()),
                    after: None,
                });
            }
        }
        // Compose every plan's entity changes into one net before/after per
        // entity (plans were computed sequentially on a scratch copy).
        let mut entity_changes: Vec<(EntityId, Option<cad_db::DbEntity>)> = Vec::new();
        let mut entity_patches: Vec<DrawingPatch> = Vec::new();
        let mut deleted_sorted: Vec<EntityId> = deleted_entities.iter().copied().collect();
        deleted_sorted.sort_by_key(|id| id.0);
        for id in deleted_sorted {
            let Some(before) = entity_before.get(&id).cloned() else {
                continue;
            };
            let state = drawing.entity_display_state(id);
            entity_patches.push(drawing_patch_deleted(id, before, state));
            entity_changes.push((id, None));
        }
        let mut updated_sorted: Vec<EntityId> = entity_after
            .keys()
            .copied()
            .filter(|id| !deleted_entities.contains(id))
            .collect();
        updated_sorted.sort_by_key(|id| id.0);
        for id in updated_sorted {
            let Some(after) = entity_after.get(&id).cloned() else {
                continue;
            };
            let before = entity_before
                .get(&id)
                .cloned()
                .unwrap_or_else(|| after.clone());
            entity_patches.push(drawing_patch(id, Some(before), Some(after.clone())));
            entity_changes.push((id, Some(after)));
        }
        let label = "XREF INSERT";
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
        // Merged blocks drop their member entities and merged layers move their
        // references to the local id; clean session state the same way detach
        // does and remap an active owned layer to the reused local layer.
        if !deleted_entities.is_empty() {
            session
                .hidden_entities
                .retain(|reference| !deleted_entities.contains(&reference.entity));
            session
                .selection
                .retain(|reference| !deleted_entities.contains(&reference.entity));
        }
        if let Some((_, local)) = layer_remaps
            .iter()
            .find(|(owned, _)| *owned == session.active_layer)
        {
            session.active_layer = *local;
        }
        let mut diagnostics = Vec::new();
        for plan in &plans {
            let name = &plan.reference.name;
            let kept_member_count = plan
                .member_count
                .saturating_sub(plan.deleted_entities.len());
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.inserted".into(),
                message: format!(
                    "XREF: inserted '{name}' ({} namespaced block definition(s) stripped to \
                     local names, {} merged into existing local block(s), {} xref-dependent \
                     layer(s) stripped to local names, {} merged into existing local layer(s), \
                     {} member entity and {} placement INSERT row(s) kept with their ids, \
                     external-reference row removed)",
                    plan.owned_block_count,
                    plan.merged_blocks.len(),
                    plan.owned_layer_count,
                    plan.merged_layers.len(),
                    kept_member_count,
                    plan.instance_count
                ),
            });
            if !plan.shared_layers.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "xref.insert_shared_layers".into(),
                    message: format!(
                        "XREF: inserted '{name}' updated shared xref-dependent layer(s) {} in \
                         place; surviving host entities using those rows follow the local layer \
                         because their layer references were retargeted or the layer id is \
                         unchanged",
                        plan.shared_layers.join(", ")
                    ),
                });
            }
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.insert_tables_not_bound".into(),
            message: "XREF: text/dimension/multileader styles and linetypes are not namespaced \
                      by the xref import and were not renamed by INSERT; every entity and layer \
                      reference was required to resolve in this drawing before the insert"
                .into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.insert_summary".into(),
            message: format!(
                "XREF: inserted {} external reference(s) in one transaction (one revision and \
                 one ChangeSet); undo restores the external-reference rows and the previous \
                 block/layer rows and entity references",
                plans.len()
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
