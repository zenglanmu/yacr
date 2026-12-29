impl Application {
    /// `DRAWSMARTDIM`: one auto-typed linear, diameter or radius dimension on
    /// the selected model geometry, or an acute angle dimension on two
    /// selected model lines (a distance dimension when the two lines are
    /// parallel).
    ///
    /// The selected row must be a model-space `LINE`, `CIRCLE`, `ARC` or
    /// `ELLIPSE` on a visible non-copy model layer; viewport layer freezes
    /// (`layer_overrides`) only control sheet display and never hide a model
    /// source from this command.
    /// A selected copy row on a `VIEW_*`, `SECTION_*` or `DETAIL_*` layer is
    /// instead annotated through the viewport that displays that copy layer
    /// (its only unfrozen copy layer, or the paired visible + hidden layers of
    /// one `DRAWVIEW ... HIDDEN` view); the measurement is the copy's displayed
    /// geometry (projected line length, copy circle diameter, copy arc radius
    /// or copy ellipse major diameter) and the layer must be visible. A copy
    /// layer no viewport displays, or one that leaves several copy layers
    /// visible, keeps the existing not-in-view / not-a-model-row refusals.
    /// A `LINE` is
    /// projected by its endpoints and reuses the `DRAWDIM` paper annotation
    /// writer; a `CIRCLE` must lie in the view's XY plane (normal parallel to
    /// ±Z), is projected by its centre and one radius point, and is written as
    /// a `Ø` diameter text with one leader line on the same paper-annotation
    /// band. An `ARC` must lie in that plane too, is projected by its midpoint
    /// (start + sweep / 2, counter-clockwise around its normal), and is written
    /// as an `R` radius text with one leader line. Two selected model `LINE`s
    /// are projected by their endpoints, intersect on paper, and write one
    /// paper-space ARC (radius 12 mm, centered at the intersection) plus an
    /// acute `{angle:.2}°` value text; two selected copy `LINE`s on the same
    /// displayed copy layer take the same angle/distance path through that
    /// layer's viewport (the value is the copy's displayed geometry), while a
    /// mixed model/copy pair or copies from different layers are refused. A
    /// full `ELLIPSE` on that plane is written as a major-axis diameter `Ø`
    /// text with one leader line; a full model `ELLIPSE` whose plane is tilted
    /// (not facing, not edge-on) uses the projected-ellipse SVD major axis while
    /// the text keeps the true model diameter, and an edge-on plane keeps the
    /// old `drawsmartdim.not_in_view` refusal.
    pub(crate) fn draw_smart_dim(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "DRAWSMARTDIM")?;
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWSMARTDIM annotates the active paper sheet; switch to a sheet first",
            ));
        };
        let refs = session.selection.refs();
        if refs.is_empty() {
            return Err(invalid(
                "drawsmartdim.selection_required",
                "select one model LINE, CIRCLE or ARC to dimension",
            ));
        }
        if refs.len() > 2 {
            return Err(invalid(
                "drawsmartdim.one_entity",
                "DRAWSMARTDIM dimensions one entity, or two model LINEs for an angle, at a time",
            ));
        }
        if refs.len() == 2 {
            return self.draw_smart_angle_dim(session, command, refs, layout);
        }
        let reference = &refs[0];
        if reference.document != command.document {
            return Err(invalid(
                "drawsmartdim.foreign_document",
                "the selected row belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "drawsmartdim.not_addressable",
                "DRAWSMARTDIM reads a whole model LINE, CIRCLE or ARC, never a block member or \
                 sub-element",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layout_row = drawing.layout(layout).ok_or_else(|| {
            invalid(
                "drawing.no_sheet",
                format!("layout {} is not in this document", layout.0),
            )
        })?;
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "drawsmartdim.missing",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        let copy_layer = drawing.layer(entity.layer).and_then(|layer| {
            (is_dimension_copy_layer(&layer.name)
                && !crate::app_drawing_detail_curves::is_model_source_layer(&drawing, entity.layer))
            .then_some(layer.id)
        });
        let copy_view = copy_layer.and_then(|layer| {
            crate::app_drawing_view_owner::copy_layer_view(&drawing, layout_row, layer)
        });
        let (viewport, from_copy) = match copy_view {
            Some(((transform, _), _)) => (transform, true),
            None => {
                let (transform, _) = first_supported_view(layout_row).ok_or_else(|| {
                    invalid(
                        "drawing.no_view",
                        format!("layout {} has no supported projected view", layout.0),
                    )
                })?;
                (transform, false)
            }
        };
        if !from_copy && entity.space != SpaceId::Model {
            return Err(invalid(
                "drawsmartdim.not_model",
                format!("entity {} is not a model-space row", entity.id.0),
            ));
        }
        if !matches!(
            &entity.geometry,
            SemanticGeometry::Line { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Arc { .. }
                | SemanticGeometry::Ellipse { .. }
        ) {
            return Err(invalid(
                "drawsmartdim.not_line",
                "DRAWSMARTDIM dimensions a LINE, CIRCLE, ARC or ELLIPSE, or two model LINEs \
                 for an angle; other geometry is not implemented",
            ));
        }
        let layer_visible = drawing
            .layers()
            .any(|layer| layer.id == entity.layer && layer.visible);
        if !layer_visible
            || (!from_copy
                && !crate::app_drawing_detail_curves::is_model_source_layer(&drawing, entity.layer))
        {
            return Err(invalid(
                "drawsmartdim.not_in_view",
                "the selected LINE, CIRCLE or ARC is not visible in the active view",
            ));
        }
        let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
        let inside = |point: &Point3| {
            point.x >= min_x - 1e-9
                && point.x <= max_x + 1e-9
                && point.y >= min_y - 1e-9
                && point.y <= max_y + 1e-9
        };
        enum PlannedDim {
            Linear {
                start: (f64, f64),
                end: (f64, f64),
                distance: f64,
            },
            Diameter {
                center: (f64, f64),
                paper_radius: f64,
                diameter: f64,
            },
            Radius {
                mid: (f64, f64),
                radius: f64,
            },
            Ellipse(Box<EllipseMajorPlanned>),
        }
        let planned = match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                let a = viewport.model_to_paper(*start);
                let b = viewport.model_to_paper(*end);
                if !inside(&a) || !inside(&b) {
                    return Err(invalid(
                        "drawsmartdim.outside_view",
                        "the selected LINE does not project inside the active view",
                    ));
                }
                let distance = (end.x - start.x)
                    .hypot(end.y - start.y)
                    .hypot(end.z - start.z);
                if !(distance.is_finite() && distance > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected LINE has zero length",
                    ));
                }
                PlannedDim::Linear {
                    start: (a.x, a.y),
                    end: (b.x, b.y),
                    distance,
                }
            }
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                let center = *center;
                let normal = *normal;
                let radius = *radius;
                if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE has a non-finite centre",
                    ));
                }
                if !(radius.is_finite() && radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE has a zero or non-finite radius",
                    ));
                }
                let diameter = radius * 2.0;
                if !(diameter.is_finite() && diameter > 0.0) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE has a non-finite diameter",
                    ));
                }
                if !normal_faces_view(&normal) {
                    return Err(invalid(
                        "drawsmartdim.not_in_view",
                        "the selected CIRCLE does not face the active view",
                    ));
                }
                let paper_center = viewport.model_to_paper(center);
                if !inside(&paper_center) {
                    return Err(invalid(
                        "drawsmartdim.outside_view",
                        "the selected CIRCLE centre does not project inside the active view",
                    ));
                }
                let radius_edge = viewport.model_to_paper(Point3 {
                    x: center.x + radius,
                    y: center.y,
                    z: center.z,
                });
                let paper_radius =
                    (radius_edge.x - paper_center.x).hypot(radius_edge.y - paper_center.y);
                if !(paper_radius.is_finite() && paper_radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE projects to a zero or non-finite paper radius",
                    ));
                }
                PlannedDim::Diameter {
                    center: (paper_center.x, paper_center.y),
                    paper_radius,
                    diameter,
                }
            }
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                let center = *center;
                let normal = *normal;
                let radius = *radius;
                let start = *start;
                let sweep = *sweep;
                if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a non-finite centre",
                    ));
                }
                if !(radius.is_finite() && radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a zero or non-finite radius",
                    ));
                }
                if !(start.is_finite() && sweep.is_finite() && sweep.abs() > 1e-12) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a zero or non-finite sweep",
                    ));
                }
                let mid_angle = start + sweep / 2.0;
                if !mid_angle.is_finite() {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a non-finite mid angle",
                    ));
                }
                if !normal_faces_view(&normal) {
                    return Err(invalid(
                        "drawsmartdim.not_in_view",
                        "the selected ARC does not face the active view",
                    ));
                }
                let paper_center = viewport.model_to_paper(center);
                if !inside(&paper_center) {
                    return Err(invalid(
                        "drawsmartdim.outside_view",
                        "the selected ARC centre does not project inside the active view",
                    ));
                }
                let mid = crate::app_extended_w9_draw::arc_point(center, normal, radius, mid_angle);
                let paper_mid = viewport.model_to_paper(mid);
                if !inside(&paper_mid) {
                    return Err(invalid(
                        "drawsmartdim.outside_view",
                        "the selected ARC midpoint does not project inside the active view",
                    ));
                }
                let paper_radius =
                    (paper_mid.x - paper_center.x).hypot(paper_mid.y - paper_center.y);
                if !(paper_radius.is_finite() && paper_radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC projects to a zero or non-finite paper radius",
                    ));
                }
                PlannedDim::Radius {
                    mid: (paper_mid.x, paper_mid.y),
                    radius,
                }
            }
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                let planned = match plan_ellipse_major_dimension(
                    center,
                    normal,
                    major_axis,
                    *ratio,
                    *start,
                    *sweep,
                    viewport.as_ref(),
                ) {
                    Ok(planned) => planned,
                    Err(CadError::InvalidInput(message))
                        if !from_copy && message.starts_with("drawsmartdim.not_in_view:") =>
                    {
                        crate::app_drawing_items_tilted_ellipse::plan_tilted_ellipse_smart_dimension(
                            center,
                            normal,
                            major_axis,
                            *ratio,
                            *start,
                            *sweep,
                            viewport.as_ref(),
                        )?
                    }
                    Err(error) => return Err(error),
                };
                PlannedDim::Ellipse(Box::new(planned))
            }
            _ => unreachable!("the supported geometry was checked above"),
        };

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let (entities, diagnostic_message) = match planned {
            PlannedDim::Linear {
                start,
                end,
                distance,
            } => {
                let entities =
                    linear_dimension_entities(&mut candidate, layout, start, end, distance);
                (
                    entities,
                    format!(
                        "DRAWSMARTDIM: measured {distance:.2} model units on layout {} and wrote a \
                         paper-space linear annotation (angular smart dimensions are NOT \
                         IMPLEMENTED)",
                        layout.0
                    ),
                )
            }
            PlannedDim::Diameter {
                center,
                paper_radius,
                diameter,
            } => {
                let entities = diameter_dimension_entities(
                    &mut candidate,
                    layout,
                    center,
                    paper_radius,
                    diameter,
                );
                (
                    entities,
                    format!(
                        "DRAWSMARTDIM: measured diameter {diameter:.2} model units on layout {} \
                         and wrote a paper-space diameter annotation (angular smart \
                         dimensions are NOT IMPLEMENTED)",
                        layout.0
                    ),
                )
            }
            PlannedDim::Radius { mid, radius } => {
                let entities = radius_dimension_entities(&mut candidate, layout, mid, radius);
                (
                    entities,
                    format!(
                        "DRAWSMARTDIM: measured radius {radius:.2} model units on layout {} and \
                         wrote a paper-space radius annotation (angular smart dimensions are NOT \
                         IMPLEMENTED)",
                        layout.0
                    ),
                )
            }
            PlannedDim::Ellipse(planned) => {
                ellipse_major_dimension_entities(&mut candidate, layout, &planned)
            }
        };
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
                message: diagnostic_message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
