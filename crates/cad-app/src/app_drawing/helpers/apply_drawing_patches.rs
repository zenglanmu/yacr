#![allow(unused_imports, unused_macros)]
use super::*;

/// Apply one retained history step to a database (used by undo/redo).
///
/// `forward` selects the `after` side (redo); otherwise the `before` side is
/// applied (undo). The entity batch, the block batch, the layer batch, the
/// layout batch, the style batch and the linetype batch are all selected the
/// same way and committed through the database's **history-replay** write path
/// ([`DrawingDatabase::replay_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes`]),
/// together with each re-applied side's captured display state, so a patch that
/// no longer matches the store is refused, never silently force-written. That
/// path owns the phase order (layout/layer/block creates before member moves,
/// display states after the entity rows, block deletes, layer deletes and then
/// layout deletes after the references leave), so undo and redo never reorder
/// manually, and the display restore plus any layer/layout/style/linetype
/// restore land in the **same** revision and `ChangeSet` instead of being
/// second, unreported mutations.
///
/// # New writes are geometry-validated; a replay restores stored rows
///
/// Both directions install rows that were **read out of this database** when the
/// step was recorded, so they go through the replay entry point rather than the
/// new-write one. The difference is exactly one rule: replay skips
/// `validate_geometry` and writes the recorded row back byte-for-byte.
///
/// The reason is an asymmetry this crate does not hide: the importer is
/// deliberately permissive and can store geometry the **write** validator
/// rejects (the real-machine fixture has a zero-length line inside a block
/// definition / paper layout). A command can never create such a row, but the
/// database can already hold one. Re-validating on the way back in made undo
/// refuse to restore the database's own previous state — `Invariant("invalid
/// entity geometry: line is zero length")` with nothing restored, which broke the
/// undo step for any drawing containing such content (not just LAYDEL: erasing
/// and undoing that same row failed too).
///
/// Referential integrity is **not** relaxed by the replay: layer/block/layout
/// existence (including ids the same step restores), the `SpaceId` shape, an
/// `INSERT`'s block target, the display-state rules, the block member-list
/// invariant, the table-batch rules and the layer-lock rule all still run, so a
/// step that no longer matches the store is still refused. And no command gains a
/// way to skip geometry validation: `validate_geometry` is unchanged and the
/// replay mode is a crate-private parameter of the combined apply path.
///
/// The whole step is one argument (not one slice per kind) so a caller cannot
/// forget the linetype rows the step carries.
///
/// A step carrying BIM element rows takes the **other** branch: those rows are
/// replace-only `bim` blocks applied by
/// [`DrawingDatabase::apply_bim_updates`], the same one-revision path the edit
/// itself used. [`cad_history::DrawingHistoryStep`] refuses a step that mixes
/// them with the record's batches or a linetype row, so the two branches are
/// mutually exclusive and one undo can never span two revisions.
///
/// A step carrying parameter or binding patches takes the **parametric** branch
/// first: the rows are swapped by direction and applied through
/// [`DrawingDatabase::apply_parametric_update`], which re-derives the element
/// geometry from the restored table/bindings. The record's entity patches are
/// not replayed on that branch — the validator already restricts a parametric
/// step to entity patches only, and the geometry is derived, not stored (ADR-0043
/// D7). The BIM branch stays exclusive and is reached only when no parameter
/// patch is present.
pub(crate) fn apply_drawing_patches(
    drawing: &mut DrawingDatabase,
    reason: &str,
    transaction: TransactionId,
    step: &cad_history::DrawingHistoryStep,
    forward: bool,
) -> CadResult<ChangeSet> {
    // A BIM definition-table step takes the whole-table definition path.
    if let Some(result) = super::super::bim_definition_replay::bim_definition_step(
        drawing,
        transaction,
        reason,
        step,
        forward,
    ) {
        return result;
    }
    if let Some(result) =
        super::super::material_replay::material_step(drawing, transaction, reason, step, forward)
    {
        return result;
    }
    // A display-settings step takes the whole-record display path.
    if let Some(result) =
        super::super::display_replay::display_step(drawing, transaction, reason, step, forward)
    {
        return result;
    }
    // A georeference step takes the whole-slot georeference path.
    if let Some(result) = super::super::georeference_replay::georeference_step(
        drawing,
        transaction,
        reason,
        step,
        forward,
    ) {
        return result;
    }
    // A construction-guide step takes the whole-table guide path.
    if let Some(result) =
        super::super::guide_replay::guide_step(drawing, transaction, reason, step, forward)
    {
        return result;
    }
    // A section-plane step takes the whole-slot section path.
    if let Some(result) =
        super::super::section_replay::section_step(drawing, transaction, reason, step, forward)
    {
        return result;
    }
    // A scene step takes the scene-table path.
    if let Some(result) =
        super::super::scene_replay::scene_step(drawing, transaction, reason, step, forward)
    {
        return result;
    }
    // A named-view step takes the view-table write path.
    if !step.view_patches.is_empty() {
        return super::super::view_replay::replay_view_patches(
            drawing,
            transaction,
            reason,
            step,
            forward,
        );
    }
    // A parametric step replays through `apply_parametric_update` (geometry
    // derived from the restored table); a group step through `apply_group_changes`.
    if !step.group_patches.is_empty() {
        let patches: Vec<cad_db::GroupPatch> = step
            .group_patches
            .iter()
            .map(|patch| cad_db::GroupPatch {
                seq: patch.seq,
                before: if forward {
                    patch.before.clone()
                } else {
                    patch.after.clone()
                },
                after: if forward {
                    patch.after.clone()
                } else {
                    patch.before.clone()
                },
            })
            .collect();
        return drawing.apply_group_changes(reason, transaction, &patches);
    }
    if !step.param_patches.is_empty() || !step.param_binding_patches.is_empty() {
        let param_patches: Vec<cad_db::ParamPatch> = step
            .param_patches
            .iter()
            .map(|patch| cad_db::ParamPatch {
                seq: patch.seq,
                before: if forward {
                    patch.before.clone()
                } else {
                    patch.after.clone()
                },
                after: if forward {
                    patch.after.clone()
                } else {
                    patch.before.clone()
                },
            })
            .collect();
        let binding_patches: Vec<cad_db::ParamBindingPatch> = step
            .param_binding_patches
            .iter()
            .map(|patch| cad_db::ParamBindingPatch {
                id: patch.id,
                before: if forward {
                    patch.before.clone()
                } else {
                    patch.after.clone()
                },
                after: if forward {
                    patch.after.clone()
                } else {
                    patch.before.clone()
                },
                before_geometry: if forward {
                    patch.before_geometry.clone()
                } else {
                    patch.after_geometry.clone()
                },
                after_geometry: if forward {
                    patch.after_geometry.clone()
                } else {
                    patch.before_geometry.clone()
                },
            })
            .collect();
        return drawing
            .apply_parametric_update(reason, transaction, &param_patches, &binding_patches)
            .map(|outcome| outcome.changes);
    }
    if !step.bim_patches.is_empty() {
        let bim_changes: Vec<(EntityId, Option<cad_db::BimElement>)> = step
            .bim_patches
            .iter()
            .map(|patch| {
                (
                    patch.id,
                    if forward {
                        patch.after.clone()
                    } else {
                        patch.before.clone()
                    },
                )
            })
            .collect();
        // A mixed step is the create/delete shape (an entity and its `bim`
        // block written together), replayed through the one-revision combined
        // path. A BIM-only step keeps its own write path.
        if step.record.patches.is_empty() {
            let patches: Vec<cad_db::BimPatch> = step
                .bim_patches
                .iter()
                .map(|patch| cad_db::BimPatch {
                    id: patch.id,
                    before: if forward {
                        patch.before.clone()
                    } else {
                        patch.after.clone()
                    },
                    after: if forward {
                        patch.after.clone()
                    } else {
                        patch.before.clone()
                    },
                })
                .collect();
            return drawing.apply_bim_patches(reason, transaction, &patches);
        }
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = step
            .record
            .patches
            .iter()
            .map(|patch| {
                (
                    patch.id,
                    if forward {
                        patch.after.clone()
                    } else {
                        patch.before.clone()
                    },
                )
            })
            .collect();
        return drawing.replay_entity_changes_with_bim(
            reason,
            transaction,
            entity_changes,
            &bim_changes,
        );
    }
    let patches = &step.record.patches;
    let block_patches = &step.record.block_patches;
    let layer_patches = &step.record.layer_patches;
    let layout_patches = &step.record.layout_patches;
    let style_patches = &step.record.style_patches;
    let dim_style_patches = &step.record.dim_style_patches;
    let mleader_style_patches = &step.record.mleader_style_patches;
    let changes: Vec<(EntityId, Option<DbEntity>)> = patches
        .iter()
        .map(|p| {
            (
                p.id,
                if forward {
                    p.after.clone()
                } else {
                    p.before.clone()
                },
            )
        })
        .collect();
    let block_changes: Vec<(BlockId, Option<cad_db::BlockRow>)> = block_patches
        .iter()
        .map(|p| {
            (
                p.id,
                if forward {
                    p.after.clone()
                } else {
                    p.before.clone()
                },
            )
        })
        .collect();
    let layer_changes: Vec<(LayerId, Option<cad_db::LayerRow>)> = layer_patches
        .iter()
        .map(|p| {
            (
                p.id,
                if forward {
                    p.after.clone()
                } else {
                    p.before.clone()
                },
            )
        })
        .collect();
    let layout_changes: Vec<(LayoutId, Option<cad_db::LayoutRow>)> = layout_patches
        .iter()
        .map(|p| {
            (
                p.id,
                if forward {
                    p.after.clone()
                } else {
                    p.before.clone()
                },
            )
        })
        .collect();
    // Only a side that exists can carry a display state; the shared write path
    // applies it after the entity rows, so an inserted side works too.
    let display: Vec<(EntityId, Option<cad_db::EntityDisplayState>)> = patches
        .iter()
        .filter_map(|patch| {
            let (entity, state) = if forward {
                (&patch.after, &patch.after_state)
            } else {
                (&patch.before, &patch.before_state)
            };
            entity.as_ref()?;
            state.clone().map(|state| (patch.id, Some(state)))
        })
        .collect();
    let style_changes: Vec<(StyleId, Option<cad_db::Style>)> = style_patches
        .iter()
        .map(|p| {
            (
                p.id,
                if forward {
                    p.after.clone()
                } else {
                    p.before.clone()
                },
            )
        })
        .collect();
    // The text-style extra fields ride the same patch: a `STYLE SET` that only
    // touched the font/height/flag fields stages equal rows and the real
    // difference here, so undo/redo must restore this side too.
    let style_attribute_changes: Vec<(StyleId, Option<cad_db::StyleAttributes>)> = style_patches
        .iter()
        .filter_map(|p| {
            let state = if forward {
                &p.attributes.after
            } else {
                &p.attributes.before
            };
            match (state.clone(), &p.attributes) {
                (Some(attributes), _) => Some((p.id, Some(attributes))),
                (None, branch) => {
                    let had_any = if forward {
                        branch.before.is_some()
                    } else {
                        branch.after.is_some()
                    };
                    had_any.then_some((p.id, None))
                }
            }
        })
        .collect();
    let dim_style_changes: Vec<(DimStyleId, Option<cad_db::DimStyle>)> = dim_style_patches
        .iter()
        .map(|p| {
            (
                p.id,
                if forward {
                    p.after.clone()
                } else {
                    p.before.clone()
                },
            )
        })
        .collect();
    let mleader_style_changes: Vec<(MLeaderStyleId, Option<cad_db::MLeaderStyle>)> =
        mleader_style_patches
            .iter()
            .map(|p| {
                (
                    p.id,
                    if forward {
                        p.after.clone()
                    } else {
                        p.before.clone()
                    },
                )
            })
            .collect();
    let linetype_changes: Vec<(LinetypeId, Option<cad_db::LineType>)> = step
        .linetype_patches
        .iter()
        .map(|p| {
            (
                p.id,
                if forward {
                    p.after.clone()
                } else {
                    p.before.clone()
                },
            )
        })
        .collect();
    // An `-XREF DETACH` / `-XREF UNLOAD` step carries the xref metadata rows
    // beside any block/entity/layer cascade it deleted; the xref-aware replay
    // path applies all of it in the same single revision.
    if !step.xref_patches.is_empty() {
        let xref_changes: Vec<(String, Option<cad_db::ExternalReference>)> = step
            .xref_patches
            .iter()
            .map(|patch| {
                (
                    patch.name.clone(),
                    if forward {
                        patch.after.clone()
                    } else {
                        patch.before.clone()
                    },
                )
            })
            .collect();
        return drawing.replay_drawing_changes_with_blocks_display_layers_and_xrefs(
            reason,
            transaction,
            &block_changes,
            changes,
            &display,
            &layer_changes,
            &xref_changes,
        );
    }
    drawing.replay_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
        reason,
        transaction,
        &block_changes,
        changes,
        &display,
        &layer_changes,
        &layout_changes,
        cad_db::StyleTableChanges {
            styles: &style_changes,
            style_attributes: &style_attribute_changes,
            dim_styles: &dim_style_changes,
            mleader_styles: &mleader_style_changes,
        },
        &linetype_changes,
    )
}
