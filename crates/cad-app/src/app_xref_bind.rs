//! `-XREF BIND <name...>`: merge a loaded, directly attached external
//! reference's namespaced symbols into the xref `<prefix>$<n>$<name>` namespace.
//!
//! The whole invocation is planned before anything mutates, and the commit is
//! **one revision / one `ChangeSet` / one undo step**:
//!
//! 1. resolve every typed name against the original drawing (unknown /
//!    ambiguous / empty names refuse the whole line);
//! 2. [`cad_db::DrawingDatabase::plan_xref_bind`] plans each unique reference
//!    against a scratch copy that already carries the earlier names' renamed
//!    layers, so two references that want the same `<prefix>$<n>$<name>` slot
//!    get the next deterministic slot instead of colliding;
//! 3. the combined batch keeps the namespaced `<name>$0$...` blocks (advancing
//!    the `$<n>$` slot on a conflict) and renames `<name>|...` xref-dependent
//!    layers to `<name>$0$<layer>` (advancing on a conflict, clearing
//!    `xref_dependent`), removes the external-reference row and records the
//!    before/after block, layer and xref patches in one undo step.
//!
//! Ids are kept, so every reference to a renamed symbol (member `layer`,
//! `INSERT` `block`, nested block references, display-state visibility
//! memberships, layout viewport layer overrides) follows automatically without
//! rewriting entity rows. The target xref block keeps its name and becomes a
//! plain local block; its top-level placement `INSERT`s are kept verbatim.
//!
//! Bind is a bounded subset: only a `loaded` direct reference with a static
//! provenance block, no owned nested reference rows, no opaque/proxy members,
//! no locked members/layers and fully resolved text/dimstyle/mleader-style and
//! linetype symbols is bindable. Every other case refuses with a stable
//! `xref.bind_*` code and writes nothing. Styles, dimstyles, multileader styles
//! and linetypes are **not** namespaced by the xref import and are therefore
//! never renamed or claimed as bound.
//!
//! The persisted external-reference row shape is unchanged (no minor bump).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use cad_db::{BlockPatch, LayerPatch, XrefBindPlan, XrefPatch};
use cad_domain::{BlockId, EntityId, LayerId, TransactionId};
use cad_history::DrawingUndoRecord;
use std::collections::BTreeSet;
use std::sync::Arc;

impl Application {
    /// `-XREF BIND <name...>`: bind loaded directly attached external
    /// references into the xref `<prefix>$<n>$<name>` namespace.
    ///
    /// The whole invocation (all names) is planned first; any refusal leaves
    /// the database, revision, history and session untouched. Duplicate names
    /// (including two spellings that resolve to the same reference) apply once.
    pub(crate) fn xref_bind(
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
                "xref.bind_name_empty: -XREF BIND needs at least one reference name".into(),
            ));
        }
        let drawing = document_drawing(self, command)?.as_ref().clone();
        let mut staged: BTreeSet<String> = BTreeSet::new();
        let mut plans: Vec<XrefBindPlan> = Vec::new();
        let mut scratch = drawing.clone();
        for name in names {
            // Resolve against the original rows so a duplicate name (or two
            // spellings of one reference) is applied once, then plan on the
            // scratch copy so earlier BIND renames are visible to later names.
            let reference = drawing.resolve_xref_named(name, "bind")?;
            if !staged.insert(reference.name.clone()) {
                continue;
            }
            let plan = scratch.plan_xref_bind(&reference.name)?;
            scratch.apply_xref_bind_plan(&plan, "XREF BIND", TransactionId(0))?;
            plans.push(plan);
        }
        if plans.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "xref.bind_none".into(),
                    message: "XREF: nothing was bound; the drawing is unchanged".into(),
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
        for plan in &plans {
            for (id, before, after) in &plan.renamed_blocks {
                block_changes.push((*id, Some(after.clone())));
                block_patches.push(BlockPatch {
                    id: *id,
                    before: Some(before.clone()),
                    after: Some(after.clone()),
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
            for (row_name, row) in &plan.removed_xref_rows {
                xref_changes.push((row_name.clone(), None));
                xref_patches.push(XrefPatch {
                    name: row_name.clone(),
                    before: Some(row.clone()),
                    after: None,
                });
            }
        }
        let label = "XREF BIND";
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_xrefs(
            label,
            transaction,
            &block_changes,
            Vec::new(),
            &[],
            &layer_changes,
            &xref_changes,
        )?;
        let record = DrawingUndoRecord {
            transaction,
            label: label.to_string(),
            patches: Vec::new(),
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
        // Ids are unchanged, so session selection/hidden sets and the active
        // layer stay valid; nothing needs to be dropped.
        let mut diagnostics = Vec::new();
        for plan in &plans {
            let name = &plan.reference.name;
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.bound".into(),
                message: format!(
                    "XREF: bound '{name}' ({} namespaced block definition(s) and {} \
                     xref-dependent layer(s) named in the `<prefix>$n$` xref namespace, {} \
                     member entity and {} placement INSERT row(s) kept with their ids, \
                     external-reference row removed)",
                    plan.owned_block_count,
                    plan.owned_layer_count,
                    plan.member_count,
                    plan.instance_count
                ),
            });
            if !plan.shared_layers.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "xref.bind_shared_layers".into(),
                    message: format!(
                        "XREF: bound '{name}' renamed shared xref-dependent layer(s) {} in place; \
                         surviving host entities using those rows follow the renamed namespace \
                         layer \
                         because the layer id is unchanged",
                        plan.shared_layers.join(", ")
                    ),
                });
            }
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.bind_tables_not_bound".into(),
            message: "XREF: text/dimension/multileader styles and linetypes are not namespaced \
                      by the xref import and were not renamed by BIND; every entity and layer \
                      reference was required to resolve in this drawing before the bind"
                .into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.bind_summary".into(),
            message: format!(
                "XREF: bound {} external reference(s) in one transaction (one revision and one \
                 ChangeSet); undo restores the external-reference rows and the namespaced \
                 block/layer names",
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
