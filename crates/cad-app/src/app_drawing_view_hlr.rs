//! Hidden-line removal for `DRAWVIEW <direction> ... HIDDEN`.
//!
//! This is an explicit partial capability: the five orthographic projected
//! directions (`FRONT`, `RIGHT`, `LEFT`, `BACK`, `BOTTOM`) and the three
//! axonometric directions (`ISO`, `DIMETRIC`, `TRIMETRIC`) accept `HIDDEN`,
//! the source is the stored display tessellation (the same geometry `MAKE2D`
//! classifies), and the result is two static copy layers:
//!
//! * `VIEW_<direction>` carries the visible runs;
//! * `VIEW_HIDDEN_<direction>` carries the occluded runs.
//!
//! Both layers are model-space LINE rows flattened to paper `z = 0`, in the
//! paper coordinates of `ViewAxes::from_direction` (axis-aligned views) or
//! `ViewAxes::from_view_rotation` (axonometric views; the `u`/`v`/depth rows of
//! `projection_rotation`, identical to the `DRAWVIEW` rotation's paper axes).
//! No display mesh fallback or exact B-rep
//! sampling is invented: the collection uses only top-model entities outside
//! the drawing-copy layers, exactly like the other projected-view sources.
//!
//! The command stays synchronous on purpose (the existing `DRAWVIEW` path has
//! no job/progress channel), so the HLR work is bounded by explicit fixed
//! budgets: candidate edges, occlusion triangles, edge x triangle pairs and
//! output segments. Any over-budget input is refused by name
//! (`drawing.view_hlr_budget`) before a layer, viewport or entity is written.
//! The hidden layer always references a `DASHED` linetype row. An existing row
//! whose name matches ASCII case-insensitively is reused unchanged (its actual
//! spelling is stored on the layer); otherwise a deterministic `DASHED` row
//! (dash 0.5, gap 0.25 drawing units) is created in the same transaction and
//! undo step as the hidden view. A plain `DRAWVIEW` never creates a linetype
//! row.
//!
//! `HIDDEN` is not associative. An optional `ROTATE <deg>` spins both the
//! visible and hidden copies about their combined pre-rotation bounds centre
//! and re-fits the view; the first `DRAWVIEW` still writes `VIEW_TOP` through
//! the historical exact projection path (including its body-expansion
//! diagnostics).

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_detail_curves::is_model_source_layer;
use crate::app_drawing_sheet::{
    layout_view_region, model_bounds, projected_view_clips, two_band_split,
};
use crate::app_drawing_view::{
    bounds_of, clip, fit_transform, fit_transform_scaled, freeze_layers_in_other_layouts,
};
use crate::app_drawing_view_body::{
    push_source_expansion_diagnostics, view_source_entities_with_stats, SourceExpansionStats,
};
use crate::app_drawing_view_curves::{copy_type_key, project_geometry};
use crate::app_drawing_view_hlr_rotation::rotate_hidden_copies;
use crate::app_drawing_view_more::{
    is_projected_view_layout, projected_view_layer_ids, refit_existing_viewport,
};
use crate::app_make2d::geom::{self, ViewAxes};
use crate::app_make2d::hlr;
use crate::*;

use cad_db::{
    DbEntity, DbObject, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow,
    PaperViewport,
};
use cad_domain::{
    CadError, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    Transform3,
};
use cad_history::{
    drawing_patch, layer_patch, layout_patch, linetype_patch, DrawingPatch, DrawingUndoRecord,
};

/// Maximum candidate edge segments fed to one synchronous HLR pass.
pub(crate) const MAX_HIDDEN_EDGES: usize = 2_000;
/// Maximum occlusion triangles fed to one synchronous HLR pass.
pub(crate) const MAX_HIDDEN_TRIANGLES: usize = 4_000;
/// Maximum `edges * triangles` pair count for one synchronous HLR pass.
pub(crate) const MAX_HIDDEN_PAIRS: usize = 1_000_000;
/// Maximum visible + hidden output LINE segments written by one request.
pub(crate) const MAX_HIDDEN_SEGMENTS: usize = 5_000;
/// Maximum total viewports (the top view plus four projected side views).
const MAX_VIEWPORTS: usize = 5;
/// The projected directions that accept `HIDDEN`: five orthographic views and
/// three axonometric views.
const HIDDEN_DIRECTIONS: [&str; 8] = [
    "FRONT",
    "RIGHT",
    "LEFT",
    "BACK",
    "BOTTOM",
    "ISO",
    "DIMETRIC",
    "TRIMETRIC",
];

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Whether `direction` is one of the eight projected `DRAWVIEW` directions
/// that accept `HIDDEN`.
pub(crate) fn is_hidden_direction(direction: &str) -> bool {
    HIDDEN_DIRECTIONS.contains(&direction)
}

