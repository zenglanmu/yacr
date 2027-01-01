//! The shared commit tail of the recorded model-document views
//! (`VIEWBASE`, `VIEWPROJ`, `VIEWDETAIL`, `VIEWSECTION`).
//!
//! The caller has already derived the copy rows of the new view. This module
//! allocates the copy layer(s) (and the static parent marker layer for a
//! detail/section view), builds the entities on a candidate database, re-fits
//! the sheet bands, commits one transaction/undo step, records the view in the
//! session map and emits the `*.created` diagnostic. Nothing is written before
//! the empty/budget checks pass.

use std::sync::Arc;

use cad_db::{
    DbEntity, DrawingDatabase, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{CadError, CadResult, Diagnostic, EntityId, LayerId, LayoutId, ObjectId, Point3};
use cad_history::{
    drawing_patch, layer_patch, layout_patch, linetype_patch, DrawingPatch, DrawingUndoRecord,
};

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_sheet::layout_view_region;
use crate::*;

use super::{geometry, layout, SourceViewKind, SourceViewRecord};

/// The marker draw orders of the static parent-view markers (clear of the
/// `VIEW_LABEL_ORDER` label and of the recorded-view copy rows at 900/1000+).
const DETAIL_MARK_ORDER: i64 = 9600;
const DETAIL_MARK_LABEL_ORDER: i64 = 9610;
const CUT_MARK_ORDER: i64 = 6100;
const CUT_MARK_LABEL_ORDER: i64 = 6110;
/// Paper offset of a marker letter label past its anchor (mm).
const MARK_LABEL_OFFSET: f64 = 2.0;
/// Extension/arrow geometry of the section cut marker (model/view units).
const CUT_ARROW_LENGTH: f64 = 6.0;
const CUT_ARROW_HALF_ANGLE: f64 = std::f64::consts::PI / 12.0;

/// Which family a recorded view belongs to: the layer naming and the static
/// parent marker are derived from it.
pub(super) enum RecordedViewFamily {
    /// `VIEWBASE` / `VIEWPROJ`.
    Source,
    /// `VIEWDETAIL`: static parent boundary circle + letter marker.
    Detail {
        center: [f64; 2],
        radius: f64,
        letter: char,
    },
    /// `VIEWSECTION`: static parent cut line, two view arrows + letter marker.
    Section {
        start: [f64; 2],
        end: [f64; 2],
        angle: f64,
        letter: char,
    },
}

/// The arguments of one shared recorded-view creation.
pub(super) struct RecordedViewRequest<'a> {
    pub(super) command: &'a Command,
    pub(super) placement: layout::Placement,
    pub(super) command_name: &'a str,
    pub(super) code_prefix: &'a str,
    pub(super) direction: &'a str,
    pub(super) scale: f64,
    pub(super) hidden: bool,
    pub(super) sources: &'a [EntityId],
    pub(super) parent: Option<LayerId>,
    pub(super) label: &'a str,
    pub(super) family: RecordedViewFamily,
    pub(super) derived: geometry::DerivedView,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    geometry::invalid(code, detail)
}

