//! `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD`: one
//! projected orthographic/axonometric view on the drawing sheet (`STANDARD`
//! writes three).
//!
//! A paper viewport's stored transform is an axis-aligned paper→model map; the
//! representation layer explicitly refuses rotation/shear. A front/right view
//! therefore cannot be a rotated camera. This bounded command instead writes
//! **projected copies** of the model geometry onto a dedicated layer (rotating
//! model space about X or Y so the requested plane is the paper plane) and adds
//! a second paper viewport that shows only that layer. The original sheet
//! viewport freezes the new layer, so the two views do not overlap.
//!
//! The copies are ordinary model entities on a `VIEW_FRONT`/`VIEW_RIGHT` layer
//! and persist in the `.ymodel`; they do **not** update when the source model
//! changes (no associative drawing views). An exact `Body3d` is not copied as a
//! 3D body: `app_drawing_view_body` expands the deduplicated exact B-rep edges
//! (`Line`/`Circle`/`Arc`) into temporary model rows, which are then projected
//! like any other source curve (no hidden-line removal, no `Unsupported` edges,
//! no display-edge fallback for `Unavailable` bodies). The source scan only
//! takes top-model entities: model-space rows on the application-owned drawing-copy layers
//! (`VIEW_*`, `SECTION_*`, `DETAIL_*`, `DETAILMARK_*`, `CUTMARK_*`, ASCII
//! case-insensitive prefix) are excluded, so an earlier `DRAWVIEW`,
//! `SECTIONVIEW` or `DETAILVIEW` copy is never projected again into a new
//! view. Section/detail views and annotation editing remain explicit pending
//! rows.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_sheet::{layout_view_region, standard_view_clips, two_band_split};
use crate::app_drawing_view_body::{
    push_source_expansion_diagnostics, view_source_entities_with_stats,
};
use crate::app_drawing_view_curves::{copy_type_key, project_geometry};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, Transform3};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

/// Largest accepted `DRAWVIEW ... SCALE <factor>`.
pub(crate) const VIEW_SCALE_MAX: f64 = 1000.0;

