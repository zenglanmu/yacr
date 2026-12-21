//! `-XREF ATTACH <name> <path> [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz]
//! [ROTATE deg] [INSERT x y [z]]`: create a new external reference at runtime.
//!
//! The command reuses the runtime merge entry the open-time splice and
//! `-XREF RELOAD`/`-XREF PATH` share, and lands **one revision / one
//! `ChangeSet` / one undo step**:
//!
//! 1. validate the typed parameters before touching the host drawing (name /
//!    path non-empty, finite positive per-axis scales, finite rotation, finite
//!    insertion point) and refuse a duplicate external-reference name or block
//!    name with stable `xref.attach_*` codes;
//! 2. require the host's external-reference read policy in the payload and
//!    re-read/parse the referenced drawing through
//!    [`cad_connector_acadrust::load_runtime_xref`] under the same lexical path
//!    policy, byte budget, cycle stack and depth rule as `RELOAD`/`PATH`
//!    (missing / unreadable / corrupt / refused-path / cycle / depth / budget /
//!    browser-unavailable are stable refusals, never a truncated merge);
//! 3. [`cad_connector_acadrust::plan_xref_attach`] plans the new `<name>` xref
//!    block (base point at the origin), namespaced `<name>$0$...` blocks,
//!    xref-dependent `<name>|...` layers, merged member entities, nested xref
//!    rows, the new `tables/xrefs.json` row and one model-space placement
//!    `INSERT` whose `SemanticGeometry::Insert.transform` is
//!    `T(insertion) · Rz(rotation) · S(sx, sy, sz)`;
//! 4. only after every refusal point is passed does one combined batch create
//!    the rows and record the undo entry (`XrefPatch` before `None` → after
//!    `Some`). Undo removes the placement INSERT, members, namespaced blocks,
//!    xref-dependent layers and the xref row in one step; redo restores them.
//!
//! The persisted xref row shape is unchanged (no new fields, no minor bump):
//! `name`/`raw_path`/`resolved_path`/`block`/`overlay`/`depth`/`status`/
//! `reason` already express an attachment, while insertion point, scale and
//! rotation live in the placement `INSERT`'s transform. `SCALE s` fills all
//! three axes with `s` (preserving the original one-value grammar) and
//! `SCALE sx sy sz` applies independent factors; the uniform form is reported
//! as `xref.attach_scale_uniform`, the per-axis form as
//! `xref.attach_scale_axes`. `INSERT x y` keeps `Z = 0` and `INSERT x y z`
//! places the reference on a Z coordinate. The new xref block base point is the
//! origin because this build does not read the referenced drawing's `$INSBASE`
//! (reported as `xref.attach_base_point_default`); no unit factor is applied.
//!
//! # Bounded synchronous carve-out
//!
//! Like `RELOAD`/`PATH`, the read/parse/merge runs synchronously on the command
//! thread with hard limits instead of an unbounded parse: 64 MiB per referenced
//! file, 128 MiB per attach tree and 200,000 materialized entities. Exceeding
//! any of them is a stable `xref.attach_budget` refusal, never a truncated
//! merge. Moving this to a background worker with progress/cancellation is a
//! follow-up; this carve-out is deliberate and bounded.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::next_transaction_id;
use crate::app_utility::document_drawing;
use crate::command_payload::{XrefAttachSpec, XrefRuntimeCommand};
use cad_connector_acadrust::{
    load_runtime_xref, plan_xref_attach, XrefAttachJob, XrefMergeOutcome,
};
use cad_db::{
    BlockPatch, BlockRow, DbEntity, EntityDisplayState, ExternalReference, LayerPatch, LayerRow,
    XrefPatch,
};
use cad_domain::{
    BlockId, EntityId, LayerId, ObjectId, Point3, SemanticGeometry, SpaceId, Transform3, WorldAxis,
};
use cad_history::{DrawingPatch, DrawingUndoRecord};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Largest accepted `-XREF ATTACH` per-axis scale, matching the `INSERT`
/// placement bound.
const ATTACH_MAX_SCALE: f64 = 1.0e6;
/// Largest accepted absolute `-XREF ATTACH` rotation, in degrees, matching the
/// `INSERT` placement bound.
const ATTACH_MAX_ROTATION_DEG: f64 = 1.0e6;
/// Smallest accepted linear-part determinant of the placement transform.
const ATTACH_MIN_DETERMINANT: f64 = 1e-12;