/// The stable refusal for `HIDDEN` on `STANDARD` (three-view layout).
pub(crate) fn hidden_standard_refusal() -> CadError {
    invalid(
        "drawing.view_hidden",
        "hidden lines apply to projected views (FRONT, RIGHT, LEFT, BACK, BOTTOM, ISO, DIMETRIC, \
         TRIMETRIC) only",
    )
}

/// Validate a `DRAWVIEW ... HIDDEN` argument combination that the host owns.
/// Returns `None` when `hidden` is false, for an unknown direction (so the
/// historical `drawing.view_unsupported` refusal still wins) and for every
/// projected direction. `STANDARD` keeps `drawing.view_hidden`.
pub(crate) fn hidden_argument_error(hidden: bool, direction: &str) -> Option<CadError> {
    if !hidden {
        return None;
    }
    (direction == "STANDARD").then(hidden_standard_refusal)
}

struct HiddenLines {
    visible: Vec<SemanticGeometry>,
    hidden: Vec<SemanticGeometry>,
}

fn scene_extent(scene: &geom::Scene) -> Option<f64> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut include = |point: Point3| {
        if point.x.is_finite() && point.y.is_finite() && point.z.is_finite() {
            min[0] = min[0].min(point.x);
            min[1] = min[1].min(point.y);
            min[2] = min[2].min(point.z);
            max[0] = max[0].max(point.x);
            max[1] = max[1].max(point.y);
            max[2] = max[2].max(point.z);
        }
    };
    for triangle in &scene.triangles {
        include(triangle[0]);
        include(triangle[1]);
        include(triangle[2]);
    }
    for (a, b) in &scene.edges {
        include(*a);
        include(*b);
    }
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let dz = max[2] - min[2];
    let extent = dx.hypot(dy).hypot(dz);
    (extent.is_finite() && extent > 0.0).then_some(extent)
}

fn budget_error(edges: usize, triangles: usize) -> CadError {
    invalid(
        "drawing.view_hlr_budget",
        format!(
            "hidden-line removal budget exceeded: {edges} edge segments x {triangles} triangles \
             (limits: {MAX_HIDDEN_EDGES} edges, {MAX_HIDDEN_TRIANGLES} triangles, \
             {MAX_HIDDEN_PAIRS} edge-triangle pairs)"
        ),
    )
}

fn segments_budget_error(visible: usize, hidden: usize) -> CadError {
    invalid(
        "drawing.view_hlr_budget",
        format!(
            "hidden-line output budget exceeded: {visible} visible + {hidden} hidden segments \
             (limit: {MAX_HIDDEN_SEGMENTS} segments); the view was not written"
        ),
    )
}

fn lines_from_runs(runs: &[Vec<[f64; 2]>]) -> Vec<SemanticGeometry> {
    let mut segments: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for run in runs {
        for pair in run.windows(2) {
            let (mut a, mut b) = (pair[0], pair[1]);
            if !a[0].is_finite() || !a[1].is_finite() || !b[0].is_finite() || !b[1].is_finite() {
                continue;
            }
            if (b[0] - a[0]).hypot(b[1] - a[1]) <= 1.0e-12 {
                continue;
            }
            if (b[0], b[1]) < (a[0], a[1]) {
                std::mem::swap(&mut a, &mut b);
            }
            segments.push((a, b));
        }
    }
    segments.sort_by(|left, right| {
        left.0[0]
            .total_cmp(&right.0[0])
            .then_with(|| left.0[1].total_cmp(&right.0[1]))
            .then_with(|| left.1[0].total_cmp(&right.1[0]))
            .then_with(|| left.1[1].total_cmp(&right.1[1]))
    });
    segments
        .into_iter()
        .map(|(a, b)| SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: 0.0,
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: 0.0,
            },
        })
        .collect()
}

