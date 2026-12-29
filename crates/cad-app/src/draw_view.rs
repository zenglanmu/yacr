impl Application {
    /// `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD
    /// [SCALE <factor>]`: add one projected viewport and its layer copies.
    ///
    /// The direction form applies `scale` only to the new side-view viewport
    /// (`viewports[1]`); the existing top viewport re-fits at the default scale.
    /// `STANDARD` applies the scale to all three viewports it rearranges. The
    /// projected copies keep their model-space coordinates either way.
    pub(crate) fn draw_view(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (direction, scale, rotate, hidden) = match &command.payload {
            CommandPayload::DrawingView(input) => (
                input.direction.to_ascii_uppercase(),
                view_scale(input.scale)?,
                input.rotate,
                input.hidden,
            ),
            _ => {
                return Err(invalid(
                    "drawing.view_payload",
                    "DRAWVIEW takes a DrawingViewInput payload",
                ))
            }
        };
        if direction == "STANDARD" {
            if hidden {
                return Err(crate::app_drawing_view_hlr::hidden_standard_refusal());
            }
            if rotate.is_some() {
                return Err(invalid(
                    "drawing.view_rotate",
                    "DRAWVIEW STANDARD does not take ROTATE; rotate one projected view instead",
                ));
            }
            return self.draw_standard_views(session, command, scale);
        }
        if let Some(error) = crate::app_drawing_view_hlr::hidden_argument_error(hidden, &direction)
        {
            return Err(error);
        }
        if let Some(angle) = rotate {
            if !angle.is_finite() {
                return Err(invalid(
                    "drawing.view_rotate",
                    format!("the view rotation must be a finite number of degrees; got {angle}"),
                ));
            }
        }
        // `ROTATE 0` is the no-rotation default: identical copies, fit and
        // diagnostic to an omitted rotation.
        let rotate_angle = rotate.filter(|angle| *angle != 0.0);
        let Some(rotation) = crate::app_drawing_view_rotation::projection_rotation(&direction)
        else {
            return Err(CadError::Unsupported(format!(
                "drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM, \
                 ISO, DIMETRIC, TRIMETRIC and STANDARD; got {direction}"
            )));
        };
        if hidden {
            return self.draw_view_hidden(session, command, &direction, scale, rotate_angle);
        }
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
        if layout.viewports.len() >= 2 {
            if crate::app_drawing_view_more::is_projected_view_layout(&drawing, &layout) {
                return self.draw_view_more(
                    document_id,
                    layout_id,
                    &direction,
                    scale,
                    rotate_angle,
                    &rotation,
                );
            }
            return Err(invalid(
                "drawing.view_limit",
                "this build supports one projected side view per sheet",
            ));
        }
        let top_layer_name = "VIEW_TOP".to_string();
        let front_layer_name = format!("VIEW_{direction}");
        if drawing
            .layers()
            .any(|layer| layer.name.eq_ignore_ascii_case(&top_layer_name))
            || drawing
                .layers()
                .any(|layer| layer.name.eq_ignore_ascii_case(&front_layer_name))
        {
            return Err(invalid(
                "drawing.view_exists",
                "this document already has a projected-view layer",
            ));
        }
        if crate::app_drawing_sheet::model_bounds(&drawing).is_none() {
            return Err(invalid(
                "drawing.empty_model",
                "DRAWVIEW needs drawable model geometry",
            ));
        }
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(&drawing, layout_id);
        let ((min_x, min_y), (max_x, max_y)) = region;
        let (left_max, right_min) = two_band_split(region);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let top_layer = candidate.next_layer_id();
        let top_row = LayerRow {
            layer: Layer {
                id: top_layer,
                name: top_layer_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let front_layer = cad_domain::LayerId(top_layer.0 + 1);
        let front_row = LayerRow {
            layer: Layer {
                id: front_layer,
                name: front_layer_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        // Drop any stale DRAWMODELITEMS replay record for this copy layer as
        // soon as the layer ids are fixed: failures leave no record, an
        // unrotated/`ROTATE 0` success leaves none, and the rotation is
        // recorded only after the copies commit.
        let rotation_key = (document_id, layout_id, front_layer);
        self.drawing_view_rotations.remove(&rotation_key);
        let (source, stats) = view_source_entities_with_stats(&candidate);
        let mut copies: Vec<DbEntity> = Vec::new();
        for (layer, rotation) in [(top_layer, Transform3::identity()), (front_layer, rotation)] {
            for entity in &source {
                // A depth edge/curve that is edge-on in the projected
                // direction collapses and is skipped by the projection.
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
        let top_copies: Vec<DbEntity> = copies
            .iter()
            .filter(|entity| entity.layer == top_layer)
            .cloned()
            .collect();
        let front_copies: Vec<DbEntity> = copies
            .iter()
            .filter(|entity| entity.layer == front_layer)
            .cloned()
            .collect();
        let (top_min, top_max) = bounds_of(&top_copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the top projection has no drawable geometry",
            )
        })?;
        let (front_min, front_max) = bounds_of(&front_copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the projected copy has no drawable geometry",
            )
        })?;
        // `ROTATE` spins the requested projected copy in the paper plane about
        // its own pre-rotation bounds centre. Only the front/side copies move;
        // the `VIEW_TOP` copies keep their coordinates.
        let (front_min, front_max, rotation_center) = match rotate_angle {
            None => (front_min, front_max, None),
            Some(degrees) => {
                let center_x = (front_min.x + front_max.x) * 0.5;
                let center_y = (front_min.y + front_max.y) * 0.5;
                let (sin, cos) = degrees.to_radians().sin_cos();
                let mut matrix = Transform3::identity().matrix;
                matrix[0][0] = cos;
                matrix[0][1] = -sin;
                matrix[0][3] = center_x - cos * center_x + sin * center_y;
                matrix[1][0] = sin;
                matrix[1][1] = cos;
                matrix[1][3] = center_y - sin * center_x - cos * center_y;
                let rotation = Transform3 { matrix };
                for entity in &mut copies {
                    if entity.layer == front_layer {
                        entity.geometry = cad_db::transform_geometry(&entity.geometry, &rotation)?;
                    }
                }
                let rotated: Vec<DbEntity> = copies
                    .iter()
                    .filter(|entity| entity.layer == front_layer)
                    .cloned()
                    .collect();
                let (rotated_min, rotated_max) = bounds_of(&rotated).ok_or_else(|| {
                    invalid(
                        "drawing.view_empty",
                        "the projected copy has no drawable geometry",
                    )
                })?;
                (rotated_min, rotated_max, Some((center_x, center_y)))
            }
        };
        let mut viewports = layout.viewports.clone();
        let mut top_overrides = std::collections::BTreeMap::new();
        let mut front_overrides = std::collections::BTreeMap::new();
        for layer in candidate.layers() {
            if layer.id != top_layer {
                top_overrides.insert(layer.id, true);
            }
            if layer.id != front_layer {
                front_overrides.insert(layer.id, true);
            }
        }
        // The two new layer rows are not installed yet, so freeze each other
        // explicitly.
        top_overrides.insert(front_layer, true);
        front_overrides.insert(top_layer, true);
        viewports[0].clip = clip((min_x, min_y), (left_max, max_y));
        viewports[0].model_to_paper =
            fit_transform(top_min, top_max, (min_x, min_y), (left_max, max_y));
        viewports[0].layer_overrides = top_overrides;
        viewports.push(PaperViewport {
            clip: clip((right_min, min_y), (max_x, max_y)),
            model_to_paper: fit_transform_scaled(
                front_min,
                front_max,
                (right_min, min_y),
                (max_x, max_y),
                scale,
            ),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: front_overrides,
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
            freeze_layers_in_other_layouts(&candidate, layout_id, &[top_layer, front_layer]);
        let mut layout_changes: Vec<(LayoutId, Option<LayoutRow>)> =
            vec![(layout_id, Some(row.clone()))];
        layout_changes.extend(
            cross
                .iter()
                .map(|(id, _, after)| (*id, Some(after.clone()))),
        );
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "drawview",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (top_layer, Some(top_row.clone())),
                    (front_layer, Some(front_row.clone())),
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
                label: "drawview".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(top_layer, None, Some(top_row)),
                    layer_patch(front_layer, None, Some(front_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
        )?;
        if let (Some(degrees), Some(center)) = (rotate_angle, rotation_center) {
            self.drawing_view_rotations
                .insert(rotation_key, (degrees, center));
        }
        let mut message = format!(
            "DRAWVIEW: added top/front views on layers {top_layer_name}/{front_layer_name} \
             ({} copied rows); the copies do not update with the model, and section/\
             detail views are NOT IMPLEMENTED",
            copies.len()
        );
        if let Some(degrees) = rotate_angle {
            message.push_str(&format!(
                "; {front_layer_name} rotated {degrees} deg about its projected bounds centre"
            ));
        }
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.view_created".into(),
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
}