impl Application {
    /// The shared tail of `VIEWBASE`/`VIEWPROJ`/`VIEWDETAIL`/`VIEWSECTION`:
    /// allocate the layer(s) and entity ids on a candidate, re-fit the sheet
    /// bands, commit one transaction/undo step and record the view.
    pub(super) fn add_recorded_view(
        &mut self,
        request: RecordedViewRequest<'_>,
    ) -> CadResult<CommandOutcome> {
        let RecordedViewRequest {
            command,
            placement,
            command_name,
            code_prefix,
            direction,
            scale,
            hidden,
            sources,
            parent,
            label,
            family,
            derived,
        } = request;
        let document_id = command.document;
        let layout::Placement {
            layout_id,
            layout: sheet_layout,
            records,
        } = placement;
        let drawing = self.drawing(document_id)?.clone();
        if derived.visible.is_empty() && derived.hidden.is_empty() {
            return Err(invalid(
                "drawing.view_empty",
                format!("{command_name} has no drawable geometry"),
            ));
        }
        let row_count = derived.visible.len() + derived.hidden.len();
        if row_count > geometry::MAX_VIEW_ROWS {
            return Err(geometry::row_budget_error_named(
                view_budget_code(code_prefix),
                derived.visible.len(),
                derived.hidden.len(),
            ));
        }
        let numbering_prefix = match &family {
            RecordedViewFamily::Source => {
                if parent.is_some() {
                    "VIEW_PROJ"
                } else {
                    "VIEW_BASE"
                }
            }
            RecordedViewFamily::Detail { .. } => "VIEW_DETAIL",
            RecordedViewFamily::Section { .. } => "VIEW_SECTION",
        };
        let region = layout_view_region(&drawing, layout_id);
        let total_views = records.len() + 1;
        let clips = layout::source_view_clips(region, total_views);
        let own_clip = clips[total_views];
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let view_number = layout::next_free_view_number(&candidate, numbering_prefix);
        let visible_layer = candidate.next_layer_id();
        let (visible_name, hidden_name, hidden_layer, marker_layer, marker_name) = match &family {
            RecordedViewFamily::Source => {
                let visible_name = format!("{numbering_prefix}_{view_number}");
                let hidden_name = format!("{numbering_prefix}_HIDDEN_{view_number}");
                (
                    visible_name,
                    hidden_name,
                    hidden.then(|| LayerId(visible_layer.0 + 1)),
                    None,
                    String::new(),
                )
            }
            RecordedViewFamily::Detail { .. } => {
                let visible_name = format!("VIEW_DETAIL_{view_number}");
                let hidden_name = format!("VIEW_DETAIL_HIDDEN_{view_number}");
                let marker = LayerId(visible_layer.0 + if hidden { 2 } else { 1 });
                (
                    visible_name,
                    hidden_name,
                    hidden.then(|| LayerId(visible_layer.0 + 1)),
                    Some(marker),
                    format!("VIEW_DETAILMARK_{view_number}"),
                )
            }
            RecordedViewFamily::Section { .. } => {
                // The existing `SECTIONVIEW` ownership/lettering rule requires
                // `SECTION_<layer id>` paired with `CUTMARK_<layer id + 1>`, so
                // the marker takes `id + 1` and a hidden layer takes `id + 2`.
                let marker = LayerId(visible_layer.0 + 1);
                (
                    format!("SECTION_{}", visible_layer.0),
                    format!("SECTION_HIDDEN_{}", visible_layer.0),
                    hidden.then(|| LayerId(visible_layer.0 + 2)),
                    Some(marker),
                    format!("CUTMARK_{}", marker.0),
                )
            }
        };
        let visible_row = crate::app_drawing_view_hlr::layer_row(
            visible_layer,
            visible_name.clone(),
            LayerAttributes::default(),
        );
        let dashed =
            hidden.then(|| crate::app_drawing_view_hlr::hidden_dashed_linetype(&mut candidate));
        let hidden_row = match (hidden_layer, dashed.as_ref()) {
            (Some(id), Some(dashed)) => Some(crate::app_drawing_view_hlr::layer_row(
                id,
                hidden_name.clone(),
                crate::app_drawing_view_hlr::hidden_layer_attributes(&dashed.name),
            )),
            _ => None,
        };
        let marker_layer_row = marker_layer.map(|id| {
            crate::app_drawing_view_hlr::layer_row(
                id,
                marker_name.clone(),
                LayerAttributes::default(),
            )
        });
        let mut layer_rows: Vec<(LayerId, Option<LayerRow>)> =
            vec![(visible_layer, Some(visible_row.clone()))];
        if let (Some(id), Some(row)) = (hidden_layer, &hidden_row) {
            layer_rows.push((id, Some(row.clone())));
        }
        if let (Some(id), Some(row)) = (marker_layer, &marker_layer_row) {
            layer_rows.push((id, Some(row.clone())));
        }
        let (linetype_changes, linetype_patches) =
            match dashed.as_ref().and_then(|dashed| dashed.row.clone()) {
                Some(row) => (
                    vec![(row.id, Some(row.clone()))],
                    vec![linetype_patch(row.id, None, Some(row))],
                ),
                None => (Vec::new(), Vec::new()),
            };
        let mut view_entities =
            geometry::build_view_entities(&mut candidate, visible_layer, hidden_layer, &derived);
        let label_id = candidate.allocate_entity_id();
        let mut label_entity = crate::app_drawing_detail_geom::label(
            label_id,
            layout_id,
            (own_clip.0 .0 + 2.0, own_clip.0 .1 + 2.0),
            label,
        );
        label_entity.draw_order = super::VIEW_LABEL_ORDER + view_number as i64;
        view_entities.push(label_entity);
        let (view_min, view_max) =
            crate::app_drawing_view::bounds_of(&view_entities).ok_or_else(|| {
                invalid(
                    "drawing.view_empty",
                    format!("{command_name} has no drawable geometry"),
                )
            })?;
        let mut new_layers = vec![visible_layer];
        if let Some(id) = hidden_layer {
            new_layers.push(id);
        }
        if let Some(id) = marker_layer {
            new_layers.push(id);
        }
        let mut viewports = sheet_layout.viewports.clone();
        let initial_band = clips[0];
        viewports[0].clip = crate::app_drawing_view::clip(initial_band.0, initial_band.1);
        if let Some((min, max)) = geometry::top_model_bounds(&drawing) {
            viewports[0].model_to_paper =
                crate::app_drawing_view::fit_transform(min, max, initial_band.0, initial_band.1);
        }
        for layer in &new_layers {
            viewports[0].layer_overrides.insert(*layer, true);
        }
        for (index, record) in records.iter().enumerate() {
            let band = clips[index + 1];
            let mut own_layers = vec![record.visible_layer];
            if let Some(id) = record.hidden_layer {
                own_layers.push(id);
            }
            let bounds = layout::own_layer_bounds(&drawing, &own_layers);
            layout::refit_viewport(&mut viewports[index + 1], band, bounds, record.scale);
            for layer in &new_layers {
                viewports[index + 1].layer_overrides.insert(*layer, true);
            }
        }
        // The static parent marker is visible in the parent viewport only:
        // remove its freeze from that viewport's overrides.
        let parent_index = parent.and_then(|parent_layer| {
            records
                .iter()
                .position(|record| record.visible_layer == parent_layer)
        });
        if let (Some(marker), Some(index)) = (marker_layer, parent_index) {
            viewports[index + 1].layer_overrides.remove(&marker);
        }
        let mut new_overrides = layout::freeze_all_existing(&candidate);
        if let Some(marker) = marker_layer {
            new_overrides.insert(marker, true);
        }
        viewports.push(layout::new_viewport(
            own_clip,
            view_min,
            view_max,
            scale,
            new_overrides,
        ));
        let mut entities = view_entities;
        if let (Some(marker), Some(index)) = (marker_layer, parent_index) {
            let parent_viewport = viewports[index + 1].clone();
            let mut marker_entities =
                build_marker_entities(&mut candidate, layout_id, marker, &parent_viewport, &family);
            entities.append(&mut marker_entities);
        }
        let plot = drawing.plot_settings(layout_id).cloned();
        let row = LayoutRow {
            layout: Layout {
                id: layout_id,
                name: sheet_layout.name.clone(),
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
            &new_layers,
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
                code_prefix,
                transaction,
                &[],
                entity_changes,
                &[],
                &layer_rows,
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
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        let mut layer_patches = vec![layer_patch(visible_layer, None, Some(visible_row))];
        if let (Some(id), Some(row)) = (hidden_layer, hidden_row) {
            layer_patches.push(layer_patch(id, None, Some(row)));
        }
        if let (Some(id), Some(row)) = (marker_layer, marker_layer_row) {
            layer_patches.push(layer_patch(id, None, Some(row)));
        }
        self.publish_candidate_with_linetypes(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: code_prefix.into(),
                patches,
                block_patches: Vec::new(),
                layer_patches,
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
            linetype_patches,
        )?;
        let kind = match &family {
            RecordedViewFamily::Source => {
                if parent.is_some() {
                    SourceViewKind::Projected
                } else {
                    SourceViewKind::Base
                }
            }
            RecordedViewFamily::Detail {
                center,
                radius,
                letter,
            } => SourceViewKind::Detail {
                center: *center,
                radius: *radius,
                letter: *letter,
            },
            RecordedViewFamily::Section {
                start,
                end,
                angle,
                letter,
            } => SourceViewKind::Section {
                start: *start,
                end: *end,
                angle: *angle,
                letter: *letter,
            },
        };
        self.drawing_view_records.insert(
            (document_id, layout_id, visible_layer),
            SourceViewRecord {
                visible_layer,
                hidden_layer,
                direction: direction.to_string(),
                scale,
                hidden,
                sources: sources.to_vec(),
                parent,
                kind,
            },
        );
        let mut message = if hidden {
            format!(
                "{command_name} {direction}: added view on layers {visible_name}/{hidden_name} \
                 ({} visible + {} hidden rows) from {} source entity(ies), scale {scale}; the \
                 view is recorded for VIEWPROJ/VIEWUPDATE and its rows stay static until \
                 VIEWUPDATE runs",
                derived.visible.len(),
                derived.hidden.len(),
                sources.len()
            )
        } else {
            format!(
                "{command_name} {direction}: added view on layer {visible_name} ({} rows) from \
                 {} source entity(ies), scale {scale}; the view is recorded for \
                 VIEWPROJ/VIEWUPDATE and its rows stay static until VIEWUPDATE runs",
                derived.visible.len(),
                sources.len()
            )
        };
        if let Some(parent) = parent {
            message.push_str(&format!("; parent view layer {}", parent.0));
        }
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: format!("{code_prefix}.created"),
            message,
        }];
        crate::app_drawing_view_body::push_source_expansion_diagnostics(
            &mut diagnostics,
            command_name,
            derived.stats,
        );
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

/// The budget refusal code of one recorded-view family.
pub(super) fn view_budget_code(code_prefix: &str) -> &'static str {
    match code_prefix {
        "viewdetail" => "viewdetail.budget",
        "viewsection" => "viewsection.budget",
        _ => "viewbase.budget",
    }
}

/// The static marker rows a detail/section view writes for its parent.
fn build_marker_entities(
    candidate: &mut DrawingDatabase,
    layout_id: LayoutId,
    marker_layer: LayerId,
    parent_viewport: &PaperViewport,
    family: &RecordedViewFamily,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    match family {
        RecordedViewFamily::Source => {}
        RecordedViewFamily::Detail {
            center,
            radius,
            letter,
        } => {
            let circle_id = candidate.allocate_entity_id();
            let mut ring = crate::app_drawing_detail_geom::circle(
                circle_id,
                marker_layer,
                (center[0], center[1]),
                *radius,
            );
            ring.draw_order = DETAIL_MARK_ORDER;
            entities.push(ring);
            if let Some(paper) = parent_viewport.model_to_paper.inverse() {
                let diagonal = std::f64::consts::FRAC_1_SQRT_2;
                let mapped = paper.apply_point(Point3 {
                    x: center[0] + radius * diagonal,
                    y: center[1] + radius * diagonal,
                    z: 0.0,
                });
                let text_id = candidate.allocate_entity_id();
                let mut text = crate::app_drawing_detail_geom::label(
                    text_id,
                    layout_id,
                    (
                        mapped.x + MARK_LABEL_OFFSET * diagonal,
                        mapped.y + MARK_LABEL_OFFSET * diagonal,
                    ),
                    &letter.to_string(),
                );
                text.layer = LayerId(0);
                text.draw_order = DETAIL_MARK_LABEL_ORDER;
                entities.push(text);
            }
        }
        RecordedViewFamily::Section {
            start, end, letter, ..
        } => {
            let a = (start[0], start[1]);
            let b = (end[0], end[1]);
            for (index, (from, to)) in section_marker_segments(a, b).into_iter().enumerate() {
                let id = candidate.allocate_entity_id();
                let mut edge = crate::app_drawing_detail_geom::line(
                    id,
                    marker_layer,
                    from,
                    to,
                    CUT_MARK_ORDER + index as i64,
                );
                edge.draw_order = CUT_MARK_ORDER + index as i64;
                entities.push(edge);
            }
            if let Some(paper) = parent_viewport.model_to_paper.inverse() {
                let mapped_a = paper.apply_point(Point3 {
                    x: a.0,
                    y: a.1,
                    z: 0.0,
                });
                let mapped_b = paper.apply_point(Point3 {
                    x: b.0,
                    y: b.1,
                    z: 0.0,
                });
                let dx = mapped_b.x - mapped_a.x;
                let dy = mapped_b.y - mapped_a.y;
                let length = dx.hypot(dy);
                let (ux, uy) = if length > 1e-12 {
                    (dx / length, dy / length)
                } else {
                    (1.0, 0.0)
                };
                for (index, (px, py, sign)) in [
                    (mapped_a.x, mapped_a.y, -1.0),
                    (mapped_b.x, mapped_b.y, 1.0),
                ]
                .into_iter()
                .enumerate()
                {
                    let text_id = candidate.allocate_entity_id();
                    let mut text = crate::app_drawing_detail_geom::label(
                        text_id,
                        layout_id,
                        (
                            px + sign * MARK_LABEL_OFFSET * ux,
                            py + sign * MARK_LABEL_OFFSET * uy,
                        ),
                        &letter.to_string(),
                    );
                    text.layer = LayerId(0);
                    text.draw_order = CUT_MARK_LABEL_ORDER + index as i64;
                    entities.push(text);
                }
            }
        }
    }
    entities
}

/// The static parent-view cut marker: the cut segment `A -> B` plus two V view
/// arrows at the ends pointing into the kept half (the left side of `A -> B`).
fn section_marker_segments(a: (f64, f64), b: (f64, f64)) -> Vec<((f64, f64), (f64, f64))> {
    let mut segments = vec![(a, b)];
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let length = dx.hypot(dy);
    if length <= 1e-12 {
        return segments;
    }
    let t = (dx / length, dy / length);
    // Viewing direction: the kept half-plane is the left side of A -> B.
    let n = (-t.1, t.0);
    let p = (-n.1, n.0);
    let cos = CUT_ARROW_HALF_ANGLE.cos();
    let sin = CUT_ARROW_HALF_ANGLE.sin();
    for tip in [a, b] {
        for sign in [-1.0, 1.0] {
            let vx = -CUT_ARROW_LENGTH * (cos * n.0 + sign * sin * p.0);
            let vy = -CUT_ARROW_LENGTH * (cos * n.1 + sign * sin * p.1);
            segments.push((tip, (tip.0 + vx, tip.1 + vy)));
        }
    }
    segments
}
