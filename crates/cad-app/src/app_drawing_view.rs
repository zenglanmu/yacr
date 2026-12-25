//! `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM`: one projected orthographic view on
//! the drawing sheet.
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
//! changes (no associative drawing views). Section/detail views and annotation
//! editing remain explicit pending rows.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, Transform3};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

const VIEW_MIN: (f64, f64) = (30.0, 60.0);
const VIEW_MID: f64 = 150.0;
const VIEW_MAX: (f64, f64) = (277.0, 190.0);
/// Largest accepted `DRAWVIEW ... SCALE <factor>`.
pub(crate) const VIEW_SCALE_MAX: f64 = 1000.0;

/// A `DRAWVIEW` request: the direction token plus the paper scale applied to the
/// view's fit (default `1.0`).
#[derive(Debug, Clone, PartialEq)]
pub struct DrawingViewInput {
    pub direction: String,
    /// Paper-per-model multiplier for the viewport (`(0, 1000]`).
    pub scale: f64,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Validate the requested view scale; `drawing.view_scale` names the refusal.
fn view_scale(scale: f64) -> CadResult<f64> {
    if !(scale.is_finite() && scale > 0.0 && scale <= VIEW_SCALE_MAX) {
        return Err(invalid(
            "drawing.view_scale",
            format!(
                "the view scale must be finite, greater than 0 and at most 1000; got {scale}"
            ),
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

/// Rotate model space so the requested plane becomes paper XY.
fn projection_rotation(direction: &str) -> Option<Transform3> {
    let mut m = Transform3::identity().matrix;
    match direction {
        // Front: paper x = model x, paper y = model z.
        "FRONT" => {
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][1] = -1.0;
            m[2][2] = 0.0;
        }
        // Right: paper x = model y, paper y = model z.
        "RIGHT" => {
            m[0][0] = 0.0;
            m[0][1] = 1.0;
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][0] = -1.0;
            m[2][2] = 0.0;
        }
        // Left: paper x = -model y, paper y = model z.
        "LEFT" => {
            m[0][0] = 0.0;
            m[0][1] = -1.0;
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][0] = -1.0;
            m[2][2] = 0.0;
        }
        // Back: paper x = -model x, paper y = model z.
        "BACK" => {
            m[0][0] = -1.0;
            m[1][1] = 0.0;
            m[1][2] = 1.0;
            m[2][1] = 1.0;
            m[2][2] = 0.0;
        }
        // Bottom: paper x = model x, paper y = -model y (seen from -Z).
        "BOTTOM" => {
            m[1][1] = -1.0;
            m[2][2] = -1.0;
        }
        _ => return None,
    }
    Some(Transform3 { matrix: m })
}

fn copyable(geometry: &SemanticGeometry) -> bool {
    // Only geometry that projects back to flat paper XY is copied. Circles/arcs
    // would need an ellipse synthesis and bodies a display-only silhouette; both
    // stay explicit boundaries (`drawing.view_empty`/pending) rather than being
    // drawn as their 3D depth.
    matches!(
        geometry,
        SemanticGeometry::Line { .. }
            | SemanticGeometry::Polyline { .. }
            | SemanticGeometry::Point(_)
    )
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
        SemanticGeometry::Point(point) => point.z = 0.0,
        _ => {}
    }
    geometry
}

fn bounds_of(entities: &[DbEntity]) -> Option<(Point3, Point3)> {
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
    /// `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD [SCALE <factor>]`: add
    /// one projected viewport and its layer copies.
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
        let (direction, scale) = match &command.payload {
            CommandPayload::DrawingView(input) => (
                input.direction.to_ascii_uppercase(),
                view_scale(input.scale)?,
            ),
            _ => {
                return Err(invalid(
                    "drawing.view_payload",
                    "DRAWVIEW takes a DrawingViewInput payload",
                ))
            }
        };
        if direction == "STANDARD" {
            return self.draw_standard_views(session, command, scale);
        }
        let Some(rotation) = projection_rotation(&direction) else {
            return Err(CadError::Unsupported(format!(
                "drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM \
                 and STANDARD; got {direction}"
            )));
        };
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
        let source: Vec<DbEntity> = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model && copyable(&entity.geometry))
            .cloned()
            .collect();
        let mut copies: Vec<DbEntity> = Vec::new();
        for (layer, rotation) in [(top_layer, Transform3::identity()), (front_layer, rotation)] {
            for entity in &source {
                let geometry = flatten(cad_db::transform_geometry(&entity.geometry, &rotation)?);
                if let SemanticGeometry::Line { start, end } = &geometry {
                    let length = (end.x - start.x)
                        .hypot(end.y - start.y)
                        .hypot(end.z - start.z);
                    if length <= 1e-12 {
                        // A depth edge is edge-on in the projected direction.
                        continue;
                    }
                }
                let id = candidate.allocate_entity_id();
                copies.push(DbEntity {
                    object: cad_db::DbObject {
                        id: ObjectId(id.0),
                        type_key: entity.object.type_key.clone(),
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
        viewports[0].clip = clip(VIEW_MIN, (VIEW_MID, VIEW_MAX.1));
        viewports[0].model_to_paper =
            fit_transform(top_min, top_max, VIEW_MIN, (VIEW_MID, VIEW_MAX.1));
        viewports[0].layer_overrides = top_overrides;
        viewports.push(PaperViewport {
            clip: clip((VIEW_MID + 10.0, VIEW_MIN.1), VIEW_MAX),
            model_to_paper: fit_transform_scaled(
                front_min,
                front_max,
                (VIEW_MID + 10.0, VIEW_MIN.1),
                VIEW_MAX,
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
        Ok(CommandOutcome {
            objects: copies.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.view_created".into(),
                message: format!(
                    "DRAWVIEW: added top/front views on layers {top_layer_name}/{front_layer_name} \
                     ({} copied rows); the copies do not update with the model, and section/\
                     detail views are NOT IMPLEMENTED",
                    copies.len()
                ),
            }],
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
        let source: Vec<DbEntity> = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model && copyable(&entity.geometry))
            .cloned()
            .collect();
        let mut copies: Vec<DbEntity> = Vec::new();
        for (layer, direction) in [
            (top_layer, "TOP"),
            (front_layer, "FRONT"),
            (right_layer, "RIGHT"),
        ] {
            let rotation = if direction == "TOP" {
                Transform3::identity()
            } else {
                projection_rotation(direction)
                    .expect("STANDARD only asks for the FRONT/RIGHT rotations")
            };
            for entity in &source {
                let geometry = flatten(cad_db::transform_geometry(&entity.geometry, &rotation)?);
                if let SemanticGeometry::Line { start, end } = &geometry {
                    let length = (end.x - start.x)
                        .hypot(end.y - start.y)
                        .hypot(end.z - start.z);
                    if length <= 1e-12 {
                        continue;
                    }
                }
                let id = candidate.allocate_entity_id();
                copies.push(DbEntity {
                    object: cad_db::DbObject {
                        id: ObjectId(id.0),
                        type_key: entity.object.type_key.clone(),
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
        const TOP_CLIP: ((f64, f64), (f64, f64)) = ((30.0, 118.0), (150.0, 190.0));
        const FRONT_CLIP: ((f64, f64), (f64, f64)) = ((30.0, 60.0), (150.0, 110.0));
        const RIGHT_CLIP: ((f64, f64), (f64, f64)) = ((160.0, 60.0), (277.0, 190.0));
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
        viewports[0].clip = clip(TOP_CLIP.0, TOP_CLIP.1);
        viewports[0].model_to_paper =
            fit_transform_scaled(top_min, top_max, TOP_CLIP.0, TOP_CLIP.1, scale);
        viewports[0].layer_overrides = overrides(top_layer, [front_layer, right_layer]);
        viewports.push(PaperViewport {
            clip: clip(FRONT_CLIP.0, FRONT_CLIP.1),
            model_to_paper: fit_transform_scaled(
                front_min,
                front_max,
                FRONT_CLIP.0,
                FRONT_CLIP.1,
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
            clip: clip(RIGHT_CLIP.0, RIGHT_CLIP.1),
            model_to_paper: fit_transform_scaled(
                right_min,
                right_max,
                RIGHT_CLIP.0,
                RIGHT_CLIP.1,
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
        Ok(CommandOutcome {
            objects: copies.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.view_created".into(),
                message: format!(
                    "DRAWVIEW STANDARD: added top/front/right views on layers \
                     VIEW_TOP/VIEW_FRONT/VIEW_RIGHT ({} copied rows); the copies do not \
                     update with the model",
                    copies.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