impl Application {
    /// `-XREF ATTACH`: re-read one referenced drawing and attach it as a new
    /// directly attached (or overlay) external reference in one transaction.
    pub(crate) fn xref_attach(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        payload: &XrefRuntimeCommand,
        spec: &XrefAttachSpec,
    ) -> CadResult<CommandOutcome> {
        let name = spec.name.trim();
        if name.is_empty() {
            return Err(CadError::InvalidInput(
                "xref.attach_name_empty: -XREF ATTACH needs a non-empty reference name".into(),
            ));
        }
        if name.contains(['\r', '\n']) {
            return Err(CadError::InvalidInput(
                "xref.attach_invalid_argument: -XREF ATTACH reference name must be a single \
                 line"
                    .into(),
            ));
        }
        let characters = name.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(CadError::InvalidInput(format!(
                "xref.attach_invalid_argument: -XREF ATTACH allows at most \
                 {MAX_TOOL_TEXT_CHARS} characters in the reference name, got {characters}"
            )));
        }
        let raw_path = spec.raw_path.trim();
        if raw_path.is_empty() {
            return Err(CadError::InvalidInput(
                "xref.attach_path_empty: -XREF ATTACH needs a non-empty referenced file path"
                    .into(),
            ));
        }
        if raw_path.contains(['\r', '\n']) {
            return Err(CadError::InvalidInput(
                "xref.attach_invalid_argument: -XREF ATTACH referenced file path must be a \
                 single line"
                    .into(),
            ));
        }
        if spec
            .scale
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0 || *value > ATTACH_MAX_SCALE)
        {
            return Err(CadError::InvalidInput(format!(
                "xref.attach_invalid_scale: each -XREF ATTACH scale (X, Y and Z) must be finite, \
                 positive and at most {ATTACH_MAX_SCALE}; got X={}, Y={}, Z={}",
                spec.scale[0], spec.scale[1], spec.scale[2]
            )));
        }
        if !spec.rotation_degrees.is_finite()
            || spec.rotation_degrees.abs() > ATTACH_MAX_ROTATION_DEG
        {
            return Err(CadError::InvalidInput(format!(
                "xref.attach_invalid_rotation: -XREF ATTACH rotation must be finite and within \
                 ±{ATTACH_MAX_ROTATION_DEG} degrees, got {}",
                spec.rotation_degrees
            )));
        }
        if spec.insertion.iter().any(|value| !value.is_finite()) {
            return Err(CadError::InvalidInput(
                "xref.attach_invalid_insert: -XREF ATTACH insertion point (X, Y and Z) must be \
                 finite"
                    .into(),
            ));
        }
        let drawing = document_drawing(self, command)?.as_ref().clone();
        // Name conflicts are decided before any file is read: a duplicate
        // reference row or a surviving block with the requested name refuses
        // with zero writes.
        if let Some(existing) = drawing
            .external_references()
            .find(|reference| reference.name.eq_ignore_ascii_case(name))
        {
            return Err(CadError::InvalidInput(format!(
                "xref.attach_name_collision: this drawing already has an external reference \
                 named '{}'; detach it first or choose another name",
                existing.name
            )));
        }
        if let Some(existing) = drawing.block_by_name(name) {
            return Err(CadError::InvalidInput(format!(
                "xref.attach_block_collision: this drawing already has a block named '{}' (id \
                 {}); a new external reference would collide with it",
                name, existing.id.0
            )));
        }
        // The placement INSERT lands on the session's active layer (the
        // XREFLAYER system variable is not modeled in this build); a missing or
        // locked layer refuses before reading the file.
        let placement_layer = session.active_layer;
        let placement_layer_name = drawing
            .layers()
            .find(|layer| layer.id == placement_layer)
            .map(|layer| layer.name.clone())
            .ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "xref.attach_placement_layer_missing: the active layer {} does not exist; \
                     the placement INSERT could not be created",
                    placement_layer.0
                ))
            })?;
        if drawing.layer_locked(placement_layer) {
            return Err(CadError::InvalidInput(format!(
                "xref.attach_locked: the placement INSERT would land on the locked active layer \
                 '{placement_layer_name}'; unlock the layer first"
            )));
        }
        // `T(insertion) · Rz(rotation) · S(sx, sy, sz)` (block base point at the
        // origin). Same convention as `INSERT` and the importer/exporter.
        let scale_transform = Transform3 {
            matrix: [
                [spec.scale[0], 0.0, 0.0, 0.0],
                [0.0, spec.scale[1], 0.0, 0.0],
                [0.0, 0.0, spec.scale[2], 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        };
        let rotation = Transform3::rotation_axis(
            WorldAxis::Z,
            spec.rotation_degrees.to_radians(),
            Point3::default(),
        );
        let placement_transform = Transform3::translation(Point3 {
            x: spec.insertion[0],
            y: spec.insertion[1],
            z: spec.insertion[2],
        })
        .matrix_mul(&rotation)
        .matrix_mul(&scale_transform);
        let determinant = placement_transform.determinant();
        if !placement_transform
            .matrix
            .iter()
            .flatten()
            .all(|value| value.is_finite())
            || !determinant.is_finite()
            || determinant.abs() < ATTACH_MIN_DETERMINANT
        {
            return Err(CadError::InvalidInput(
                "xref.attach_invalid_scale: -XREF ATTACH placement is not a finite invertible \
                 affine transform"
                    .into(),
            ));
        }
        let loaded = load_runtime_xref(
            raw_path,
            payload.options.as_ref(),
            payload.host_path.as_deref(),
        )
        .map_err(|error| {
            crate::app_xref_reload::runtime_load_error("attach", name, raw_path, error)
        })?;
        let resolved_path = loaded.normalized_path.clone();
        let job = XrefAttachJob {
            name: name.to_string(),
            overlay: spec.overlay,
            new_raw_path: raw_path.to_string(),
            resolved_path: resolved_path.clone(),
            drawing: loaded.drawing,
            placement_layer,
            placement_transform,
        };
        let outcome = plan_xref_attach(&drawing, "attach", &[job])?;
        // Identify the new rows for the user-facing diagnostics before moving
        // the outcome into the combined batch.
        let xref_block_id = outcome.block_rows.iter().find_map(|(id, before, row)| {
            if before.is_none()
                && row
                    .metadata
                    .as_ref()
                    .is_some_and(|metadata| metadata.name.eq_ignore_ascii_case(name))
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
        let label = "XREF ATTACH";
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
        let uniform_scale = spec.scale[0] == spec.scale[1] && spec.scale[1] == spec.scale[2];
        let scale_text = if uniform_scale {
            format!("uniform scale {}", spec.scale[0])
        } else {
            format!(
                "scale ({}, {}, {})",
                spec.scale[0], spec.scale[1], spec.scale[2]
            )
        };
        let mut diagnostics = merge_diagnostics;
        diagnostics.push(Diagnostic {
            object: placement_entity_id.map(|id| ObjectId(id.0)),
            code: "xref.attached".into(),
            message: format!(
                "XREF: attached '{name}' from '{raw_path}' (resolved '{resolved_path}') as {} at \
                 ({}, {}, {}) with {scale_text} and rotation {} deg; new xref block {} now owns \
                 {member_count} member entity row(s) and placement INSERT {} on layer \
                 '{placement_layer_name}'",
                if spec.overlay {
                    "overlay"
                } else {
                    "attachment"
                },
                spec.insertion[0],
                spec.insertion[1],
                spec.insertion[2],
                spec.rotation_degrees,
                block_text,
                placement_text,
            ),
        });
        if uniform_scale {
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.attach_scale_uniform".into(),
                message: format!(
                    "XREF: SCALE is one uniform factor applied to X/Y/Z ({})",
                    spec.scale[0]
                ),
            });
        } else {
            diagnostics.push(Diagnostic {
                object: None,
                code: "xref.attach_scale_axes".into(),
                message: format!(
                    "XREF: per-axis scale is applied to X/Y/Z ({}, {}, {})",
                    spec.scale[0], spec.scale[1], spec.scale[2]
                ),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.attach_base_point_default".into(),
            message: "XREF: the new xref block base point is the origin; this build does not \
                      read the referenced drawing's `$INSBASE` and applies no unit factor"
                .into(),
        });
        diagnostics.push(Diagnostic {
            object: None,
            code: "xref.attach_summary".into(),
            message: "XREF: attached 1 external reference in one transaction (one revision and \
                      one ChangeSet); undo removes the placement INSERT, the merged member \
                      entities, the namespaced block definitions and the xref-dependent layers"
                .into(),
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
