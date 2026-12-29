impl Application {

    /// `DRAWVIEW STANDARD`: top/front/right copies on three dedicated layers and
    /// three paper viewports with a fixed, non-overlapping layout.
    ///
    /// The layout is deterministic: top in the upper-left band, front below it,
    /// and right on the full-height right band. It is the same static-copy model
    /// as one projected view (no associativity), and the three viewports plus
    /// their layers are one transaction / one undo entry.
    fn draw_standard_views(
        &mut self,
        session: &SessionState,
        command: &Command,
        scale: f64,
    ) -> CadResult<CommandOutcome> {
        let SpaceId::Paper(layout_id) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWVIEW STANDARD adds views to the active paper sheet; switch to a sheet first",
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
                "DRAWVIEW STANDARD needs an existing sheet view; run MAKEDRAWING first",
            ));
        }
        if layout.viewports.len() >= 2 {
            return Err(invalid(
                "drawing.view_limit",
                "this build supports one projected side view per sheet",
            ));
        }
        let names = ["VIEW_TOP", "VIEW_FRONT", "VIEW_RIGHT"];
        if drawing.layers().any(|layer| {
            names
                .iter()
                .any(|name| layer.name.eq_ignore_ascii_case(name))
        }) {
            return Err(invalid(
                "drawing.view_exists",
                "this document already has a projected-view layer",
            ));
        }
        if crate::app_drawing_sheet::model_bounds(&drawing).is_none() {
            return Err(invalid(
                "drawing.empty_model",
                "DRAWVIEW STANDARD needs drawable model geometry",
            ));
        }
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(&drawing, layout_id);
        let [top_clip, front_clip, right_clip] = standard_view_clips(region);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let top_layer = candidate.next_layer_id();
        let front_layer = cad_domain::LayerId(top_layer.0 + 1);
        let right_layer = cad_domain::LayerId(top_layer.0 + 2);
        let top_row = LayerRow {
            layer: Layer {
                id: top_layer,
                name: "VIEW_TOP".into(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let front_row = LayerRow {
            layer: Layer {
                id: front_layer,
                name: "VIEW_FRONT".into(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let right_row = LayerRow {
            layer: Layer {
                id: right_layer,
                name: "VIEW_RIGHT".into(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let (source, stats) = view_source_entities_with_stats(&candidate);
        let mut copies: Vec<DbEntity> = Vec::new();
        for (layer, direction) in [
            (top_layer, "TOP"),
            (front_layer, "FRONT"),
            (right_layer, "RIGHT"),
        ] {
            let rotation = if direction == "TOP" {
                Transform3::identity()
            } else {
                crate::app_drawing_view_rotation::projection_rotation(direction)
                    .expect("STANDARD only asks for the FRONT/RIGHT rotations")
            };
            for entity in &source {
                let Some(geometry) = project_geometry(&entity.geometry, &rotation)? else {
                    continue;
                };
                let id = candidate.allocate_entity_id();
                copies.push(DbEntity {
                    object: cad_db::DbObject {
                        id: ObjectId(id.0),
                        type_key: copy_type_key(
                            &entity.object.type_key,
                            &entity.geometry,
                            &geometry,
                        ),
                        revision: Revision(0),
                        source_handle: None,
                    },
                    id,
                    layer,
                    space: SpaceId::Model,
                    geometry,
                    draw_order: entity.draw_order,
                });
            }
        }
        let layer_copies = |layer: cad_domain::LayerId| -> Vec<DbEntity> {
            copies
                .iter()
                .filter(|entity| entity.layer == layer)
                .cloned()
                .collect()
        };
        let top_copies = layer_copies(top_layer);
        let front_copies = layer_copies(front_layer);
        let right_copies = layer_copies(right_layer);
        let (top_min, top_max) = bounds_of(&top_copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the top projection has no drawable geometry",
            )
        })?;
        let (front_min, front_max) = bounds_of(&front_copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the front projection has no drawable geometry",
            )
        })?;
        let (right_min, right_max) = bounds_of(&right_copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the right projection has no drawable geometry",
            )
        })?;
        let overrides = |keep: cad_domain::LayerId, extra: [cad_domain::LayerId; 2]| {
            let mut map = std::collections::BTreeMap::new();
            for layer in candidate.layers() {
                if layer.id != keep {
                    map.insert(layer.id, true);
                }
            }
            for layer in extra {
                map.insert(layer, true);
            }
            map
        };
        let mut viewports = layout.viewports.clone();
        viewports[0].clip = clip(top_clip.0, top_clip.1);
        viewports[0].model_to_paper =
            fit_transform_scaled(top_min, top_max, top_clip.0, top_clip.1, scale);
        viewports[0].layer_overrides = overrides(top_layer, [front_layer, right_layer]);
        viewports.push(PaperViewport {
            clip: clip(front_clip.0, front_clip.1),
            model_to_paper: fit_transform_scaled(
                front_min,
                front_max,
                front_clip.0,
                front_clip.1,
                scale,
            ),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: overrides(front_layer, [top_layer, right_layer]),
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
        });
        viewports.push(PaperViewport {
            clip: clip(right_clip.0, right_clip.1),
            model_to_paper: fit_transform_scaled(
                right_min,
                right_max,
                right_clip.0,
                right_clip.1,
                scale,
            ),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: overrides(right_layer, [top_layer, front_layer]),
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
        let cross = freeze_layers_in_other_layouts(
            &candidate,
            layout_id,
            &[top_layer, front_layer, right_layer],
        );
        let mut layout_changes: Vec<(LayoutId, Option<LayoutRow>)> =
            vec![(layout_id, Some(row.clone()))];
        layout_changes.extend(
            cross
                .iter()
                .map(|(id, _, after)| (*id, Some(after.clone()))),
        );
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "drawview standard",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (top_layer, Some(top_row.clone())),
                    (front_layer, Some(front_row.clone())),
                    (right_layer, Some(right_row.clone())),
                ],
                &layout_changes,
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
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawview standard".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(top_layer, None, Some(top_row)),
                    layer_patch(front_layer, None, Some(front_row)),
                    layer_patch(right_layer, None, Some(right_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
        )?;
        // `STANDARD` never rotates: clear any stale session record that might
        // have reused one of these layer ids after an undo.
        for layer in [top_layer, front_layer, right_layer] {
            self.drawing_view_rotations
                .remove(&(document_id, layout_id, layer));
        }
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.view_created".into(),
            message: format!(
                "DRAWVIEW STANDARD: added top/front/right views on layers \
                 VIEW_TOP/VIEW_FRONT/VIEW_RIGHT ({} copied rows); the copies do not \
                 update with the model",
                copies.len()
            ),
        }];
        push_source_expansion_diagnostics(&mut diagnostics, "DRAWVIEW STANDARD", stats);
        Ok(CommandOutcome {
            objects: copies.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
