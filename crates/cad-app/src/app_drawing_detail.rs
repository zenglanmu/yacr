//! `DETAILVIEW`: one circular detail view of the top-model geometry.
//!
//! `DETAILVIEW cx cy r` copies every model LINE/POLYLINE/POINT that falls inside
//! the model-XY circle, clips it to the disc, and draws the clipped paper copies
//! on a `DETAIL_<id>` layer with a circle border, a second/third paper viewport
//! and a `DETAIL A` sheet label. The copies persist and undo like any drawing
//! geometry (no associative update).
//!
//! The parent view gets the static detail marker on a separate
//! `DETAILMARK_<n>` layer: the boundary CIRCLE at the model center and one
//! paper `A` label just outside the 45° point on its rim. The marker is plain
//! geometry and never moves with the model.
//!
//! Explicit boundaries: non-circular (spline/rectangular) boundaries,
//! associative updates, and detail views taken from a projected side/section
//! view are not implemented.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_sheet::{detail_band_split, layout_view_region, two_band_split};
use crate::app_drawing_view::{clip, fit_transform};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

/// Draw-order of the parent-view detail boundary CIRCLE (model space). The
/// detail copies own `8000 + index` (unbounded), so this marker sits above the
/// old `9500` label default instead of inside that range.
const DETAILMARK_ORDER: i64 = 9600;
/// Draw-order of the parent-view `A` paper label.
const DETAILMARK_LABEL_ORDER: i64 = 9610;
/// Paper offset of the `A` label outside the 45° point on the rim (mm).
const DETAILMARK_LABEL_OFFSET: f64 = 2.0;

/// A circular detail boundary in model XY (`cx cy r`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetailViewInput {
    pub center: [f64; 2],
    pub radius: f64,
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn line(id: EntityId, layer: LayerId, a: (f64, f64), b: (f64, f64), order: i64) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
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

fn circle(id: EntityId, layer: LayerId, center: (f64, f64), radius: f64) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: center.0,
                y: center.1,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: 9000,
    }
}

pub(crate) fn label(id: EntityId, layout: LayoutId, position: (f64, f64), value: &str) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Text {
            text: value.to_string(),
            position: Point3 {
                x: position.0,
                y: position.1,
                z: 0.0,
            },
            style: StyleId(0),
            height: 4.0,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Bottom,
            wrap_width: None,
            width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: 9500,
    }
}

/// The parameter interval of `a + t(b - a)` inside the disc, `0..=1` clipped.
fn clip_to_disc(
    a: (f64, f64),
    b: (f64, f64),
    center: (f64, f64),
    radius: f64,
) -> Option<(f64, f64)> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let fx = a.0 - center.0;
    let fy = a.1 - center.1;
    let aa = dx * dx + dy * dy;
    if aa <= 1e-18 {
        return ((fx * fx + fy * fy) <= radius * radius).then_some((0.0, 1.0));
    }
    let bb = 2.0 * (fx * dx + fy * dy);
    let cc = fx * fx + fy * fy - radius * radius;
    let disc = bb * bb - 4.0 * aa * cc;
    if disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let t0 = (-bb - root) / (2.0 * aa);
    let t1 = (-bb + root) / (2.0 * aa);
    let lo = t0.max(0.0);
    let hi = t1.min(1.0);
    (hi - lo > 1e-9).then_some((lo, hi))
}

pub(crate) fn point_at(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// Flatten one model geometry to paper XY and clip it to the detail disc.
fn clipped(
    geometry: &SemanticGeometry,
    center: (f64, f64),
    radius: f64,
) -> Vec<((f64, f64), (f64, f64))> {
    let mut segments = Vec::new();
    match geometry {
        SemanticGeometry::Line { start, end } => {
            let a = (start.x, start.y);
            let b = (end.x, end.y);
            if let Some((lo, hi)) = clip_to_disc(a, b, center, radius) {
                if hi - lo > 1e-9 {
                    segments.push((point_at(a, b, lo), point_at(a, b, hi)));
                }
            }
        }
        SemanticGeometry::Polyline { points, .. } => {
            for pair in points.windows(2) {
                let a = (pair[0].x, pair[0].y);
                let b = (pair[1].x, pair[1].y);
                if let Some((lo, hi)) = clip_to_disc(a, b, center, radius) {
                    if hi - lo > 1e-9 {
                        segments.push((point_at(a, b, lo), point_at(a, b, hi)));
                    }
                }
            }
        }
        _ => {}
    }
    segments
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
            _ => {}
        }
    }
    grew.then_some((min, max))
}

