impl Application {

    /// `DRAWSMARTDIM` on two selected `LINE`s: either two model lines (first
    /// supported view) or two copies on the same displayed
    /// `VIEW_*`/`SECTION_*`/`DETAIL_*` layer, or two copies spanning the paired
    /// layers of one `DRAWVIEW ... HIDDEN` view (that view's viewport, measured
    /// from the copy's displayed geometry). Validate both rows like the
    /// single-entity path (addressability, existence, model space unless a
    /// displayed copy, LINE geometry, layer visibility), resolve the shared
    /// viewport (refusing mixed model/copy pairs and copies from different
    /// views), then check view bounds and non-degenerate paper length and
    /// write one paper-space ARC + acute angle TEXT, or a linear distance
    /// dimension when the lines are parallel; one transaction/undo step.
    fn draw_smart_angle_dim(
        &mut self,
        _session: &SessionState,
        command: &Command,
        refs: &[SelectionRef],
        layout: cad_domain::LayoutId,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layout_row = drawing.layout(layout).ok_or_else(|| {
            invalid(
                "drawing.no_sheet",
                format!("layout {} is not in this document", layout.0),
            )
        })?;
        let default_viewport = first_supported_view(layout_row)
            .map(|(transform, _)| transform)
            .ok_or_else(|| {
                invalid(
                    "drawing.no_view",
                    format!("layout {} has no supported projected view", layout.0),
                )
            })?;
        // First pass: validate every selected row and classify its geometry
        // source (model-source row or row on a displayed copy layer).
        struct LineRow {
            copy_layer: Option<cad_domain::LayerId>,
            start: Point3,
            end: Point3,
        }
        let mut rows: Vec<LineRow> = Vec::with_capacity(2);
        for reference in refs {
            if reference.document != command.document {
                return Err(invalid(
                    "drawsmartdim.foreign_document",
                    "the selected row belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "drawsmartdim.not_addressable",
                    "DRAWSMARTDIM reads whole LINEs, never a block member or sub-element",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "drawsmartdim.missing",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let copy_layer = drawing.layer(entity.layer).and_then(|layer| {
                (is_dimension_copy_layer(&layer.name)
                    && !crate::app_drawing_detail_curves::is_model_source_layer(
                        &drawing,
                        entity.layer,
                    ))
                .then_some(layer.id)
            });
            if copy_layer.is_none() && entity.space != SpaceId::Model {
                return Err(invalid(
                    "drawsmartdim.not_model",
                    format!("entity {} is not a model-space row", entity.id.0),
                ));
            }
            let SemanticGeometry::Line { start, end } = &entity.geometry else {
                return Err(invalid(
                    "drawsmartdim.angle_lines",
                    "DRAWSMARTDIM needs two LINEs for an angle or parallel distance dimension: \
                     two model LINEs or two copies on the same view layer",
                ));
            };
            let layer_visible = drawing
                .layers()
                .any(|layer| layer.id == entity.layer && layer.visible);
            if !layer_visible
                || (copy_layer.is_none()
                    && !crate::app_drawing_detail_curves::is_model_source_layer(
                        &drawing,
                        entity.layer,
                    ))
            {
                return Err(invalid(
                    "drawsmartdim.not_in_view",
                    "the selected geometry is not visible in the active view",
                ));
            }
            rows.push(LineRow {
                copy_layer,
                start: *start,
                end: *end,
            });
        }
        // Resolve the shared viewport: two model rows keep the first supported
        // view, two copies on the same layer use that layer's viewport.
        let viewport: Box<cad_representation::layout::ViewportTransform> =
            match (rows[0].copy_layer, rows[1].copy_layer) {
                (None, None) => default_viewport,
                (Some(first), Some(second)) if first == second => {
                    crate::app_drawing_view_owner::copy_layer_view(&drawing, layout_row, first)
                        .map(|((transform, _), _)| transform)
                        .ok_or_else(|| {
                            invalid(
                                "drawsmartdim.not_in_view",
                                "the copy layer is not displayed by a single supported viewport",
                            )
                        })?
                }
                (Some(first), Some(second)) => {
                    let view =
                        crate::app_drawing_view_owner::copy_layer_view(&drawing, layout_row, first);
                    match view {
                        Some(((transform, _), layers)) if layers.owns(second) => transform,
                        _ => {
                            return Err(invalid(
                            "drawsmartdim.not_in_view",
                            "mixed model and copy geometry, or copies from different views, are \
                                 not dimensioned together",
                        ));
                        }
                    }
                }
                _ => {
                    return Err(invalid(
                        "drawsmartdim.not_in_view",
                        "mixed model and copy geometry, or copies from different views, are not \
                     dimensioned together",
                    ));
                }
            };
        let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
        let inside = |point: &Point3| {
            point.x >= min_x - 1e-9
                && point.x <= max_x + 1e-9
                && point.y >= min_y - 1e-9
                && point.y <= max_y + 1e-9
        };
        let mut lines: Vec<((f64, f64), (f64, f64))> = Vec::with_capacity(2);
        let mut model_lines: Vec<(Point3, Point3)> = Vec::with_capacity(2);
        for row in &rows {
            let a = viewport.model_to_paper(row.start);
            let b = viewport.model_to_paper(row.end);
            if !inside(&a) || !inside(&b) {
                return Err(invalid(
                    "drawsmartdim.outside_view",
                    "the selected LINE does not project inside the active view",
                ));
            }
            let length = (b.x - a.x).hypot(b.y - a.y);
            if !(length.is_finite() && length > 1e-9) {
                return Err(invalid(
                    "drawsmartdim.degenerate",
                    "the selected LINE projects to a zero or non-finite paper length",
                ));
            }
            lines.push(((a.x, a.y), (b.x, b.y)));
            model_lines.push((row.start, row.end));
        }
        let parallel: Option<ParallelLinesPlanned> =
            plan_parallel_line_dimension(model_lines[0], model_lines[1], viewport.as_ref())?;
        if let Some(planned) = parallel {
            return self.draw_smart_parallel_dim(command, layout, planned);
        }
        let planned = paper_angle(lines[0], lines[1])?;
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let entities = angle_dimension_entities(
            &mut candidate,
            layout,
            planned.center,
            planned.start,
            planned.sweep,
            planned.degrees,
        );
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "drawsmartdim",
                transaction,
                &[],
                entity_changes,
                &[],
                &[],
                &[],
            )?;
        change_set.scope.header();
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawsmartdim".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.smart_dimension".into(),
                message: format!(
                    "DRAWSMARTDIM: measured angle {:.2} degrees on layout {} and wrote a \
                     paper-space angular annotation (arc and text)",
                    planned.degrees, layout.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