fn generate_hidden_lines(drawing: &DrawingDatabase, direction: &str) -> CadResult<HiddenLines> {
    let Some(axes) = hidden_axes(direction) else {
        return Err(invalid(
            "drawing.view_unsupported",
            format!("hidden lines are not available for {direction}"),
        ));
    };
    let scene = geom::collect_filtered(
        drawing,
        &axes,
        |entity| is_model_source_layer(drawing, entity.layer),
        &mut |_, _| {},
        &|| false,
    )
    .ok_or(CadError::Cancelled)?;
    if scene.edges.is_empty() && scene.triangles.is_empty() {
        return Err(invalid(
            "drawing.view_empty",
            "the hidden-line view has no drawable geometry",
        ));
    }
    if scene.edges.len() > MAX_HIDDEN_EDGES
        || scene.triangles.len() > MAX_HIDDEN_TRIANGLES
        || scene.edges.len().saturating_mul(scene.triangles.len()) > MAX_HIDDEN_PAIRS
    {
        return Err(budget_error(scene.edges.len(), scene.triangles.len()));
    }
    let Some(extent) = scene_extent(&scene) else {
        return Err(invalid(
            "drawing.view_empty",
            "the hidden-line view has no finite drawable geometry",
        ));
    };
    let Some(output) = hlr::classify(
        &scene.edges,
        &axes,
        &scene.triangles,
        extent,
        true,
        &mut |_, _| {},
        &|| false,
    ) else {
        return Err(CadError::Cancelled);
    };
    if output.visible.len().saturating_add(output.hidden.len()) > MAX_HIDDEN_SEGMENTS {
        return Err(segments_budget_error(
            output.visible.len(),
            output.hidden.len(),
        ));
    }
    let visible = lines_from_runs(&output.visible);
    let hidden = lines_from_runs(&output.hidden);
    if visible.len().saturating_add(hidden.len()) > MAX_HIDDEN_SEGMENTS {
        return Err(segments_budget_error(visible.len(), hidden.len()));
    }
    if visible.is_empty() && hidden.is_empty() {
        return Err(invalid(
            "drawing.view_empty",
            "the hidden-line view has no drawable geometry",
        ));
    }
    Ok(HiddenLines { visible, hidden })
}

/// The HLR frame for one accepted `HIDDEN` direction. The six axis-aligned
/// views keep `from_direction`; the axonometric views take the `u`/`v`/depth
/// rows of the same `projection_rotation` the plain `DRAWVIEW` path uses.
fn hidden_axes(direction: &str) -> Option<ViewAxes> {
    if !is_hidden_direction(direction) {
        return None;
    }
    ViewAxes::from_direction(direction).or_else(|| ViewAxes::from_view_rotation(direction))
}

fn layer_row(id: LayerId, name: String, attributes: LayerAttributes) -> LayerRow {
    LayerRow {
        layer: Layer {
            id,
            name,
            visible: true,
        },
        attributes,
    }
}

/// The deterministic `DASHED` linetype this build creates when a drawing has
/// no matching row: the standard AutoCAD dashed pattern (0.5 dash, 0.25 gap),
/// stored in drawing units; `LinetypePattern::from_elements` computes the
/// 0.75 cycle.
const HIDDEN_DASHED_NAME: &str = "DASHED";
const HIDDEN_DASHED_ELEMENTS: [f64; 2] = [0.5, -0.25];

/// The `DASHED` linetype a hidden view references: the existing row's actual
/// name when one resolves ASCII case-insensitively (its pattern and spelling
/// are never touched), otherwise a new deterministic row installed with the
/// rest of the HIDDEN write in the same transaction.
struct HiddenDashedLinetype {
    /// The row name stored on the hidden layer (existing spelling or `DASHED`).
    name: String,
    /// The new row, when the drawing had no resolvable `DASHED` row.
    row: Option<cad_db::LineType>,
}

fn hidden_dashed_linetype(candidate: &mut DrawingDatabase) -> HiddenDashedLinetype {
    if let Some(existing) = candidate
        .linetypes()
        .find(|linetype| linetype.name.eq_ignore_ascii_case(HIDDEN_DASHED_NAME))
    {
        return HiddenDashedLinetype {
            name: existing.name.clone(),
            row: None,
        };
    }
    let id = candidate.allocate_linetype_id();
    let row = cad_db::LineType {
        id,
        name: HIDDEN_DASHED_NAME.to_string(),
        pattern: cad_domain::LinetypePattern::from_elements(HIDDEN_DASHED_ELEMENTS.iter().copied()),
        complex: false,
    };
    HiddenDashedLinetype {
        name: row.name.clone(),
        row: Some(row),
    }
}

