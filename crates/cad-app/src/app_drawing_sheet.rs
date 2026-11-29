//! `MAKEDRAWING`: one drawing sheet with a title block and one projected view.
//!
//! SolidWorks' "Make Drawing from Part" creates a sheet, a title block and a
//! model view. This bounded command does exactly that much with the models this
//! build already has:
//!
//! * one new paper layout (`SheetN`) with a **real paper viewport**: the existing
//!   renderer clips and projects model geometry into it, so the view is drawn, not
//!   a stored placeholder;
//! * a geometric title block and view frame drawn as ordinary paper-space LINE
//!   rows, so they persist and plot through the same element table;
//! * the camera is fitted to the new sheet and the session switches to it.
//!
//! Everything lands in **one** revision and one undo step through the validated
//! combined layout/entity batch. The view fits the model bounds at a uniform
//! scale (never rotated), which is the only transform the layout renderer
//! supports. Text inside the title block, projected/section/detail views and
//! annotation/BOM tools are **not** implemented; they stay explicit pending rows
//! in the drawing profile.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layout, LayoutRow, PaperViewport, Style, StyleTableChanges,
};
use cad_domain::{
    Completeness, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, Transform3,
};
use cad_history::{drawing_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

/// The A4 portrait paper size the sheet frame is drawn for (millimetres).
const SHEET_W: f64 = 297.0;
const SHEET_H: f64 = 210.0;
/// View clip inside the sheet border.
const VIEW_MIN: (f64, f64) = (30.0, 60.0);
const VIEW_MAX: (f64, f64) = (277.0, 190.0);

fn line_entity(
    id: EntityId,
    layout: LayoutId,
    a: (f64, f64),
    b: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a.0,
                y: a.1,
                z: 0.0,
            },
            end: Point3 {
                x: b.0,
                y: b.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

/// The model-space XY bounds of every drawable row this build projects.
pub(crate) fn model_bounds(drawing: &DrawingDatabase) -> Option<(Point3, Point3)> {
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: 0.0,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: 0.0,
    };
    let mut grew = false;
    let mut include = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min.x = min.x.min(x);
            min.y = min.y.min(y);
            max.x = max.x.max(x);
            max.y = max.y.max(y);
            grew = true;
        }
    };
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model {
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                include(start.x, start.y);
                include(end.x, end.y);
            }
            SemanticGeometry::Polyline { points, .. } => {
                for point in points {
                    include(point.x, point.y);
                }
            }
            SemanticGeometry::Circle { center, radius, .. }
            | SemanticGeometry::Arc { center, radius, .. } => {
                include(center.x - radius, center.y - radius);
                include(center.x + radius, center.y + radius);
            }
            SemanticGeometry::Point(point) => include(point.x, point.y),
            SemanticGeometry::Body3d(body) => {
                for point in &body.display.mesh.vertices {
                    include(point.x, point.y);
                }
            }
            _ => {}
        }
    }
    grew.then_some((min, max))
}