/// The layers one viewport shows (its `layer_overrides` freeze everything else).
fn own_layers(drawing: &DrawingDatabase, viewport: &PaperViewport) -> Vec<LayerId> {
    drawing
        .layers()
        .filter(|layer| !viewport.layer_overrides.contains_key(&layer.id))
        .map(|layer| layer.id)
        .collect()
}

impl Application {
    /// `DETAILVIEW cx cy r`: one circular detail of the top model geometry.
    pub(crate) fn detail_view(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::DetailView(input) => *input,
            _ => {
                return Err(invalid(
                    "drawing.detail_payload",
                    "DETAILVIEW takes a DetailView { center, radius } payload",
                ))
            }
        };
        let SpaceId::Paper(layout_id) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DETAILVIEW adds a view to the active paper sheet; switch to a sheet first",
            ));
        };
        let [cx, cy] = input.center;
        if !(cx.is_finite() && cy.is_finite()) {
            return Err(invalid(
                "drawing.detail_center",
                "DETAILVIEW needs finite model coordinates",
            ));
        }
        if !(input.radius.is_finite() && input.radius > 0.0 && input.radius <= 10_000.0) {
            return Err(invalid(
                "drawing.detail_radius",
                "DETAILVIEW needs a positive radius of at most 10000 model units",
            ));
        }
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
                "DETAILVIEW needs an existing sheet view; run MAKEDRAWING first",
            ));
        }
        if layout.viewports.len() >= 3 {
            return Err(invalid(
                "drawing.detail_limit",
                "this sheet already has three views; one detail view is the limit",
            ));
        }
        let source: Vec<DbEntity> = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .cloned()
            .collect();
        let mut copies: Vec<((f64, f64), (f64, f64))> = Vec::new();
        for entity in &source {
            copies.extend(clipped(&entity.geometry, (cx, cy), input.radius));
        }
        if copies.is_empty() {
            return Err(invalid(
                "drawing.detail_empty",
                "the detail circle contains no model LINE/POLYLINE geometry",
            ));
        }
        let Some((model_min, model_max)) = crate::app_drawing_sheet::model_bounds(&drawing) else {
            return Err(invalid(
                "drawing.empty_model",
                "DETAILVIEW needs drawable model geometry",
            ));
        };
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(&drawing, layout_id);
        let ((min_x, min_y), (max_x, max_y)) = region;
        let (left_max, right_min) = two_band_split(region);
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let detail_layer = candidate.next_layer_id();
        let layer_name = format!("DETAIL_{}", detail_layer.0);
        let layer_row = LayerRow {
            layer: Layer {
                id: detail_layer,
                name: layer_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let mark_layer = LayerId(detail_layer.0 + 1);
        let mark_name = format!("DETAILMARK_{}", mark_layer.0);
        let mark_row = LayerRow {
            layer: Layer {
                id: mark_layer,
                name: mark_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let mut entities: Vec<DbEntity> = copies
            .iter()
            .map(|(a, b)| {
                let id = candidate.allocate_entity_id();
                line(id, detail_layer, *a, *b, 0)
            })
            .collect();
        let circle_id = candidate.allocate_entity_id();
        entities.push(circle(circle_id, detail_layer, (cx, cy), input.radius));
        let label_id = candidate.allocate_entity_id();
        let label_pos = (left_max + 14.0, min_y - 8.0);
        entities.push(label(label_id, layout_id, label_pos, "DETAIL A"));
        for (index, entity) in entities.iter_mut().enumerate() {
            entity.draw_order = 8000 + index as i64;
        }
        let detail_rows = entities.len();
        let mut viewports = layout.viewports.clone();
        viewports[0].clip = clip((min_x, min_y), (left_max, max_y));
        viewports[0].model_to_paper =
            fit_transform(model_min, model_max, (min_x, min_y), (left_max, max_y));
        viewports[0].layer_overrides.insert(detail_layer, true);
        let (detail_min, detail_max) = if viewports.len() == 1 {
            ((right_min, min_y), (max_x, max_y))
        } else {
            // The existing second view keeps the right-top band; the detail takes
            // the right-bottom band, so both stay legible.
            let (second_bottom, second_top) = detail_band_split(region);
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
            if let Some((min, max)) = bounds_of(&second_entities) {
                viewports[1].clip = clip((right_min, second_top), (max_x, max_y));
                viewports[1].model_to_paper = fit_transform(
                    min,
                    max,
                    (right_min, second_top),
                    (max_x, max_y),
                );
            }
            viewports[1].layer_overrides.insert(detail_layer, true);
            ((right_min, min_y), (max_x, second_bottom))
        };
        // The parent viewport keeps `mark_layer` visible (no override); every
        // existing non-parent viewport freezes it.
        for viewport in viewports.iter_mut().skip(1) {
            viewport.layer_overrides.insert(mark_layer, true);
        }
        // Parent-view detail marker: boundary CIRCLE at the model center and one
        // paper `A` label just outside the 45° point on its rim, projected
        // through the parent viewport's recomputed transform.
        let mut mark_circle = circle(
            candidate.allocate_entity_id(),
            mark_layer,
            (cx, cy),
            input.radius,
        );
        mark_circle.draw_order = DETAILMARK_ORDER;
        entities.push(mark_circle);
        if let Some(transform) = viewports[0].model_to_paper.inverse() {
            let diagonal = std::f64::consts::FRAC_1_SQRT_2;
            let mapped = transform.apply_point(Point3 {
                x: cx + input.radius * diagonal,
                y: cy + input.radius * diagonal,
                z: 0.0,
            });
            let position = (
                mapped.x + DETAILMARK_LABEL_OFFSET * diagonal,
                mapped.y + DETAILMARK_LABEL_OFFSET * diagonal,
            );
            let id = candidate.allocate_entity_id();
            let mut text = label(id, layout_id, position, "A");
            text.layer = mark_layer;
            text.draw_order = DETAILMARK_LABEL_ORDER;
            entities.push(text);
        }
        let mut detail_overrides = std::collections::BTreeMap::new();
        for layer in candidate.layers() {
            detail_overrides.insert(layer.id, true);
        }
        // `mark_layer` is not installed in `candidate` yet, so the new detail
        // viewport freezes it explicitly: a detail view never shows its parent
        // marker (or any earlier marker layer).
        detail_overrides.insert(mark_layer, true);
        viewports.push(PaperViewport {
            clip: clip(detail_min, detail_max),
            model_to_paper: fit_transform(
                Point3 {
                    x: cx - input.radius,
                    y: cy - input.radius,
                    z: 0.0,
                },
                Point3 {
                    x: cx + input.radius,
                    y: cy + input.radius,
                    z: 0.0,
                },
                detail_min,
                detail_max,
            ),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: detail_overrides,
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
            &[detail_layer, mark_layer],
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
                "detailview",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (detail_layer, Some(layer_row.clone())),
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
                label: "detailview".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(detail_layer, None, Some(layer_row)),
                    layer_patch(mark_layer, None, Some(mark_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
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
                code: "drawing.detail_created".into(),
                message: format!(
                    "DETAILVIEW: added a {layer_name} detail view ({detail_rows} rows) from the \
                     top model projected into the circle and a {mark_name} parent detail marker \
                     ({} rows: boundary circle and A label); non-circular boundaries, side-view \
                     details and associative updates are NOT IMPLEMENTED",
                    entities.len() - detail_rows
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
