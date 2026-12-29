
impl Application {
    /// `DRAWVIEW <FRONT|RIGHT|LEFT|BACK|BOTTOM> ... HIDDEN`: create the static
    /// visible + hidden-line views on one sheet.
    pub(crate) fn draw_view_hidden(
        &mut self,
        session: &SessionState,
        command: &Command,
        direction: &str,
        scale: f64,
        rotate_angle: Option<f64>,
    ) -> CadResult<CommandOutcome> {
        let SpaceId::Paper(layout_id) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWVIEW adds a view to the active paper sheet; switch to a sheet first",
            ));
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layout = drawing.layout(layout_id).cloned().ok_or_else(|| {
            invalid(
                "drawing.no_sheet",
                format!("layout {} does not exist", layout_id.0),
            )
        })?;
        if layout.viewports.is_empty() {
            return Err(invalid(
                "drawing.no_view",
                "DRAWVIEW needs an existing sheet view; run MAKEDRAWING first",
            ));
        }
        let visible_name = format!("VIEW_{direction}");
        let hidden_name = format!("VIEW_HIDDEN_{direction}");
        let first = layout.viewports.len() == 1;
        if !first {
            if !is_projected_view_layout(&drawing, &layout) {
                return Err(invalid(
                    "drawing.view_limit",
                    "this build supports one projected side view per sheet",
                ));
            }
            if layer_exists(&drawing, &visible_name) || layer_exists(&drawing, &hidden_name) {
                return Err(invalid(
                    "drawing.view_exists",
                    "this document already has a projected-view layer",
                ));
            }
            if layout.viewports.len() >= MAX_VIEWPORTS {
                return Err(invalid(
                    "drawing.view_limit",
                    "this build supports at most four projected side views per sheet",
                ));
            }
        } else {
            if layer_exists(&drawing, "VIEW_TOP")
                || layer_exists(&drawing, &visible_name)
                || layer_exists(&drawing, &hidden_name)
            {
                return Err(invalid(
                    "drawing.view_exists",
                    "this document already has a projected-view layer",
                ));
            }
        }
        if model_bounds(&drawing).is_none() {
            return Err(invalid(
                "drawing.empty_model",
                "DRAWVIEW needs drawable model geometry",
            ));
        }
        let lines = generate_hidden_lines(&drawing, direction)?;
        if first {
            self.draw_view_hidden_first(
                document_id,
                layout_id,
                direction,
                scale,
                rotate_angle,
                &drawing,
                layout,
                &visible_name,
                &hidden_name,
                lines,
            )
        } else {
            self.draw_view_hidden_more(
                document_id,
                layout_id,
                direction,
                scale,
                rotate_angle,
                &drawing,
                layout,
                &visible_name,
                &hidden_name,
                lines,
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_view_hidden_first(
        &mut self,
        document_id: crate::DocumentId,
        layout_id: LayoutId,
        direction: &str,
        scale: f64,
        rotate_angle: Option<f64>,
        drawing: &DrawingDatabase,
        layout: Layout,
        visible_name: &str,
        hidden_name: &str,
        lines: HiddenLines,
    ) -> CadResult<CommandOutcome> {
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(drawing, layout_id);
        let ((min_x, min_y), (max_x, max_y)) = region;
        let (left_max, right_min) = two_band_split(region);
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let dashed = hidden_dashed_linetype(&mut candidate);
        let top_layer = candidate.next_layer_id();
        let visible_layer = LayerId(top_layer.0 + 1);
        let hidden_layer = LayerId(top_layer.0 + 2);
        let top_row = layer_row(top_layer, "VIEW_TOP".into(), LayerAttributes::default());
        let visible_row = layer_row(
            visible_layer,
            visible_name.to_string(),
            LayerAttributes::default(),
        );
        let hidden_row = layer_row(
            hidden_layer,
            hidden_name.to_string(),
            hidden_layer_attributes(&dashed.name),
        );
        let (linetype_changes, linetype_patches) = match &dashed.row {
            Some(row) => (
                vec![(row.id, Some(row.clone()))],
                vec![linetype_patch(row.id, None, Some(row.clone()))],
            ),
            None => (Vec::new(), Vec::new()),
        };
        let rotation_key = (document_id, layout_id, visible_layer);
        self.drawing_view_rotations.remove(&rotation_key);
        let (top_copies, stats) = top_copy_entities(&mut candidate, top_layer)?;
        let mut side = side_entities(&mut candidate, visible_layer, hidden_layer, &lines);
        let hidden_rotation = rotate_hidden_copies(&mut side, rotate_angle)?;
        let (top_min, top_max) = bounds_of(&top_copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the top projection has no drawable geometry",
            )
        })?;
        let (side_min, side_max) = bounds_of(&side).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the hidden-line view has no drawable geometry",
            )
        })?;
        let mut viewports = layout.viewports.clone();
        viewports[0].clip = clip((min_x, min_y), (left_max, max_y));
        viewports[0].model_to_paper =
            fit_transform(top_min, top_max, (min_x, min_y), (left_max, max_y));
        viewports[0].layer_overrides =
            overrides_keeping(&candidate, top_layer, &[visible_layer, hidden_layer]);
        viewports.push(PaperViewport {
            clip: clip((right_min, min_y), (max_x, max_y)),
            model_to_paper: fit_transform_scaled(
                side_min,
                side_max,
                (right_min, min_y),
                (max_x, max_y),
                scale,
            ),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: overrides_keeping(&candidate, visible_layer, &[top_layer]),
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
        });
        let row = LayoutRow {
            layout: Layout {
                id: layout_id,
                name: layout.name.clone(),
                viewports,
            },
            plot,
        };
        let mut copies = top_copies;
        copies.extend(side);
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = copies
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let layout_before = layout_row(&candidate, layout_id);
        let cross = freeze_layers_in_other_layouts(
            &candidate,
            layout_id,
            &[top_layer, visible_layer, hidden_layer],
        );
        let mut layout_changes: Vec<(LayoutId, Option<LayoutRow>)> =
            vec![(layout_id, Some(row.clone()))];
        layout_changes.extend(
            cross
                .iter()
                .map(|(id, _, after)| (*id, Some(after.clone()))),
        );
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
                "drawview hidden",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (top_layer, Some(top_row.clone())),
                    (visible_layer, Some(visible_row.clone())),
                    (hidden_layer, Some(hidden_row.clone())),
                ],
                &layout_changes,
                cad_db::StyleTableChanges::default(),
                &linetype_changes,
            )?;
        change_set.scope.header();
        let after_layout = layout_row(&candidate, layout_id);
        let mut layout_patches = vec![layout_patch(layout_id, layout_before, after_layout)];
        layout_patches.extend(
            cross
                .into_iter()
                .map(|(id, before, after)| layout_patch(id, Some(before), Some(after))),
        );
        let patches: Vec<DrawingPatch> = copies
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate_with_linetypes(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawview hidden".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(top_layer, None, Some(top_row)),
                    layer_patch(visible_layer, None, Some(visible_row)),
                    layer_patch(hidden_layer, None, Some(hidden_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
            linetype_patches,
        )?;
        if let Some(rotation) = hidden_rotation {
            self.drawing_view_rotations
                .insert((document_id, layout_id, visible_layer), rotation);
        }
        let mut message = format!(
            "DRAWVIEW {direction} HIDDEN: added top/hidden-line views on layers \
             VIEW_TOP/{visible_name}/{hidden_name} ({} visible + {} hidden rows; the \
             hidden-line pass uses the stored display tessellation and the copies do not \
             update with the model)",
            lines.visible.len(),
            lines.hidden.len()
        );
        if let Some((degrees, _)) = hidden_rotation {
            message.push_str(&format!(
                "; {visible_name}/{hidden_name} rotated {degrees} deg about their combined \
                 projected bounds centre"
            ));
        }
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.view_hidden_created".into(),
            message,
        }];
        push_source_expansion_diagnostics(&mut diagnostics, "DRAWVIEW", stats);
        Ok(CommandOutcome {
            objects: copies.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_view_hidden_more(
        &mut self,
        document_id: crate::DocumentId,
        layout_id: LayoutId,
        direction: &str,
        scale: f64,
        rotate_angle: Option<f64>,
        drawing: &DrawingDatabase,
        layout: Layout,
        visible_name: &str,
        hidden_name: &str,
        lines: HiddenLines,
    ) -> CadResult<CommandOutcome> {
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(drawing, layout_id);
        let clips = projected_view_clips(region, layout.viewports.len() + 1);
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let dashed = hidden_dashed_linetype(&mut candidate);
        let visible_layer = candidate.next_layer_id();
        let hidden_layer = LayerId(visible_layer.0 + 1);
        let visible_row = layer_row(
            visible_layer,
            visible_name.to_string(),
            LayerAttributes::default(),
        );
        let hidden_row = layer_row(
            hidden_layer,
            hidden_name.to_string(),
            hidden_layer_attributes(&dashed.name),
        );
        let (linetype_changes, linetype_patches) = match &dashed.row {
            Some(row) => (
                vec![(row.id, Some(row.clone()))],
                vec![linetype_patch(row.id, None, Some(row.clone()))],
            ),
            None => (Vec::new(), Vec::new()),
        };
        let rotation_key = (document_id, layout_id, visible_layer);
        self.drawing_view_rotations.remove(&rotation_key);
        let mut copies = side_entities(&mut candidate, visible_layer, hidden_layer, &lines);
        let hidden_rotation = rotate_hidden_copies(&mut copies, rotate_angle)?;
        let (new_min, new_max) = bounds_of(&copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the hidden-line view has no drawable geometry",
            )
        })?;
        let mut viewports = layout.viewports.clone();
        for (index, viewport) in viewports.iter_mut().enumerate() {
            let own_layers = projected_view_layer_ids(&candidate, viewport).ok_or_else(|| {
                invalid(
                    "drawing.view_limit",
                    "this build supports one projected side view per sheet",
                )
            })?;
            let own_entities: Vec<DbEntity> = candidate
                .entities()
                .filter(|entity| own_layers.contains(&entity.layer))
                .cloned()
                .collect();
            let (min, max) = bounds_of(&own_entities).ok_or_else(|| {
                invalid(
                    "drawing.view_empty",
                    "the projected copy has no drawable geometry",
                )
            })?;
            refit_existing_viewport(viewport, clips[index], min, max);
            viewport.layer_overrides.insert(visible_layer, true);
            viewport.layer_overrides.insert(hidden_layer, true);
        }
        let mut new_overrides = std::collections::BTreeMap::new();
        for existing in candidate.layers() {
            new_overrides.insert(existing.id, true);
        }
        let new_clip = clips[viewports.len()];
        viewports.push(PaperViewport {
            clip: clip(new_clip.0, new_clip.1),
            model_to_paper: fit_transform_scaled(new_min, new_max, new_clip.0, new_clip.1, scale),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: new_overrides,
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
        });
        let row = LayoutRow {
            layout: Layout {
                id: layout_id,
                name: layout.name.clone(),
                viewports,
            },
            plot,
        };
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = copies
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let layout_before = layout_row(&candidate, layout_id);
        let cross =
            freeze_layers_in_other_layouts(&candidate, layout_id, &[visible_layer, hidden_layer]);
        let mut layout_changes: Vec<(LayoutId, Option<LayoutRow>)> =
            vec![(layout_id, Some(row.clone()))];
        layout_changes.extend(
            cross
                .iter()
                .map(|(id, _, after)| (*id, Some(after.clone()))),
        );
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
                "drawview hidden",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (visible_layer, Some(visible_row.clone())),
                    (hidden_layer, Some(hidden_row.clone())),
                ],
                &layout_changes,
                cad_db::StyleTableChanges::default(),
                &linetype_changes,
            )?;
        change_set.scope.header();
        let after_layout = layout_row(&candidate, layout_id);
        let mut layout_patches = vec![layout_patch(layout_id, layout_before, after_layout)];
        layout_patches.extend(
            cross
                .into_iter()
                .map(|(id, before, after)| layout_patch(id, Some(before), Some(after))),
        );
        let patches: Vec<DrawingPatch> = copies
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate_with_linetypes(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawview hidden".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(visible_layer, None, Some(visible_row)),
                    layer_patch(hidden_layer, None, Some(hidden_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
            linetype_patches,
        )?;
        if let Some(rotation) = hidden_rotation {
            self.drawing_view_rotations
                .insert((document_id, layout_id, visible_layer), rotation);
        }
        let mut message = format!(
            "DRAWVIEW {direction} HIDDEN: added hidden-line side view on layers \
             {visible_name}/{hidden_name} ({} visible + {} hidden rows; the hidden-line \
             pass uses the stored display tessellation and the copies do not update with \
             the model)",
            lines.visible.len(),
            lines.hidden.len()
        );
        if let Some((degrees, _)) = hidden_rotation {
            message.push_str(&format!(
                "; {visible_name}/{hidden_name} rotated {degrees} deg about their combined \
                 projected bounds centre"
            ));
        }
        let diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.view_hidden_created".into(),
            message,
        }];
        Ok(CommandOutcome {
            objects: copies.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