impl Application {
    /// `MAKEDRAWING`: create the first sheet, its title block and one model view.
    pub(crate) fn make_drawing(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "MAKEDRAWING")?;
        self.create_sheet(session, command, "makedrawing", "MAKEDRAWING")
    }

    /// `NEWSHEET`: append another A4 sheet and switch to it.
    pub(crate) fn new_sheet(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "NEWSHEET")?;
        self.create_sheet(session, command, "newsheet", "NEWSHEET")
    }

    fn create_sheet(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        change_label: &str,
        command_name: &str,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let (min, max) = model_bounds(&drawing).ok_or_else(|| {
            invalid(
                "drawing.empty_model",
                "MAKEDRAWING needs drawable model geometry (lines, curves or a body display mesh)",
            )
        })?;
        if drawing.layer(LayerId(0)).is_none() {
            return Err(invalid(
                "drawing.missing_layer",
                "MAKEDRAWING draws its title block on layer 0, which this document does not have",
            ));
        }
        let mut name_index = 1usize;
        let name = loop {
            let candidate = format!("Sheet{name_index}");
            if !drawing
                .layouts()
                .any(|layout| layout.name.eq_ignore_ascii_case(&candidate))
            {
                break candidate;
            }
            name_index += 1;
        };

        // Uniform fit inside the view clip, with a small margin. The renderer
        // accepts only one axis-aligned scale, so this is the whole view solve.
        let model_w = (max.x - min.x).max(1e-9);
        let model_h = (max.y - min.y).max(1e-9);
        let view_w = VIEW_MAX.0 - VIEW_MIN.0;
        let view_h = VIEW_MAX.1 - VIEW_MIN.1;
        let paper_per_model = (view_w / model_w).min(view_h / model_h) * 0.9;
        if !(paper_per_model.is_finite() && paper_per_model > 0.0) {
            return Err(invalid(
                "drawing.view_scale_invalid",
                "the model bounds do not produce a finite view scale",
            ));
        }
        let model_per_paper = 1.0 / paper_per_model;
        let view_center = Point3 {
            x: (min.x + max.x) * 0.5,
            y: (min.y + max.y) * 0.5,
            z: 0.0,
        };
        let paper_center = Point3 {
            x: (VIEW_MIN.0 + VIEW_MAX.0) * 0.5,
            y: (VIEW_MIN.1 + VIEW_MAX.1) * 0.5,
            z: 0.0,
        };
        let mut matrix = Transform3::identity().matrix;
        matrix[0][0] = model_per_paper;
        matrix[1][1] = model_per_paper;
        matrix[0][3] = view_center.x - paper_center.x * model_per_paper;
        matrix[1][3] = view_center.y - paper_center.y * model_per_paper;
        let viewport = PaperViewport {
            clip: vec![
                Point3 {
                    x: VIEW_MIN.0,
                    y: VIEW_MIN.1,
                    z: 0.0,
                },
                Point3 {
                    x: VIEW_MAX.0,
                    y: VIEW_MIN.1,
                    z: 0.0,
                },
                Point3 {
                    x: VIEW_MAX.0,
                    y: VIEW_MAX.1,
                    z: 0.0,
                },
                Point3 {
                    x: VIEW_MIN.0,
                    y: VIEW_MAX.1,
                    z: 0.0,
                },
            ],
            model_to_paper: Transform3 { matrix },
            completeness: Completeness::Complete,
            layer_overrides: {
                // A new sheet starts with only the model visible: view/section/
                // detail copies belong to another sheet's viewports.
                let mut overrides = std::collections::BTreeMap::new();
                for layer in drawing.layers() {
                    let name = layer.name.to_ascii_uppercase();
                    if name.starts_with("VIEW_")
                        || name.starts_with("SECTION_")
                        || name.starts_with("DETAIL_")
                    {
                        overrides.insert(layer.id, true);
                    }
                }
                overrides
            },
        };
        let layout_id = LayoutId(drawing.next_layout_id().0.max(1));
        let row = LayoutRow {
            layout: Layout {
                id: layout_id,
                name: name.clone(),
                viewports: vec![viewport],
            },
            plot: None,
        };

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities = Vec::new();
        let mut push = |candidate: &mut DrawingDatabase, a: (f64, f64), b: (f64, f64)| {
            let id = candidate.allocate_entity_id();
            entities.push(line_entity(id, layout_id, a, b, entities.len() as i64));
        };
        // Sheet border and the view frame.
        for (a, b) in [
            ((10.0, 10.0), (SHEET_W - 10.0, 10.0)),
            ((SHEET_W - 10.0, 10.0), (SHEET_W - 10.0, SHEET_H - 10.0)),
            ((SHEET_W - 10.0, SHEET_H - 10.0), (10.0, SHEET_H - 10.0)),
            ((10.0, SHEET_H - 10.0), (10.0, 10.0)),
            (VIEW_MIN, (VIEW_MAX.0, VIEW_MIN.1)),
            ((VIEW_MAX.0, VIEW_MIN.1), VIEW_MAX),
            (VIEW_MAX, (VIEW_MIN.0, VIEW_MAX.1)),
            ((VIEW_MIN.0, VIEW_MAX.1), VIEW_MIN),
        ] {
            push(&mut candidate, a, b);
        }
        // Title block: outer box, one horizontal and one vertical subdivision.
        for (a, b) in [
            ((167.0, 10.0), (SHEET_W - 10.0, 10.0)),
            ((SHEET_W - 10.0, 10.0), (SHEET_W - 10.0, 48.0)),
            ((SHEET_W - 10.0, 48.0), (167.0, 48.0)),
            ((167.0, 48.0), (167.0, 10.0)),
            ((167.0, 29.0), (SHEET_W - 10.0, 29.0)),
            ((230.0, 10.0), (230.0, 48.0)),
        ] {
            push(&mut candidate, a, b);
        }
        let scale = 1.0 / paper_per_model;
        for field in crate::drawing_title::DrawingTitleField::ALL {
            let id = candidate.allocate_entity_id();
            entities.push(crate::drawing_title::text_entity(
                id,
                layout_id,
                field,
                field.default_text(scale),
                entities.len() as i64,
            ));
        }
        // TEXT rows resolve their font through a text style. A fresh document may
        // have none, so create the conventional `Standard` style in this same
        // revision; an existing row is left untouched.
        let style_id = StyleId(0);
        let style_before = candidate.style(style_id).cloned();
        let style_changes: Vec<(StyleId, Option<Style>)> = if style_before.is_none() {
            vec![(
                style_id,
                Some(Style {
                    id: style_id,
                    name: "Standard".into(),
                    resource_keys: Vec::new(),
                }),
            )]
        } else {
            Vec::new()
        };
        let style_after = style_changes.first().and_then(|(_, row)| row.clone());
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts_and_styles(
                change_label,
                transaction,
                &[],
                entity_changes,
                &[],
                &[],
                &[(layout_id, Some(row.clone()))],
                StyleTableChanges {
                    styles: &style_changes,
                    ..Default::default()
                },
            )?;
        // The ids were allocated before the batch, so the database's own
        // watermark diff cannot see the new rows; the header (id counters) is
        // dirty and must be rewritten or a reopened document would reuse them.
        change_set.scope.header();
        let after_row = layout_row(&candidate, layout_id);
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: change_label.into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: if style_changes.is_empty() {
                    Vec::new()
                } else {
                    vec![cad_history::style_patch(
                        style_id,
                        style_before,
                        style_after,
                    )]
                },
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: vec![layout_patch(layout_id, None, after_row)],
                merge_key: None,
            },
        )?;

        session.active_space = SpaceId::Paper(layout_id);
        let _ = self.fit_active_space(session, &command.viewport, false);
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.sheet_created".into(),
                message: format!(
                    "{command_name}: created sheet \"{name}\" with one model view (scale 1:{:.3}) and \
                     a {}-line title block; sheet text, projected/section/detail views and BOM \
                     are NOT IMPLEMENTED for a fresh sheet (run DRAWVIEW/DRAWBOM after it)",
                    1.0 / paper_per_model,
                    entities.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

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
