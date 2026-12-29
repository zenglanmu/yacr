#![allow(unused_imports, unused_macros)]
// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::*;

impl Application {
    /// Dispatch one `CommandPayload::Layout` input.
    pub(crate) fn layout_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Layout(payload) = &command.payload else {
            return Err(CadError::InvalidInput(
                "layout.invalid_payload: the command needs a Layout payload".into(),
            ));
        };
        match payload.as_ref() {
            LayoutPayload::List => {
                let rows = self.layout_rows(command.document)?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: if rows.is_empty() {
                        vec![Diagnostic {
                            object: None,
                            code: "layout.list.empty".into(),
                            message: "LAYOUT LIST: the drawing has no paper layouts".into(),
                        }]
                    } else {
                        rows.iter()
                            .map(|(id, name, viewports)| Diagnostic {
                                object: None,
                                code: "layout.list".into(),
                                message: format!(
                                    "layout {}: {} ({viewports} viewport(s))",
                                    id.0, name
                                ),
                            })
                            .collect()
                    },
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::New { name } => {
                let name = validate_layout_name(name)?;
                self.create_layout_with_name(command, &name, "layout-new", "layout.created")
            }
            LayoutPayload::Rename { old, new } => {
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let (id, resolved, _) = resolve_layout_name(&drawing, old)?;
                let new = validate_layout_name(new)?;
                if find_layout_named(&drawing, &new, Some(id)).is_some() {
                    return Err(CadError::InvalidInput(format!(
                        "layout.duplicate_name: a layout named {:?} already exists",
                        new
                    )));
                }
                let before = layout_row(&drawing, id);
                let transaction = next_transaction_id();
                let mut candidate = drawing;
                let change_set = candidate.rename_layout(id, &new, transaction, "rename layout")?;
                let after = layout_row(&candidate, id);
                self.publish_layout_record(
                    document_id,
                    candidate,
                    transaction,
                    "layout-rename",
                    vec![layout_patch(id, before, after)],
                )?;
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layout.renamed".into(),
                        message: format!(
                            "LAYOUT RENAME: renamed layout {} from {:?} to {:?}",
                            id.0, resolved, new
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::Delete { name } => {
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let rows = crate::render_scene::layout_descriptors(&drawing);
                let (id, resolved, _) = resolve_layout_name(&drawing, name)?;
                if rows.len() <= 1 {
                    return Err(CadError::InvalidInput(format!(
                        "layout.last_layout: cannot delete layout {} ({:?}); it is the only \
                         paper layout",
                        id.0, resolved
                    )));
                }
                let before = layout_row(&drawing, id);
                let transaction = next_transaction_id();
                let linked_frames: std::collections::BTreeSet<EntityId> = drawing
                    .layout(id)
                    .map(|layout| {
                        layout
                            .viewports
                            .iter()
                            .filter_map(|viewport| viewport.frame)
                            .collect()
                    })
                    .unwrap_or_default();
                let paper_entities: Vec<cad_db::DbEntity> = drawing
                    .entities()
                    .filter(|entity| entity.space == SpaceId::Paper(id))
                    .cloned()
                    .collect();
                let removed_paper_entities = paper_entities
                    .iter()
                    .filter(|entity| !linked_frames.contains(&entity.id))
                    .count();
                let remaining_layouts: Vec<LayoutId> = drawing
                    .layouts()
                    .filter(|layout| layout.id != id)
                    .map(|layout| layout.id)
                    .collect();
                let remaining_paper_layout = remaining_layouts.first().copied();
                let mut candidate = drawing.clone();
                let renumbered =
                    crate::drawing_title::renumber_sheet_titles(&candidate, &remaining_layouts);
                // Deleting a layout removes everything on its sheet — border,
                // title block, paper annotations, viewport frames and any other
                // paper-space content — in the same validated batch as the row,
                // so no entity outlives its layout and no frame aliases a dead
                // layout. The remaining sheets' automatic page numbers are
                // rewritten for the new total in that same batch: one revision
                // and one undo step.
                let mut entity_changes: Vec<(EntityId, Option<cad_db::DbEntity>)> =
                    Vec::with_capacity(paper_entities.len() + renumbered.len());
                let mut patches = Vec::with_capacity(paper_entities.len() + renumbered.len());
                for entity in &paper_entities {
                    entity_changes.push((entity.id, None));
                    patches.push(drawing_patch(entity.id, Some(entity.clone()), None));
                }
                for patch in &renumbered {
                    entity_changes.push((patch.after.id, Some(patch.after.clone())));
                    patches.push(drawing_patch(
                        patch.after.id,
                        Some(patch.before.clone()),
                        Some(patch.after.clone()),
                    ));
                }
                let change_set = candidate
                    .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                        "delete layout",
                        transaction,
                        &[],
                        entity_changes,
                        &[],
                        &[],
                        &[(id, None)],
                    )?;
                self.publish_candidate(
                    document_id,
                    candidate,
                    DrawingUndoRecord {
                        transaction,
                        label: "layout-delete".to_string(),
                        patches,
                        block_patches: Vec::new(),
                        layer_patches: Vec::new(),
                        style_patches: Vec::new(),
                        dim_style_patches: Vec::new(),
                        mleader_style_patches: Vec::new(),
                        layout_patches: vec![layout_patch(id, before, None)],
                        merge_key: None,
                    },
                )?;
                // The session may not stay on a space the delete removed. The
                // first remaining paper layout (id order is tab order) is the
                // fallback; model space is the fallback when none remains.
                let switch_target = if session.active_space == SpaceId::Paper(id) {
                    Some(
                        remaining_paper_layout
                            .map(SpaceId::Paper)
                            .unwrap_or(SpaceId::Model),
                    )
                } else {
                    None
                };
                let cleared_maximized = session
                    .maximized_viewport()
                    .is_some_and(|viewport| viewport.layout == id);
                if cleared_maximized {
                    session.clear_maximized_viewport();
                    // The pre-`VPMAX` view belonged to the deleted sheet; it is
                    // no longer restorable, so the reserved slot goes with it.
                    session.view_states.remove(VPMAX_RESTORE_VIEW);
                }
                // The deleted layout's `CVPORT` marker names a viewport that no
                // longer exists; forget it so a later `CVPORT` report can never
                // resurrect a dead layout's selection. Session state only.
                session.forget_viewport_marker(id);
                let mut diagnostics = vec![Diagnostic {
                    object: None,
                    code: "layout.deleted".into(),
                    message: format!(
                        "LAYOUT DELETE: deleted layout {} ({:?}) and its plot settings",
                        id.0, resolved
                    ),
                }];
                if removed_paper_entities > 0 {
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "layout.delete.paper_entities".into(),
                        message: format!(
                            "LAYOUT DELETE: removed {removed_paper_entities} paper-space \
                             entity/entities with the deleted layout"
                        ),
                    });
                }
                if let Some(target) = switch_target {
                    let previous = session.active_space.clone();
                    if self.switch_space_command(session, command, target).is_err() {
                        // A remaining layout this build cannot draw must not
                        // leave the session on the deleted space: fall back to
                        // model space through the same validated switch path.
                        session.active_space = previous;
                        self.switch_space_command(session, command, SpaceId::Model)?;
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "layout.deleted.no_drawable_fallback".into(),
                            message: "LAYOUT DELETE: the remaining paper layout is not drawable \
                                      by this build; switched to model space"
                                .into(),
                        });
                    }
                }
                Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: Some(Arc::new(change_set)),
                    diagnostics,
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::Set { name } => {
                let id = {
                    let drawing = self.drawing(command.document)?;
                    resolve_layout_name(drawing, name)?.0
                };
                self.switch_space_command(session, command, SpaceId::Paper(id))
            }
            LayoutPayload::Copy { source, name } => {
                // The write forms of `LAYOUT` gate themselves: `CommandId::Layout`
                // stays Viewer-legal because LIST/SET are reads.
                crate::app_layout::paper_writes::require_work(session)?;
                self.copy_layout(command, source, name)
            }
            LayoutPayload::Merge { source, target } => {
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                let (source_id, source_name, _) = resolve_layout_name(&drawing, source)?;
                let (target_id, target_name, _) = resolve_layout_name(&drawing, target)?;
                if source_id == target_id {
                    return Err(CadError::InvalidInput(format!(
                        "layoutmerge.same_layout: {:?} and {:?} are the same layout {}",
                        source_name, target_name, source_id.0
                    )));
                }
                let moved: Vec<cad_db::DbEntity> = drawing
                    .entities()
                    .filter(|entity| entity.space == SpaceId::Paper(source_id))
                    .cloned()
                    .collect();
                let before_row = layout_row(&drawing, source_id);
                let transaction = next_transaction_id();
                // The moved rows in their post-move shape. The sheet-title
                // rewrite below may have to land on one of these same entities
                // (a moved title row), so the move and the rewrite are folded
                // into one entity change per id.
                let mut moved_after: Vec<cad_db::DbEntity> = moved
                    .iter()
                    .map(|before| {
                        let mut after = before.clone();
                        after.space = SpaceId::Paper(target_id);
                        after
                    })
                    .collect();
                let mut candidate = drawing;
                // Merging deletes the source layout, so every surviving sheet's
                // automatic `SHEET n/N` page number is stale. The rewrite is
                // positional and resolves each sheet's title row through its
                // `Sheet` anchor, so it is evaluated on the **post-merge** paper
                // content: the target layout also holds the source sheet's title
                // row now. Stage the merge on a scratch clone (same batch shape,
                // one throwaway revision that is never published) only to read
                // that post-merge view; the real write below is one combined
                // batch, one revision and one undo step.
                let remaining_layouts: Vec<LayoutId> = candidate
                    .layouts()
                    .filter(|layout| layout.id != source_id)
                    .map(|layout| layout.id)
                    .collect();
                let mut probe = candidate.clone();
                {
                    let probe_changes: Vec<(EntityId, Option<cad_db::DbEntity>)> = moved_after
                        .iter()
                        .map(|after| (after.id, Some(after.clone())))
                        .collect();
                    probe.apply_drawing_changes_with_blocks_display_layers_and_layouts(
                        "layoutmerge",
                        transaction,
                        &[],
                        probe_changes,
                        &[],
                        &[],
                        &[(source_id, None)],
                    )?;
                }
                let renumbered =
                    crate::drawing_title::renumber_sheet_titles(&probe, &remaining_layouts);
                let mut extra_changes: Vec<(EntityId, Option<cad_db::DbEntity>)> = Vec::new();
                let mut extra_patches = Vec::new();
                for patch in &renumbered {
                    if let Some(after) = moved_after
                        .iter_mut()
                        .find(|after| after.id == patch.after.id)
                    {
                        // A moved row that carries the surviving sheet's title:
                        // one entity change holds both the space and the text.
                        *after = patch.after.clone();
                    } else {
                        extra_changes.push((patch.after.id, Some(patch.after.clone())));
                        extra_patches.push(drawing_patch(
                            patch.after.id,
                            Some(patch.before.clone()),
                            Some(patch.after.clone()),
                        ));
                    }
                }
                let mut entity_changes: Vec<(EntityId, Option<cad_db::DbEntity>)> = moved_after
                    .iter()
                    .map(|after| (after.id, Some(after.clone())))
                    .collect();
                entity_changes.extend(extra_changes);
                // One combined write: entity spaces move and the source layout
                // row is deleted in the same revision and `ChangeSet`; delete
                // safety counts the post-batch entity view, so moving the last
                // paper entity out and deleting the row is one legal batch. The
                // surviving sheets' page-number rewrites ride the same batch.
                let change_set = candidate
                    .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                        "layoutmerge",
                        transaction,
                        &[],
                        entity_changes,
                        &[],
                        &[],
                        &[(source_id, None)],
                    )?;
                let mut patches = Vec::with_capacity(moved.len() + extra_patches.len());
                let mut objects = Vec::with_capacity(moved.len());
                for before in moved {
                    let id = before.id;
                    let after = candidate.entity(id).cloned().ok_or_else(|| {
                        CadError::Invariant("LAYOUTMERGE: moved entity vanished".into())
                    })?;
                    patches.push(drawing_patch(id, Some(before), Some(after)));
                    objects.push(ObjectId(id.0));
                }
                patches.extend(extra_patches);
                let moved_count = objects.len();
                let switched_active = session.active_space == SpaceId::Paper(source_id);
                if switched_active {
                    session.active_space = SpaceId::Paper(target_id);
                }
                if session
                    .maximized_viewport()
                    .is_some_and(|viewport| viewport.layout == source_id)
                {
                    session.clear_maximized_viewport();
                    session.view_states.remove(VPMAX_RESTORE_VIEW);
                }
                self.publish_candidate(
                    document_id,
                    candidate,
                    DrawingUndoRecord {
                        transaction,
                        label: "layoutmerge".to_string(),
                        patches,
                        block_patches: Vec::new(),
                        layer_patches: Vec::new(),
                        style_patches: Vec::new(),
                        dim_style_patches: Vec::new(),
                        mleader_style_patches: Vec::new(),
                        layout_patches: vec![layout_patch(source_id, before_row, None)],
                        merge_key: None,
                    },
                )?;
                if switched_active {
                    // The merged-away active sheet is now the target sheet:
                    // frame the target layout (and return to the 2D paper
                    // plan if the viewport was still 3D) exactly like the
                    // other paper-space switches. The write above is already
                    // published, so the frame reads the merged layout.
                    let _ = self.fit_active_space(session, &command.viewport, false);
                }
                Ok(CommandOutcome {
                    objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "layoutmerge.applied".into(),
                        message: format!(
                            "LAYOUTMERGE: moved {moved_count} paper entities from layout {} \
                             ({:?}) into layout {} ({:?}) and deleted the source layout; \
                             one transaction / one undo step",
                            source_id.0, source_name, target_id.0, target_name
                        ),
                    }],
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::Wizard {
                name,
                paper,
                arrangement,
                unavailable,
            } => {
                let name = validate_layout_name(name)?;
                let document_id = command.document;
                let drawing = self.drawing(document_id)?.clone();
                if find_layout_named(&drawing, &name, None).is_some() {
                    return Err(CadError::InvalidInput(format!(
                        "layout.duplicate_name: a layout named {:?} already exists",
                        name
                    )));
                }
                let transaction = next_transaction_id();
                let mut candidate = drawing;
                // The typed set is the only authority: a spelling outside it is
                // refused here, before anything is written (no default fallback).
                let arrangement = match arrangement {
                    Some(spelling) => {
                        Some(WizardArrangement::from_name(spelling).ok_or_else(|| {
                            CadError::InvalidInput(WizardArrangement::unknown_name_refusal(
                                spelling,
                            ))
                        })?)
                    }
                    None => None,
                };
                // Allocate the same monotonic id `create_layout` would, then
                // install the row, its optional authored page setup and its
                // optional arrangement viewports in a **single** revision
                // through the validated batch entry, so a wizard run with a
                // paper setup and a viewport arrangement is still one undo
                // step.
                let id = LayoutId(candidate.next_layout_id().0.max(1));
                let plot = match paper {
                    Some(paper) => Some(authored_plot_record(
                        id,
                        paper,
                        None,
                        PlotRotation::None,
                        "layoutwizard",
                    )?),
                    None => None,
                };
                // The arrangement is the same equal-cell grid `VPORTS` writes,
                // built on the sheet this run is about to author (or the
                // documented A4 default page when no paper setup is supplied).
                let mut viewports = match arrangement {
                    Some(arrangement) => {
                        let (rows, cols) = arrangement.grid();
                        let (width, height) = match paper {
                            Some(paper) => (paper.width, paper.height),
                            None => sheet_size(&candidate, id),
                        };
                        grid_viewports_on_sheet(width, height, rows, cols, rows * cols)
                    }
                    None => Vec::new(),
                };
                // Every arrangement viewport owns a linked `AcDbViewport` frame
                // (minor 63), created in the same combined batch as the layout
                // row and its plot settings: one revision, one undo step.
                let mut entity_changes: Vec<(EntityId, Option<cad_db::DbEntity>)> = Vec::new();
                let mut frame_patches = Vec::new();
                let mut frame_objects: Vec<ObjectId> = Vec::new();
                if let Some(layer) =
                    crate::app_layout_viewport_frames::frame_layer(&candidate, session)
                {
                    let mut draw_order =
                        crate::app_layout_viewport_frames::next_paper_draw_order(&candidate, id);
                    for viewport in &mut viewports {
                        let frame = crate::app_layout_viewport_frames::new_viewport_frame_entity(
                            &mut candidate,
                            id,
                            layer,
                            draw_order,
                            &viewport.clip,
                        );
                        draw_order = draw_order.saturating_add(1);
                        viewport.frame = Some(frame.id);
                        frame_objects.push(ObjectId(frame.id.0));
                        entity_changes.push((frame.id, Some(frame.clone())));
                        frame_patches.push(drawing_patch(frame.id, None, Some(frame)));
                    }
                }
                let row = cad_db::LayoutRow {
                    layout: cad_db::Layout {
                        id,
                        name: name.clone(),
                        viewports,
                    },
                    plot,
                };
                let change_set = candidate
                    .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                        "layoutwizard",
                        transaction,
                        &[],
                        entity_changes,
                        &[],
                        &[],
                        &[(id, Some(row))],
                    )?;
                let after = layout_row(&candidate, id);
                self.publish_candidate(
                    document_id,
                    candidate,
                    DrawingUndoRecord {
                        transaction,
                        label: "layoutwizard".to_string(),
                        patches: frame_patches,
                        block_patches: Vec::new(),
                        layer_patches: Vec::new(),
                        style_patches: Vec::new(),
                        dim_style_patches: Vec::new(),
                        mleader_style_patches: Vec::new(),
                        layout_patches: vec![layout_patch(id, None, after)],
                        merge_key: None,
                    },
                )?;
                let mut diagnostics = vec![Diagnostic {
                    object: None,
                    code: "layout.created".into(),
                    message: format!("LAYOUT: created layout {} ({:?})", id.0, name),
                }];
                if let Some(paper) = paper {
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "layoutwizard.paper_applied".into(),
                        message: format!(
                            "LAYOUTWIZARD: applied authored page setup {} ({} x {} mm, scale \
                             1:1, rotation 0) to layout {}",
                            paper.name, paper.width, paper.height, id.0
                        ),
                    });
                }
                if let Some(arrangement) = arrangement {
                    let (rows, cols) = arrangement.grid();
                    let count = rows * cols;
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: "layoutwizard.arrangement_applied".into(),
                        message: format!(
                            "LAYOUTWIZARD: created {count} viewport(s) for arrangement {} \
                             ({rows} x {cols} equal cells) in layout {}; each cell is a \
                             declared simple layout with the model origin at its centre, not an \
                             asymmetric Standard configuration",
                            arrangement.name(),
                            id.0
                        ),
                    });
                }
                // Printer/plot device, plot style table and title block are not
                // modelled by this build. The layout above is real and keeps the
                // authored paper settings; each requested-but-unavailable step is
                // named here with its own stable code and is never applied.
                for step in unavailable {
                    diagnostics.push(Diagnostic {
                        object: None,
                        code: step.code().into(),
                        message: format!(
                            "LAYOUTWIZARD: {} {:?} was NOT applied — this build has no plot \
                             devices, plot-style tables or title-block insertion; layout {} was \
                             created with the supported wizard steps only",
                            step.step(),
                            step.value(),
                            id.0
                        ),
                    });
                }
                Ok(CommandOutcome {
                    objects: frame_objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics,
                    measurement: None,
                    point_report: None,
                })
            }
            LayoutPayload::Viewports { rows, cols } => {
                self.write_vports_grid(session, command, *rows, *cols, None)
            }
            LayoutPayload::ViewportsConfiguration { configuration } => {
                let (rows, cols) = configuration.grid();
                self.write_vports_grid(session, command, rows, cols, Some(*configuration))
            }
            LayoutPayload::ClipRect { min, max, viewport } => {
                self.clip_rect(session, command, *min, *max, *viewport)
            }
            LayoutPayload::Scale { name, viewport } => {
                self.vp_scale(session, command, name, *viewport)
            }
            LayoutPayload::FreezeViewportLayers { layers } => {
                self.freeze_viewport_layers(session, command, layers)
            }
            LayoutPayload::ClipPolygon { points, viewport } => {
                self.clip_polygon(session, command, points, *viewport)
            }
            LayoutPayload::ClipObject { viewport } => self.clip_object(session, command, *viewport),
            LayoutPayload::ClipDelete { viewport } => self.clip_delete(session, command, *viewport),
            // `MVIEW` options ride the `MVIEW` command (`ExtendedCommandId::MView`),
            // never the `LAYOUT` payload channel; keep the match exhaustive without
            // inventing a second write path here.
            LayoutPayload::ViewportState { .. } => Err(CadError::InvalidInput(
                "layout.invalid_payload: MVIEW viewport-state options belong to the MVIEW \
                 command, not the LAYOUT command"
                    .into(),
            )),
            LayoutPayload::FreezeViewportLayersIn { layers, viewport } => {
                self.freeze_viewport_layers_at(session, command, layers, *viewport)
            }
            // Page setup has its own handler (`page_setup_write`), routed by the
            // extended dispatch; these arms keep the enum match exhaustive
            // without inventing a second behaviour here.
            LayoutPayload::PageSetup { .. } | LayoutPayload::PageSetupIn { .. } => {
                self.page_setup_write(command, payload.as_ref())
            }
            LayoutPayload::PageSetupImportList { .. } | LayoutPayload::PageSetupImport { .. } => {
                Err(CadError::Unsupported(
                    "psetupin.host_required: importing page setups from a .ymodel archive needs \
                     the host file/archive lane; nothing was changed"
                        .into(),
                ))
            }
            // The named page-setup **library** writes (`SAVE`/`RENAME`/`DELETE`)
            // are header-only document edits: they need the session store, so
            // they are routed separately from the layout record write above.
            LayoutPayload::PageSetupApply { .. }
            | LayoutPayload::PageSetupModify { .. }
            | LayoutPayload::PageSetupSave { .. }
            | LayoutPayload::PageSetupRename { .. }
            | LayoutPayload::PageSetupDelete { .. } => {
                self.page_setup_library_write(session, command, payload.as_ref())
            }
        }
    }
}
