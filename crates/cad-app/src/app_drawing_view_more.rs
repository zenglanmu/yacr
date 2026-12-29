//! Additional `DRAWVIEW` side views on one sheet: after the first `DRAWVIEW`
//! has created `VIEW_TOP` + `VIEW_<direction>` and two viewports, each further
//! `DRAWVIEW <direction>` call appends one `VIEW_<direction>` copy layer and
//! one paper viewport, up to four projected side views (`top + 4`).
//!
//! The first call keeps the historical two-band layout. Appended views re-fit
//! every projected viewport into a deterministic 5-band layout (top/front on
//! the left, the first side view full-height on the right for three views, the
//! two later side views in the right upper/lower bands for four views, and the
//! three later side views in three equal right-column bands for five views).
//! `SCALE` applies to the new viewport's fit; existing projected viewports
//! keep their own scale factor when re-fitted. Same-direction repeats stay
//! `drawing.view_exists`; a fifth side view is refused by name.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_sheet::{invalid, layout_view_region, model_bounds, projected_view_clips};
use crate::app_drawing_view::{
    bounds_of, clip, fit_transform_scaled, freeze_layers_in_other_layouts,
};
use crate::app_drawing_view_body::{
    push_source_expansion_diagnostics, view_source_entities_with_stats,
};
use crate::app_drawing_view_curves::{copy_type_key, project_geometry};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SpaceId, Transform3};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

/// Maximum total paper viewports on one sheet (the top view plus four
/// projected side views).
const MAX_VIEWPORTS: usize = 5;

/// True when the layout consists entirely of `DRAWVIEW`-created projected
/// views: `VIEW_TOP` exists and every viewport shows either one `VIEW_*` copy
/// layer or the paired `VIEW_<dir>` + `VIEW_HIDDEN_<dir>` hidden-line layers
/// (its only unfrozen copy-geometry layers). Other layouts (a section or
/// detail viewport, an imported view or a manual viewport) keep their old
/// `drawing.view_limit` refusal.
pub(crate) fn is_projected_view_layout(drawing: &DrawingDatabase, layout: &Layout) -> bool {
    if !drawing
        .layers()
        .any(|layer| layer.name.eq_ignore_ascii_case("VIEW_TOP"))
    {
        return false;
    }
    layout
        .viewports
        .iter()
        .all(|viewport| projected_view_layer_ids(drawing, viewport).is_some())
}

/// The unfrozen copy-geometry layers of one projected viewport: one `VIEW_*`
/// layer for a plain projected view, or the visible `VIEW_<dir>` layer plus its
/// paired `VIEW_HIDDEN_<dir>` layer for a `DRAWVIEW ... HIDDEN` view. The
/// visible layer is always first.
pub(crate) fn projected_view_layer_ids(
    drawing: &DrawingDatabase,
    viewport: &PaperViewport,
) -> Option<Vec<LayerId>> {
    let copies: Vec<&cad_db::Layer> = drawing
        .layers()
        .filter(|layer| {
            crate::app_drawing_items::is_dimension_copy_layer(&layer.name)
                && !viewport
                    .layer_overrides
                    .get(&layer.id)
                    .copied()
                    .unwrap_or(false)
        })
        .collect();
    if copies.len() == 1 {
        let only = copies[0];
        return only
            .name
            .to_ascii_uppercase()
            .starts_with("VIEW_")
            .then_some(vec![only.id]);
    }
    if copies.len() != 2 {
        return None;
    }
    let is_hidden = |name: &str| name.to_ascii_uppercase().starts_with("VIEW_HIDDEN_");
    let (base, hidden) = if !is_hidden(&copies[0].name) && is_hidden(&copies[1].name) {
        (copies[0], copies[1])
    } else if !is_hidden(&copies[1].name) && is_hidden(&copies[0].name) {
        (copies[1], copies[0])
    } else {
        return None;
    };
    let base_upper = base.name.to_ascii_uppercase();
    let direction = base_upper.strip_prefix("VIEW_")?;
    if direction.is_empty() || direction.starts_with("HIDDEN_") {
        return None;
    }
    if hidden.name.to_ascii_uppercase() != format!("VIEW_HIDDEN_{direction}") {
        return None;
    }
    Some(vec![base.id, hidden.id])
}

fn clip_bounds(clip: &[Point3]) -> ((f64, f64), (f64, f64)) {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in clip {
        min.0 = min.0.min(point.x);
        min.1 = min.1.min(point.y);
        max.0 = max.0.max(point.x);
        max.1 = max.1.max(point.y);
    }
    (min, max)
}

/// The unscaled paper-per-model fit base of one clip.
fn fit_base(min: Point3, max: Point3, clip: ((f64, f64), (f64, f64))) -> f64 {
    let model_w = (max.x - min.x).max(1e-9);
    let model_h = (max.y - min.y).max(1e-9);
    let view_w = clip.1 .0 - clip.0 .0;
    let view_h = clip.1 .1 - clip.0 .1;
    (view_w / model_w).min(view_h / model_h) * 0.9
}