/// The hidden layer always references the resolved/created `DASHED` row.
fn hidden_layer_attributes(linetype: &str) -> LayerAttributes {
    let mut attributes = LayerAttributes::default();
    attributes.linetype = linetype.to_string();
    attributes
}

fn view_line_entity(
    id: EntityId,
    layer: LayerId,
    geometry: SemanticGeometry,
    draw_order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order,
    }
}

fn side_entities(
    candidate: &mut DrawingDatabase,
    visible_layer: LayerId,
    hidden_layer: LayerId,
    lines: &HiddenLines,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    for (index, geometry) in lines.visible.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        entities.push(view_line_entity(
            id,
            visible_layer,
            geometry.clone(),
            1000 + index as i64,
        ));
    }
    for (index, geometry) in lines.hidden.iter().enumerate() {
        let id = candidate.allocate_entity_id();
        entities.push(view_line_entity(
            id,
            hidden_layer,
            geometry.clone(),
            900 + index as i64,
        ));
    }
    entities
}

fn top_copy_entities(
    candidate: &mut DrawingDatabase,
    top_layer: LayerId,
) -> CadResult<(Vec<DbEntity>, SourceExpansionStats)> {
    let (source, stats) = view_source_entities_with_stats(candidate);
    let identity = Transform3::identity();
    let mut copies = Vec::new();
    for entity in &source {
        let Some(geometry) = project_geometry(&entity.geometry, &identity)? else {
            continue;
        };
        let id = candidate.allocate_entity_id();
        copies.push(DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: copy_type_key(&entity.object.type_key, &entity.geometry, &geometry),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: top_layer,
            space: SpaceId::Model,
            geometry,
            draw_order: entity.draw_order,
        });
    }
    Ok((copies, stats))
}

fn layer_exists(drawing: &DrawingDatabase, name: &str) -> bool {
    drawing
        .layers()
        .any(|layer| layer.name.eq_ignore_ascii_case(name))
}

fn overrides_keeping(
    drawing: &DrawingDatabase,
    keep: LayerId,
    freeze_new: &[LayerId],
) -> std::collections::BTreeMap<LayerId, bool> {
    let mut overrides = std::collections::BTreeMap::new();
    for layer in drawing.layers() {
        if layer.id != keep {
            overrides.insert(layer.id, true);
        }
    }
    for layer in freeze_new {
        overrides.insert(*layer, true);
    }
    overrides
}