/// A `DRAWVIEW` request: the direction token, the paper scale applied to the
/// view's fit (default `1.0`) and an optional in-paper rotation of the requested
/// projected copy in degrees (default none; `Some(0.0)` is the same as none).
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingViewInput {
    pub direction: String,
    /// Paper-per-model multiplier for the viewport (`(0, 1000]`).
    pub scale: f64,
    /// In-paper rotation of the requested projected copy, in degrees about the
    /// copy's own pre-rotation projected bounds centre. Any finite value is
    /// accepted; it only applies to a single projected view, not `STANDARD`.
    pub rotate: Option<f64>,
    /// Write visible + hidden lines for an orthographic projected view
    /// (`FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM`); refused for `STANDARD` and
    /// axonometric views. `ROTATE` may accompany it.
    pub hidden: bool,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Validate the requested view scale; `drawing.view_scale` names the refusal.
fn view_scale(scale: f64) -> CadResult<f64> {
    if !(scale.is_finite() && scale > 0.0 && scale <= VIEW_SCALE_MAX) {
        return Err(invalid(
            "drawing.view_scale",
            format!("the view scale must be finite, greater than 0 and at most 1000; got {scale}"),
        ));
    }
    Ok(scale)
}

/// The model→paper fit for one axis-aligned clip.
pub(crate) fn fit_transform(
    min: Point3,
    max: Point3,
    clip_min: (f64, f64),
    clip_max: (f64, f64),
) -> Transform3 {
    fit_transform_scaled(min, max, clip_min, clip_max, 1.0)
}

/// The fit for one clip with an explicit view scale: the paper-per-model scale
/// is multiplied by `scale`, so a `SCALE 2` view draws twice as large on paper
/// and the stored paper→model matrix diagonal is divided by `scale`. The view
/// stays centred on its clip. `scale == 1.0` is bit-identical to
/// [`fit_transform`].
pub(crate) fn fit_transform_scaled(
    min: Point3,
    max: Point3,
    clip_min: (f64, f64),
    clip_max: (f64, f64),
    scale: f64,
) -> Transform3 {
    let model_w = (max.x - min.x).max(1e-9);
    let model_h = (max.y - min.y).max(1e-9);
    let view_w = clip_max.0 - clip_min.0;
    let view_h = clip_max.1 - clip_min.1;
    let mut paper_per_model = (view_w / model_w).min(view_h / model_h) * 0.9;
    if scale != 1.0 {
        paper_per_model *= scale;
    }
    let model_per_paper = 1.0 / paper_per_model;
    let view_center = Point3 {
        x: (min.x + max.x) * 0.5,
        y: (min.y + max.y) * 0.5,
        z: 0.0,
    };
    let paper_center = Point3 {
        x: (clip_min.0 + clip_max.0) * 0.5,
        y: (clip_min.1 + clip_max.1) * 0.5,
        z: 0.0,
    };
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = model_per_paper;
    matrix[1][1] = model_per_paper;
    matrix[0][3] = view_center.x - paper_center.x * model_per_paper;
    matrix[1][3] = view_center.y - paper_center.y * model_per_paper;
    Transform3 { matrix }
}

pub(crate) fn clip(min: (f64, f64), max: (f64, f64)) -> Vec<Point3> {
    vec![
        Point3 {
            x: min.0,
            y: min.1,
            z: 0.0,
        },
        Point3 {
            x: max.0,
            y: min.1,
            z: 0.0,
        },
        Point3 {
            x: max.0,
            y: max.1,
            z: 0.0,
        },
        Point3 {
            x: min.0,
            y: max.1,
            z: 0.0,
        },
    ]
}

/// Freeze `layers` in every viewport of every **other** layout, so a copy layer
/// created for one sheet never leaks into a second sheet's views.
pub(crate) fn freeze_layers_in_other_layouts(
    drawing: &DrawingDatabase,
    keep: LayoutId,
    layers: &[LayerId],
) -> Vec<(LayoutId, LayoutRow, LayoutRow)> {
    let mut changed = Vec::new();
    for layout in drawing.layouts() {
        if layout.id == keep {
            continue;
        }
        let mut after = layout.clone();
        let mut touched = false;
        for viewport in &mut after.viewports {
            for layer in layers {
                if viewport.layer_overrides.insert(*layer, true).is_none() {
                    touched = true;
                }
            }
        }
        if touched {
            let plot = drawing.plot_settings(layout.id).cloned();
            changed.push((
                layout.id,
                LayoutRow {
                    layout: layout.clone(),
                    plot: plot.clone(),
                },
                LayoutRow {
                    layout: after,
                    plot,
                },
            ));
        }
    }
    changed
}

/// Drop the model depth so the copy is a true paper-plane projection.
pub(crate) fn flatten(mut geometry: SemanticGeometry) -> SemanticGeometry {
    match &mut geometry {
        SemanticGeometry::Line { start, end } => {
            start.z = 0.0;
            end.z = 0.0;
        }
        SemanticGeometry::Polyline { points, .. } => {
            for point in points {
                point.z = 0.0;
            }
        }
        SemanticGeometry::Ellipse {
            center, major_axis, ..
        } => {
            center.z = 0.0;
            major_axis.z = 0.0;
        }
        SemanticGeometry::Spline { control_points, .. } => {
            for point in control_points {
                point.z = 0.0;
            }
        }
        SemanticGeometry::Point(point) => point.z = 0.0,
        _ => {}
    }
    geometry
}

/// The paper-plane bounds of `entities` (called on the projected copies).
/// A SPLINE uses its flattened control polygon as a conservative axis-aligned
/// box (the control hull contains the curve; this is not the exact curve AABB).
pub(crate) fn bounds_of(entities: &[DbEntity]) -> Option<(Point3, Point3)> {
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
    for entity in entities {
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
                major_axis,
                ratio,
                ..
            } => {
                // Paper-plane ellipse: the minor vector is `ratio * J(major)`
                // (normal +Z), so the axis-aligned support is the two
                // component-wise roots of the semi-axis squares.
                let ratio = ratio.abs();
                let half_x = major_axis.x.hypot(major_axis.y * ratio);
                let half_y = major_axis.y.hypot(major_axis.x * ratio);
                include(center.x - half_x, center.y - half_y);
                include(center.x + half_x, center.y + half_y);
            }
            SemanticGeometry::Spline { control_points, .. } => {
                // Conservative control-hull box (the flattened control points
                // are the projected copy's polygon).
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
                return Err(crate::app_drawing_view_hlr::hidden_orthographic_only());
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