/// Re-fit an existing projected viewport into its new band, preserving the
/// `SCALE` factor it was originally drawn with (the stored matrix diagonal is
/// `1 / (fit_base * scale)`).
pub(crate) fn refit_existing_viewport(
    viewport: &mut PaperViewport,
    new_clip: ((f64, f64), (f64, f64)),
    min: Point3,
    max: Point3,
) {
    let old_clip = clip_bounds(&viewport.clip);
    let old_base = fit_base(min, max, old_clip);
    let stored = viewport.model_to_paper.matrix[0][0];
    let scale = if stored.is_finite() && stored > 0.0 && old_base > 0.0 {
        let candidate = 1.0 / (stored * old_base);
        if candidate.is_finite() && candidate > 0.0 {
            candidate
        } else {
            1.0
        }
    } else {
        1.0
    };
    viewport.clip = clip(new_clip.0, new_clip.1);
    viewport.model_to_paper = fit_transform_scaled(min, max, new_clip.0, new_clip.1, scale);
}

impl Application {
    /// Append one projected side view to a sheet that already has `VIEW_TOP`
    /// and one to three `VIEW_<direction>` views.
    pub(crate) fn draw_view_more(
        &mut self,
        document_id: crate::DocumentId,
        layout_id: LayoutId,
        direction: &str,
        scale: f64,
        rotate_angle: Option<f64>,
        rotation: &Transform3,
    ) -> CadResult<CommandOutcome> {
        let drawing = self.drawing(document_id)?.clone();
        let layout = drawing.layout(layout_id).cloned().ok_or_else(|| {
            invalid(
                "drawing.no_sheet",
                format!("layout {} does not exist", layout_id.0),
            )
        })?;
        let side_layer_name = format!("VIEW_{direction}");
        if drawing
            .layers()
            .any(|layer| layer.name.eq_ignore_ascii_case(&side_layer_name))
        {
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
        if model_bounds(&drawing).is_none() {
            return Err(invalid(
                "drawing.empty_model",
                "DRAWVIEW needs drawable model geometry",
            ));
        }
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(&drawing, layout_id);
        let clips = projected_view_clips(region, layout.viewports.len() + 1);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let layer = candidate.next_layer_id();
        let layer_row = LayerRow {
            layer: Layer {
                id: layer,
                name: side_layer_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let rotation_key = (document_id, layout_id, layer);
        self.drawing_view_rotations.remove(&rotation_key);
        let (source, stats) = view_source_entities_with_stats(&candidate);
        let mut copies: Vec<DbEntity> = Vec::new();
        for entity in &source {
            let Some(geometry) = project_geometry(&entity.geometry, rotation)? else {
                continue;
            };
            let id = candidate.allocate_entity_id();
            copies.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(id.0),
                    type_key: copy_type_key(&entity.object.type_key, &entity.geometry, &geometry),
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
        let (new_min, new_max) = bounds_of(&copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the projected copy has no drawable geometry",
            )
        })?;
        let (new_min, new_max, rotation_center) = match rotate_angle {
            None => (new_min, new_max, None),
            Some(degrees) => {
                let center_x = (new_min.x + new_max.x) * 0.5;
                let center_y = (new_min.y + new_max.y) * 0.5;
                let (sin, cos) = degrees.to_radians().sin_cos();
                let mut matrix = Transform3::identity().matrix;
                matrix[0][0] = cos;
                matrix[0][1] = -sin;
                matrix[0][3] = center_x - cos * center_x + sin * center_y;
                matrix[1][0] = sin;
                matrix[1][1] = cos;
                matrix[1][3] = center_y - sin * center_x - cos * center_y;
                let spin = Transform3 { matrix };
                for entity in &mut copies {
                    entity.geometry = cad_db::transform_geometry(&entity.geometry, &spin)?;
                }
                let (rotated_min, rotated_max) = bounds_of(&copies).ok_or_else(|| {
                    invalid(
                        "drawing.view_empty",
                        "the projected copy has no drawable geometry",
                    )
                })?;
                (rotated_min, rotated_max, Some((center_x, center_y)))
            }
        };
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
            viewport.layer_overrides.insert(layer, true);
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
        let cross = freeze_layers_in_other_layouts(&candidate, layout_id, &[layer]);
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
                &[(layer, Some(layer_row.clone()))],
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
                layer_patches: vec![layer_patch(layer, None, Some(layer_row))],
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
            "DRAWVIEW: added side view {side_layer_name} ({} copied rows); the copies do not \
             update with the model, and section/detail views are NOT IMPLEMENTED",
            copies.len()
        );
        if let Some(degrees) = rotate_angle {
            message.push_str(&format!(
                "; {side_layer_name} rotated {degrees} deg about its projected bounds centre"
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