impl Application {
    /// `DRAWVIEW <FRONT|RIGHT|LEFT|BACK|BOTTOM> ... HIDDEN`: create the static
    /// visible + hidden-line views on one sheet.
    pub(crate) fn draw_view_hidden(
        &mut self,
        session: &SessionState,
        command: &Command,
        direction: &str,
        scale: f64,
        rotate_angle: Option<f64>,
    ) -> CadResult<CommandOutcome> {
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
        let visible_name = format!("VIEW_{direction}");
        let hidden_name = format!("VIEW_HIDDEN_{direction}");
        let first = layout.viewports.len() == 1;
        if !first {
            if !is_projected_view_layout(&drawing, &layout) {
                return Err(invalid(
                    "drawing.view_limit",
                    "this build supports one projected side view per sheet",
                ));
            }
            if layer_exists(&drawing, &visible_name) || layer_exists(&drawing, &hidden_name) {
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
        } else {
            if layer_exists(&drawing, "VIEW_TOP")
                || layer_exists(&drawing, &visible_name)
                || layer_exists(&drawing, &hidden_name)
            {
                return Err(invalid(
                    "drawing.view_exists",
                    "this document already has a projected-view layer",
                ));
            }
        }
        if model_bounds(&drawing).is_none() {
            return Err(invalid(
                "drawing.empty_model",
                "DRAWVIEW needs drawable model geometry",
            ));
        }
        let lines = generate_hidden_lines(&drawing, direction)?;
        if first {
            self.draw_view_hidden_first(
                document_id,
                layout_id,
                direction,
                scale,
                rotate_angle,
                &drawing,
                layout,
                &visible_name,
                &hidden_name,
                lines,
            )
        } else {
            self.draw_view_hidden_more(
                document_id,
                layout_id,
                direction,
                scale,
                rotate_angle,
                &drawing,
                layout,
                &visible_name,
                &hidden_name,
                lines,
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_view_hidden_first(
        &mut self,
        document_id: crate::DocumentId,
        layout_id: LayoutId,
        direction: &str,
        scale: f64,
        rotate_angle: Option<f64>,
        drawing: &DrawingDatabase,
        layout: Layout,
        visible_name: &str,
        hidden_name: &str,
        lines: HiddenLines,
    ) -> CadResult<CommandOutcome> {
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(drawing, layout_id);
        let ((min_x, min_y), (max_x, max_y)) = region;
        let (left_max, right_min) = two_band_split(region);
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let dashed = hidden_dashed_linetype(&mut candidate);
        let top_layer = candidate.next_layer_id();
        let visible_layer = LayerId(top_layer.0 + 1);
        let hidden_layer = LayerId(top_layer.0 + 2);
        let top_row = layer_row(top_layer, "VIEW_TOP".into(), LayerAttributes::default());
        let visible_row = layer_row(
            visible_layer,
            visible_name.to_string(),
            LayerAttributes::default(),
        );
        let hidden_row = layer_row(
            hidden_layer,
            hidden_name.to_string(),
            hidden_layer_attributes(&dashed.name),
        );
        let (linetype_changes, linetype_patches) = match &dashed.row {
            Some(row) => (
                vec![(row.id, Some(row.clone()))],
                vec![linetype_patch(row.id, None, Some(row.clone()))],
            ),
            None => (Vec::new(), Vec::new()),
        };
        let rotation_key = (document_id, layout_id, visible_layer);
        self.drawing_view_rotations.remove(&rotation_key);
        let (top_copies, stats) = top_copy_entities(&mut candidate, top_layer)?;
        let mut side = side_entities(&mut candidate, visible_layer, hidden_layer, &lines);
        let hidden_rotation = rotate_hidden_copies(&mut side, rotate_angle)?;
        let (top_min, top_max) = bounds_of(&top_copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the top projection has no drawable geometry",
            )
        })?;
        let (side_min, side_max) = bounds_of(&side).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the hidden-line view has no drawable geometry",
            )
        })?;
        let mut viewports = layout.viewports.clone();
        viewports[0].clip = clip((min_x, min_y), (left_max, max_y));
        viewports[0].model_to_paper =
            fit_transform(top_min, top_max, (min_x, min_y), (left_max, max_y));
        viewports[0].layer_overrides =
            overrides_keeping(&candidate, top_layer, &[visible_layer, hidden_layer]);
        viewports.push(PaperViewport {
            clip: clip((right_min, min_y), (max_x, max_y)),
            model_to_paper: fit_transform_scaled(
                side_min,
                side_max,
                (right_min, min_y),
                (max_x, max_y),
                scale,
            ),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: overrides_keeping(&candidate, visible_layer, &[top_layer]),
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
        let mut copies = top_copies;
        copies.extend(side);
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = copies
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let layout_before = layout_row(&candidate, layout_id);
        let cross = freeze_layers_in_other_layouts(
            &candidate,
            layout_id,
            &[top_layer, visible_layer, hidden_layer],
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
                "drawview hidden",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (top_layer, Some(top_row.clone())),
                    (visible_layer, Some(visible_row.clone())),
                    (hidden_layer, Some(hidden_row.clone())),
                ],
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
        let patches: Vec<DrawingPatch> = copies
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate_with_linetypes(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawview hidden".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(top_layer, None, Some(top_row)),
                    layer_patch(visible_layer, None, Some(visible_row)),
                    layer_patch(hidden_layer, None, Some(hidden_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
            linetype_patches,
        )?;
        if let Some(rotation) = hidden_rotation {
            self.drawing_view_rotations
                .insert((document_id, layout_id, visible_layer), rotation);
        }
        let mut message = format!(
            "DRAWVIEW {direction} HIDDEN: added top/hidden-line views on layers \
             VIEW_TOP/{visible_name}/{hidden_name} ({} visible + {} hidden rows; the \
             hidden-line pass uses the stored display tessellation and the copies do not \
             update with the model)",
            lines.visible.len(),
            lines.hidden.len()
        );
        if let Some((degrees, _)) = hidden_rotation {
            message.push_str(&format!(
                "; {visible_name}/{hidden_name} rotated {degrees} deg about their combined \
                 projected bounds centre"
            ));
        }
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.view_hidden_created".into(),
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

    #[allow(clippy::too_many_arguments)]
    fn draw_view_hidden_more(
        &mut self,
        document_id: crate::DocumentId,
        layout_id: LayoutId,
        direction: &str,
        scale: f64,
        rotate_angle: Option<f64>,
        drawing: &DrawingDatabase,
        layout: Layout,
        visible_name: &str,
        hidden_name: &str,
        lines: HiddenLines,
    ) -> CadResult<CommandOutcome> {
        let plot = drawing.plot_settings(layout_id).cloned();
        let region = layout_view_region(drawing, layout_id);
        let clips = projected_view_clips(region, layout.viewports.len() + 1);
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let dashed = hidden_dashed_linetype(&mut candidate);
        let visible_layer = candidate.next_layer_id();
        let hidden_layer = LayerId(visible_layer.0 + 1);
        let visible_row = layer_row(
            visible_layer,
            visible_name.to_string(),
            LayerAttributes::default(),
        );
        let hidden_row = layer_row(
            hidden_layer,
            hidden_name.to_string(),
            hidden_layer_attributes(&dashed.name),
        );
        let (linetype_changes, linetype_patches) = match &dashed.row {
            Some(row) => (
                vec![(row.id, Some(row.clone()))],
                vec![linetype_patch(row.id, None, Some(row.clone()))],
            ),
            None => (Vec::new(), Vec::new()),
        };
        let rotation_key = (document_id, layout_id, visible_layer);
        self.drawing_view_rotations.remove(&rotation_key);
        let mut copies = side_entities(&mut candidate, visible_layer, hidden_layer, &lines);
        let hidden_rotation = rotate_hidden_copies(&mut copies, rotate_angle)?;
        let (new_min, new_max) = bounds_of(&copies).ok_or_else(|| {
            invalid(
                "drawing.view_empty",
                "the hidden-line view has no drawable geometry",
            )
        })?;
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
            viewport.layer_overrides.insert(visible_layer, true);
            viewport.layer_overrides.insert(hidden_layer, true);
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
        let cross =
            freeze_layers_in_other_layouts(&candidate, layout_id, &[visible_layer, hidden_layer]);
        let mut layout_changes: Vec<(LayoutId, Option<LayoutRow>)> =
            vec![(layout_id, Some(row.clone()))];
        layout_changes.extend(
            cross
                .iter()
                .map(|(id, _, after)| (*id, Some(after.clone()))),
        );
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes(
                "drawview hidden",
                transaction,
                &[],
                entity_changes,
                &[],
                &[
                    (visible_layer, Some(visible_row.clone())),
                    (hidden_layer, Some(hidden_row.clone())),
                ],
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
        let patches: Vec<DrawingPatch> = copies
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate_with_linetypes(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "drawview hidden".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(visible_layer, None, Some(visible_row)),
                    layer_patch(hidden_layer, None, Some(hidden_row)),
                ],
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches,
                merge_key: None,
            },
            linetype_patches,
        )?;
        if let Some(rotation) = hidden_rotation {
            self.drawing_view_rotations
                .insert((document_id, layout_id, visible_layer), rotation);
        }
        let mut message = format!(
            "DRAWVIEW {direction} HIDDEN: added hidden-line side view on layers \
             {visible_name}/{hidden_name} ({} visible + {} hidden rows; the hidden-line \
             pass uses the stored display tessellation and the copies do not update with \
             the model)",
            lines.visible.len(),
            lines.hidden.len()
        );
        if let Some((degrees, _)) = hidden_rotation {
            message.push_str(&format!(
                "; {visible_name}/{hidden_name} rotated {degrees} deg about their combined \
                 projected bounds centre"
            ));
        }
        let diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.view_hidden_created".into(),
            message,
        }];
        Ok(CommandOutcome {
            objects: copies.iter().map(|entity| ObjectId(entity.id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
