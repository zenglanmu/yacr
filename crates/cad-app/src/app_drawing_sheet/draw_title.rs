#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `DRAWTITLE <FIELD> <text>`: rewrite one title-block TEXT row.
    pub(crate) fn draw_title(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::DrawingTitle(input) = &command.payload else {
            return Err(invalid(
                "drawing.title_payload",
                "DRAWTITLE takes a DrawingTitle { field, value } payload",
            ));
        };
        let field =
            crate::drawing_title::DrawingTitleField::from_token(&input.field).ok_or_else(|| {
                invalid(
                    "drawing.title_field",
                    format!(
                        "unknown title field {:?} (expected title, sheet or scale)",
                        input.field
                    ),
                )
            })?;
        if input.value.len() > 256 {
            return Err(invalid(
                "drawing.title_too_long",
                "title-block text is limited to 256 bytes",
            ));
        }
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWTITLE edits the active paper sheet; switch to a sheet first",
            ));
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let id = crate::drawing_title::field_entity(&drawing, layout, field).ok_or_else(|| {
            invalid(
                "drawing.title_missing",
                format!(
                    "layout {} has no {} title field at its anchor",
                    layout.0,
                    field.token()
                ),
            )
        })?;
        let before = drawing
            .entity(id)
            .cloned()
            .ok_or_else(|| invalid("drawing.title_missing", "the title entity vanished"))?;
        let mut after = before.clone();
        let SemanticGeometry::Text { text, .. } = &mut after.geometry else {
            return Err(invalid(
                "drawing.title_missing",
                "the anchored title row is not a TEXT entity",
            ));
        };
        if *text == input.value {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: Some(ObjectId(id.0)),
                    code: "drawing.title_unchanged".into(),
                    message: format!("DRAWTITLE: {} already reads {:?}", field.token(), text),
                }],
                measurement: None,
                point_report: None,
            });
        }
        *text = input.value.clone();
        let transaction = next_transaction_id();
        let mut candidate = drawing;
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("drawtitle", transaction)?;
            staged.update_entity(after.clone())?;
            staged.commit()?
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawtitle".into(),
                patches: vec![drawing_patch(id, Some(before), Some(after))],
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
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "drawing.title_written".into(),
                message: format!(
                    "DRAWTITLE: layout {} {} now reads {:?}",
                    layout.0,
                    field.token(),
                    input.value
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
impl Application {
    /// `DRAWDIM <x1> <y1> <x2> <y2>`: one linear dimension on the active view.
    ///
    /// The four numbers are **paper** coordinates. Both points must lie inside the
    /// first supported viewport; the command maps them back through that
    /// viewport's paper→model transform, measures the model distance, and writes a
    /// paper-space annotation (dimension line, two end ticks, value text). The
    /// displayed number is the model measurement, not the paper length.
    pub(crate) fn draw_dim(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Points(points) = &command.payload else {
            return Err(invalid(
                "drawdim.invalid",
                "DRAWDIM takes a Points [start, end] payload",
            ));
        };
        let [start, end] = points.as_slice() else {
            return Err(invalid(
                "drawdim.invalid",
                "DRAWDIM needs exactly two paper points",
            ));
        };
        if !start.x.is_finite() || !start.y.is_finite() || !end.x.is_finite() || !end.y.is_finite()
        {
            return Err(invalid(
                "drawdim.invalid",
                "DRAWDIM coordinates must be finite",
            ));
        }
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWDIM annotates the active paper sheet; switch to a sheet first",
            ));
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let viewport = drawing
            .layout(layout)
            .and_then(|layout| {
                layout.viewports.iter().find_map(|viewport| {
                    match cad_representation::layout::viewport_transform(viewport) {
                        cad_representation::layout::ViewportState::Supported(transform) => {
                            Some(transform)
                        }
                        _ => None,
                    }
                })
            })
            .ok_or_else(|| {
                invalid(
                    "drawing.no_view",
                    format!("layout {} has no supported projected view", layout.0),
                )
            })?;
        let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
        let inside = |point: &Point3| {
            point.x >= min_x - 1e-9
                && point.x <= max_x + 1e-9
                && point.y >= min_y - 1e-9
                && point.y <= max_y + 1e-9
        };
        if !inside(start) || !inside(end) {
            return Err(invalid(
                "drawdim.outside_view",
                "both DRAWDIM points must lie inside the projected view",
            ));
        }
        let model_start = viewport.paper_to_model(*start);
        let model_end = viewport.paper_to_model(*end);
        let distance = (model_end.x - model_start.x)
            .hypot(model_end.y - model_start.y)
            .hypot(model_end.z - model_start.z);
        if !(distance.is_finite() && distance > 0.0) {
            return Err(invalid(
                "drawdim.degenerate",
                "DRAWDIM needs two distinct model points",
            ));
        }

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities = Vec::new();
        let mut push_line = |candidate: &mut DrawingDatabase, a: (f64, f64), b: (f64, f64)| {
            let id = candidate.allocate_entity_id();
            entities.push(line_entity(id, layout, a, b, 100 + entities.len() as i64));
        };
        push_line(&mut candidate, (start.x, start.y), (end.x, end.y));
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let length = dx.hypot(dy);
        let (nx, ny) = (-dy / length * 2.0, dx / length * 2.0);
        for (px, py) in [(start.x, start.y), (end.x, end.y)] {
            push_line(
                &mut candidate,
                (px - nx * 0.5, py - ny * 0.5),
                (px + nx * 0.5, py + ny * 0.5),
            );
        }
        let id = candidate.allocate_entity_id();
        entities.push(crate::drawing_title::paper_text(
            id,
            layout,
            Point3 {
                x: (start.x + end.x) * 0.5,
                y: (start.y + end.y) * 0.5 + 3.0,
                z: 0.0,
            },
            format!("{distance:.2}"),
            3.5,
            100 + entities.len() as i64,
        ));
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "drawdim",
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
                label: "drawdim".into(),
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
                code: "drawing.dimension_created".into(),
                message: format!(
                    "DRAWDIM: measured {distance:.2} model units on layout {} and wrote a \
                     paper-space linear annotation (parametric drawing dimensions are NOT \
                     IMPLEMENTED)",
                    layout.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
