
impl Application {
    /// `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`
    /// `[PATTERN ANSI31|ANSI32|ANSI37]`: one planar section of the single body.
    pub(crate) fn section_view(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::SectionView(input) => *input,
            _ => {
                return Err(invalid(
                    "drawing.section_payload",
                    "SECTIONVIEW takes a SectionView { start, end, hatch_angle_deg, \
                     hatch_scale, view_scale, pattern } payload",
                ))
            }
        };
        let hatch_angle = match input.hatch_angle_deg {
            Some(angle) if angle.is_finite() => normalized_hatch_angle(angle),
            Some(_) => {
                return Err(invalid(
                    "drawing.section_argument",
                    "the section hatch angle must be a finite number of degrees",
                ))
            }
            None => 45.0,
        };
        let hatch_scale = match input.hatch_scale {
            Some(scale) if scale.is_finite() && scale > 0.0 && scale <= SECTION_HATCH_SCALE_MAX => {
                scale
            }
            Some(scale) => {
                return Err(invalid(
                    "drawing.section_argument",
                    format!(
                        "the section hatch scale must be finite, greater than 0 and at most \
                         {SECTION_HATCH_SCALE_MAX}; got {scale}"
                    ),
                ))
            }
            None => 1.0,
        };
        let view_scale = match input.view_scale {
            Some(scale) if scale.is_finite() && scale > 0.0 && scale <= SECTION_HATCH_SCALE_MAX => {
                scale
            }
            Some(scale) => {
                return Err(invalid(
                    "drawing.section_argument",
                    format!(
                        "the section view scale must be finite, greater than 0 and at most \
                         {SECTION_HATCH_SCALE_MAX}; got {scale}"
                    ),
                ))
            }
            None => 1.0,
        };
        let SpaceId::Paper(layout_id) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "SECTIONVIEW adds a view to the active paper sheet; switch to a sheet first",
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
                "SECTIONVIEW needs an existing sheet view; run MAKEDRAWING first",
            ));
        }
        // The check is per sheet: a section on another layout is frozen in this
        // sheet's views and does not block a new one here.
        let has_section = drawing
            .layers()
            .filter(|layer| layer.name.starts_with("SECTION_"))
            .any(|layer| is_section_view_copy(&drawing, &layout, layer));
        if has_section {
            return Err(invalid(
                "drawing.section_exists",
                "this sheet already has a section view",
            ));
        }
        if layout.viewports.len() > 2 {
            return Err(invalid(
                "drawing.section_limit",
                "this build places a section view beside at most one projected view",
            ));
        }
        // Sections are lettered document-wide: viewport-owned `SECTION_` copy
        // layers on any sheet count, so a new sheet continues the sequence
        // instead of restarting (same-prefix user layers do not count).
        let letter = next_section_letter(&drawing)?;
        let bodies: Vec<(Point3, Point3)> = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .filter_map(body_bounds)
            .collect();
        if bodies.len() != 1 {
            return Err(invalid(
                "drawing.section_body",
                format!(
                    "SECTIONVIEW sections exactly one solid body; found {}",
                    bodies.len()
                ),
            ));
        }
        let (min, max) = bodies[0];
        let Some((horizontal, vertical)) = section_extents(min, max, &input) else {
            return Err(invalid(
                "drawing.section_miss",
                "the cut line must be axis-aligned and cross the body (a straight X or Y cut \
                 inside the body footprint, with non-zero height)",
            ));
        };
        let Some((model_min, model_max)) = crate::app_drawing_sheet::model_bounds(&drawing) else {
            return Err(invalid(
                "drawing.empty_model",
                "SECTIONVIEW needs drawable model geometry",
            ));
        };
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(&drawing, layout_id);
        let ((min_x, min_y), (max_x, max_y)) = region;
        let (left_max, right_min) = two_band_split(region);
        // The top of the section band: the region top in the historical
        // single-viewport layout, or the right-bottom band when an existing
        // second viewport keeps the right-top band. `second_top` is that upper
        // band's lower edge; `None` leaves the historical layout untouched.
        let (section_band_top, second_top) = if layout.viewports.len() == 2 {
            let (lower_max_y, upper_min_y) = detail_band_split(region);
            (lower_max_y, Some(upper_min_y))
        } else {
            (max_y, None)
        };
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let section_layer = candidate.next_layer_id();
        let layer_name = format!("SECTION_{}", section_layer.0);
        let layer_row = LayerRow {
            layer: Layer {
                id: section_layer,
                name: layer_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let mark_layer = LayerId(section_layer.0 + 1);
        let mark_name = format!("CUTMARK_{}", mark_layer.0);
        let mark_row = LayerRow {
            layer: Layer {
                id: mark_layer,
                name: mark_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let Some(marker) = cut_marker(&input, model_min, model_max) else {
            return Err(invalid(
                "drawing.section_miss",
                "the cut line must be axis-aligned and cross the body (a straight X or Y cut \
                 inside the body footprint, with non-zero height)",
            ));
        };
        let SectionGeometry {
            mut entities,
            truncated,
        } = section_geometry(
            section_layer,
            horizontal,
            vertical,
            hatch_angle,
            hatch_scale,
            input.pattern,
        );
        let label_id = candidate.allocate_entity_id();
        let section_label = format!("SECTION {letter}-{letter}");
        entities.push(label(
            label_id,
            layout_id,
            (left_max + 14.0, section_band_top + 3.0),
            &section_label,
        ));
        for (index, entity) in entities.iter_mut().enumerate() {
            entity.id = candidate.allocate_entity_id();
            entity.object.id = ObjectId(entity.id.0);
            entity.draw_order = 6000 + index as i64;
        }
        let section_rows = entities.len();
        let mut viewports = layout.viewports.clone();
        viewports[0].clip = clip((min_x, min_y), (left_max, max_y));
        viewports[0].model_to_paper =
            fit_transform(model_min, model_max, (min_x, min_y), (left_max, max_y));
        viewports[0].layer_overrides.insert(section_layer, true);
        if let Some(second_top) = second_top {
            // The existing second viewport keeps the right-top band, re-fitted
            // from its own visible copy geometry; the section takes the lower
            // band. Its layer overrides are preserved and freeze the new
            // section and cut-marker layers.
            let second = &viewports[1];
            let own = own_layers(&candidate, second);
            let second_entities: Vec<DbEntity> = own
                .iter()
                .flat_map(|layer| {
                    candidate
                        .entities()
                        .filter(|entity| entity.layer == *layer)
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .collect();
            if let Some((min, max)) = viewport_bounds(&second_entities) {
                viewports[1].clip = clip((right_min, second_top), (max_x, max_y));
                viewports[1].model_to_paper =
                    fit_transform(min, max, (right_min, second_top), (max_x, max_y));
            }
            viewports[1].layer_overrides.insert(section_layer, true);
            viewports[1].layer_overrides.insert(mark_layer, true);
        }
        // The parent viewport keeps `mark_layer` visible: it is not inserted in
        // `viewports[0].layer_overrides`. The marker is model geometry (cut line
        // + arrows) plus paper labels, all added to this one transaction.
        for (index, (a, b)) in marker.segments.into_iter().enumerate() {
            let id = candidate.allocate_entity_id();
            entities.push(line(
                id,
                mark_layer,
                a,
                b,
                CUTMARK_MODEL_ORDER + index as i64,
            ));
        }
        if let Some(paper) = viewports[0].model_to_paper.inverse() {
            let marker_label = letter.to_string();
            for (index, end) in marker.ends.into_iter().enumerate() {
                let mapped = paper.apply_point(Point3 {
                    x: end.0,
                    y: end.1,
                    z: 0.0,
                });
                let outward = if index == 0 {
                    -CUT_LABEL_OFFSET
                } else {
                    CUT_LABEL_OFFSET
                };
                let position = if marker.along_x {
                    (mapped.x + outward, mapped.y)
                } else {
                    (mapped.x, mapped.y + outward)
                };
                let id = candidate.allocate_entity_id();
                let mut text = label(id, layout_id, position, &marker_label);
                text.layer = mark_layer;
                text.draw_order = CUTMARK_LABEL_ORDER + index as i64;
                entities.push(text);
            }
        }
        let mut section_overrides = std::collections::BTreeMap::new();
        for layer in candidate.layers() {
            section_overrides.insert(layer.id, true);
        }
        // `mark_layer` is not installed in `candidate` yet, so the section
        // viewport freezes it explicitly: a section view shows only the
        // `SECTION_<id>` rows, never the parent cut marker.
        section_overrides.insert(mark_layer, true);
        let section_transform = fit_transform(
            Point3 {
                x: horizontal.0,
                y: vertical.0,
                z: 0.0,
            },
            Point3 {
                x: horizontal.1,
                y: vertical.1,
                z: 0.0,
            },
            (right_min, min_y),
            (max_x, section_band_top),
        );
        let view_center = ((right_min + max_x) * 0.5, (min_y + section_band_top) * 0.5);
        let section_transform = crate::app_drawing_detail_curves::scale_detail_transform(
            section_transform,
            view_scale,
            view_center,
        );
        viewports.push(PaperViewport {
            clip: clip((right_min, min_y), (max_x, section_band_top)),
            model_to_paper: section_transform,
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: section_overrides,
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
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let layout_before = layout_row(&candidate, layout_id);
        let cross = crate::app_drawing_view::freeze_layers_in_other_layouts(
            &candidate,
            layout_id,
            &[section_layer, mark_layer],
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
                "sectionview",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (section_layer, Some(layer_row.clone())),
                    (mark_layer, Some(mark_row.clone())),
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
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "sectionview".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(section_layer, None, Some(layer_row)),
                    layer_patch(mark_layer, None, Some(mark_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
        )?;
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.section_created".into(),
            message: format!(
                "SECTIONVIEW: added a {layer_name} section view ({section_rows} rows, hatch \
                 {hatch_angle} deg, scale {hatch_scale}) from the display bounds of one \
                 body and a {mark_name} \
                 parent cut marker ({} rows: cut line, two view arrows, two {letter} labels); \
                 stepped/partial sections, hollow cavities and associative updates are NOT \
                 IMPLEMENTED",
                entities.len() - section_rows
            ),
        }];
        if truncated {
            diagnostics.push(Diagnostic {
                object: None,
                code: "drawing.section_hatch_truncated".into(),
                message: format!(
                    "SECTIONVIEW: the hatch was capped at {HATCH_CAP} lines (angle {hatch_angle} \
                     deg, scale {hatch_scale}); increase SCALE to draw fewer, longer-spaced lines"
                ),
            });
        }
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
