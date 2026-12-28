#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn line_entity(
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
/// Build the paper entities of one linear dimension: the dimension line, two end
/// ticks and the display value. `distance` is the model measurement to show.
pub(crate) fn linear_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    start: (f64, f64),
    end: (f64, f64),
    distance: f64,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    {
        let mut push_line = |candidate: &mut DrawingDatabase, a: (f64, f64), b: (f64, f64)| {
            let id = candidate.allocate_entity_id();
            entities.push(line_entity(id, layout, a, b, 100 + entities.len() as i64));
        };
        push_line(candidate, start, end);
        let dx = end.0 - start.0;
        let dy = end.1 - start.1;
        let length = dx.hypot(dy);
        if length.is_finite() && length > 1e-9 {
            let (nx, ny) = (-dy / length * 2.0, dx / length * 2.0);
            for (px, py) in [start, end] {
                push_line(
                    candidate,
                    (px - nx * 0.5, py - ny * 0.5),
                    (px + nx * 0.5, py + ny * 0.5),
                );
            }
        }
    }
    let id = candidate.allocate_entity_id();
    entities.push(crate::drawing_title::paper_text(
        id,
        layout,
        Point3 {
            x: (start.0 + end.0) * 0.5,
            y: (start.1 + end.1) * 0.5 + 3.0,
            z: 0.0,
        },
        format!("{distance:.2}"),
        3.5,
        100 + entities.len() as i64,
    ));
    entities
}
/// Shared writer for radial paper dimensions: one leader LINE from `rim` to
/// `anchor`, followed by one `{prefix}{value:.2}` text on the same annotation
/// band. Both points are paper-space values.
pub(super) fn radial_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    rim: (f64, f64),
    anchor: (f64, f64),
    prefix: &str,
    value: f64,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    let id = candidate.allocate_entity_id();
    entities.push(line_entity(
        id,
        layout,
        rim,
        anchor,
        100 + entities.len() as i64,
    ));
    let id = candidate.allocate_entity_id();
    entities.push(crate::drawing_title::paper_text(
        id,
        layout,
        Point3 {
            x: anchor.0,
            y: anchor.1,
            z: 0.0,
        },
        format!("{prefix}{value:.2}"),
        3.5,
        100 + entities.len() as i64,
    ));
    entities
}
/// Build the paper entities of one diameter dimension: one leader LINE from the
/// projected circle's 45° point to the text anchor and the `Ø` display text.
/// `center` and `paper_radius` are paper-space values; `diameter` is the model
/// measurement to show.
pub(crate) fn diameter_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    center: (f64, f64),
    paper_radius: f64,
    diameter: f64,
) -> Vec<DbEntity> {
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let rim = (
        center.0 + paper_radius * diagonal,
        center.1 + paper_radius * diagonal,
    );
    let anchor = (rim.0 + 4.0, rim.1 + 4.0);
    radial_dimension_entities(candidate, layout, rim, anchor, "Ø", diameter)
}
/// Build the paper entities of one radius dimension: one leader LINE from the
/// projected arc midpoint `mid` to the text anchor `mid + (4, 4)` and the `R`
/// display text. `mid` is a paper-space value; `radius` is the model
/// measurement to show.
pub(crate) fn radius_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: LayoutId,
    mid: (f64, f64),
    radius: f64,
) -> Vec<DbEntity> {
    let anchor = (mid.0 + 4.0, mid.1 + 4.0);
    radial_dimension_entities(candidate, layout, mid, anchor, "R", radius)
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
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                ..
            } => {
                if let Some((half_x, half_y)) = ellipse_xy_half_extent(*normal, *major_axis, *ratio)
                {
                    include(center.x - half_x, center.y - half_y);
                    include(center.x + half_x, center.y + half_y);
                }
            }
            SemanticGeometry::Spline { control_points, .. } => {
                for point in control_points {
                    include(point.x, point.y);
                }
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

/// The XY half-extents of a (possibly tilted) model ellipse. Its
/// parameterisation is `center + major·cos t + minor·sin t` with
/// `minor = cross(normal, major_unit) * |major| * |ratio|` (the tessellator
/// convention), so the XY support is the root-sum-square of each projected
/// semiaxis component's two vector components.
fn ellipse_xy_half_extent(normal: Point3, major_axis: Point3, ratio: f64) -> Option<(f64, f64)> {
    let major_len = major_axis.x.hypot(major_axis.y).hypot(major_axis.z);
    if !major_len.is_finite() || major_len <= 1e-12 || !ratio.is_finite() {
        return None;
    }
    let major_unit = Point3 {
        x: major_axis.x / major_len,
        y: major_axis.y / major_len,
        z: major_axis.z / major_len,
    };
    let mut minor_dir = cad_geometry::cross(
        cad_geometry::normalize(normal),
        cad_geometry::normalize(major_unit),
    );
    if cad_geometry::length(minor_dir) < 1e-9 {
        minor_dir = cad_geometry::cross(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_unit,
        );
    }
    if cad_geometry::length(minor_dir) < 1e-9 {
        minor_dir = Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
    }
    let minor = cad_geometry::scale(cad_geometry::normalize(minor_dir), major_len * ratio.abs());
    Some((major_axis.x.hypot(minor.x), major_axis.y.hypot(minor.y)))
}

impl Application {
    /// `MAKEDRAWING`: create the first sheet, its title block and one model view.
    pub(crate) fn make_drawing(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.create_sheet(session, command, "makedrawing", "MAKEDRAWING")
    }

    /// `NEWSHEET`: append another sheet (default A4) and switch to it.
    pub(crate) fn new_sheet(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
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
        let format = match &command.payload {
            CommandPayload::None => crate::SheetFormat::A4,
            CommandPayload::SheetFormat(format) => *format,
            _ => {
                return Err(invalid(
                    "drawing.sheet_payload",
                    format!(
                        "{command_name} takes an optional sheet format A4, A3, A2, A1 or A0 \
                         or ANSI_A, ANSI_B, ANSI_C, ANSI_D or ANSI_E"
                    ),
                ))
            }
        };
        let sheet_w = format.width();
        let sheet_h = format.height();
        let (view_min, view_max) = view_region(sheet_w, sheet_h);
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
        let view_w = view_max.0 - view_min.0;
        let view_h = view_max.1 - view_min.1;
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
            x: (view_min.0 + view_max.0) * 0.5,
            y: (view_min.1 + view_max.1) * 0.5,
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
                    x: view_min.0,
                    y: view_min.1,
                    z: 0.0,
                },
                Point3 {
                    x: view_max.0,
                    y: view_min.1,
                    z: 0.0,
                },
                Point3 {
                    x: view_max.0,
                    y: view_max.1,
                    z: 0.0,
                },
                Point3 {
                    x: view_min.0,
                    y: view_max.1,
                    z: 0.0,
                },
            ],
            model_to_paper: Transform3 { matrix },
            completeness: Completeness::Complete,
            layer_overrides: {
                // A new sheet starts with only the model visible: view/section/
                // detail copies and their parent-view markers belong to another
                // sheet's viewports.
                let mut overrides = std::collections::BTreeMap::new();
                for layer in drawing.layers() {
                    let name = layer.name.to_ascii_uppercase();
                    if name.starts_with("VIEW_")
                        || name.starts_with("SECTION_")
                        || name.starts_with("DETAIL_")
                        || name.starts_with("CUTMARK_")
                        || name.starts_with("DETAILMARK_")
                    {
                        overrides.insert(layer.id, true);
                    }
                }
                overrides
            },
            frame: None,
            source_handle: None,
            locked: false,
            hide_plot: false,
            off: false,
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
        // The new layout takes the next monotonic id, so the layout table
        // sorts it last: its automatic page number is its 1-based position and
        // the total includes every existing layout.
        let mut sheet_layouts: Vec<LayoutId> =
            candidate.layouts().map(|layout| layout.id).collect();
        let total_sheets = sheet_layouts.len() + 1;
        sheet_layouts.push(layout_id);
        let mut entities = Vec::new();
        let mut push = |candidate: &mut DrawingDatabase, a: (f64, f64), b: (f64, f64)| {
            let id = candidate.allocate_entity_id();
            entities.push(line_entity(id, layout_id, a, b, entities.len() as i64));
        };
        // The 14 template lines: sheet border, view frame and title block. The
        // template lives on `sheet_format` so `SHEETFORMAT` migrates the exact
        // same geometry in the same `draw_order` bands.
        for (a, b) in super::sheet_format::template_lines(format) {
            push(&mut candidate, a, b);
        }
        let scale = 1.0 / paper_per_model;
        for field in crate::drawing_title::DrawingTitleField::ALL {
            let id = candidate.allocate_entity_id();
            let text = match field {
                crate::drawing_title::DrawingTitleField::Sheet => {
                    crate::drawing_title::sheet_number_text(total_sheets, total_sheets)
                }
                _ => field.default_text(scale),
            };
            entities.push(crate::drawing_title::text_entity(
                id,
                layout_id,
                field,
                sheet_w,
                text,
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
        // Renumber the existing sheets' automatic page numbers in the same
        // validated batch so one NEWSHEET/MAKEDRAWING write is one revision and
        // one undo step; the new sheet's own title text was written above with
        // its position.
        let renumbered = crate::drawing_title::renumber_sheet_titles(&candidate, &sheet_layouts);
        let mut entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        entity_changes.extend(
            renumbered
                .iter()
                .map(|patch| (patch.after.id, Some(patch.after.clone()))),
        );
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
        let mut patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        patches.extend(renumbered.iter().map(|patch| {
            drawing_patch(
                patch.after.id,
                Some(patch.before.clone()),
                Some(patch.after.clone()),
            )
        }));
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
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
