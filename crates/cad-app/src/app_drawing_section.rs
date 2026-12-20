//! `SECTIONVIEW`: one planar section of a single body, drawn as paper geometry.
//!
//! A `SECTIONVIEW x1 y1 x2 y2` cut line (model XY, axis-aligned) is the cutting
//! plane of a section view. The bounded slice sections **one axis-aligned body's
//! display bounds**: the plane must cross the body, and the view is the
//! resulting rectangle (horizontal span of the body perpendicular to the cut,
//! vertical = Z) with a fixed 45° hatch. The rectangle and hatch are ordinary
//! model entities on a `SECTION_<n>` layer plus a second paper viewport, so they
//! persist and undo like any drawing geometry.
//!
//! Explicit boundaries: the cut line/arrows on the parent view, stepped/offset
//! and partial sections, hollow-cavity sections, and associative updates are not
//! implemented; the hatch is a fixed line pattern, not a hatch object.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_view::{clip, fit_transform};
use crate::*;

use cad_db::{DbEntity, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport};
use cad_domain::{
    EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH, TextAlignV,
    TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

const VIEW_MIN: (f64, f64) = (30.0, 60.0);
const VIEW_MID: f64 = 150.0;
const VIEW_MAX: (f64, f64) = (277.0, 190.0);
const HATCH_CAP: usize = 40;

/// A straight section cut line in model coordinates (`x1 y1 x2 y2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionViewInput {
    pub start: [f64; 2],
    pub end: [f64; 2],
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

/// The sheet label under the section view (paper space, layer 0).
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
        draw_order: 7000,
    }
}

/// Display-mesh bounds of one stored body.
fn body_bounds(entity: &DbEntity) -> Option<(Point3, Point3)> {
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return None;
    };
    let first = *body.display.mesh.vertices.first()?;
    let mut min = first;
    let mut max = first;
    for vertex in &body.display.mesh.vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
        max.x = max.x.max(vertex.x);
        max.y = max.y.max(vertex.y);
        max.z = max.z.max(vertex.z);
    }
    Some((min, max))
}

/// The section rectangle in view coordinates: `(horizontal span, vertical span)`.
fn section_extents(
    min: Point3,
    max: Point3,
    input: &SectionViewInput,
) -> Option<((f64, f64), (f64, f64))> {
    let tolerance = 1e-6;
    let dx = (input.end[0] - input.start[0]).abs();
    let dy = (input.end[1] - input.start[1]).abs();
    if !(input.start[0].is_finite()
        && input.start[1].is_finite()
        && input.end[0].is_finite()
        && input.end[1].is_finite())
    {
        return None;
    }
    let vertical = (min.z, max.z);
    if vertical.1 - vertical.0 <= tolerance {
        return None;
    }
    if dy <= tolerance && dx > tolerance {
        // A line along X cuts the plane y = start.y: the view shows model X × Z.
        let plane = (input.start[1] + input.end[1]) * 0.5;
        if plane <= min.y + tolerance || plane >= max.y - tolerance {
            return None;
        }
        Some(((min.x, max.x), vertical))
    } else if dx <= tolerance && dy > tolerance {
        // A line along Y cuts the plane x = start.x: the view shows model Y × Z.
        let plane = (input.start[0] + input.end[0]) * 0.5;
        if plane <= min.x + tolerance || plane >= max.x - tolerance {
            return None;
        }
        Some(((min.y, max.y), vertical))
    } else {
        None
    }
}

/// The outline plus a bounded fixed-45° hatch inside it.
fn section_geometry(layer: LayerId, horizontal: (f64, f64), vertical: (f64, f64)) -> Vec<DbEntity> {
    let (x0, x1) = horizontal;
    let (y0, y1) = vertical;
    let mut segments: Vec<((f64, f64), (f64, f64))> = vec![
        ((x0, y0), (x1, y0)),
        ((x1, y0), (x1, y1)),
        ((x1, y1), (x0, y1)),
        ((x0, y1), (x0, y0)),
    ];
    let spacing = (x1 - x0).max(y1 - y0) / 8.0;
    if spacing > 1e-9 {
        let mut c = y0 - x1;
        while c <= y1 - x0 && segments.len() < HATCH_CAP + 4 {
            let start = x0.max(y0 - c);
            let end = x1.min(y1 - c);
            if end - start > 1e-9 {
                segments.push(((start, start + c), (end, end + c)));
            }
            c += spacing;
        }
    }
    segments
        .into_iter()
        .map(|(a, b)| line(EntityId(0), layer, a, b, 0))
        .collect()
}

impl Application {
    /// `SECTIONVIEW x1 y1 x2 y2`: one planar section of the single body.
    pub(crate) fn section_view(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::SectionView(input) => *input,
            _ => {
                return Err(invalid(
                    "drawing.section_payload",
                    "SECTIONVIEW takes a SectionView { start, end } payload",
                ))
            }
        };
        let SpaceId::Paper(layout_id) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "SECTIONVIEW adds a view to the active paper sheet; switch to a sheet first",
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
                "SECTIONVIEW needs an existing sheet view; run MAKEDRAWING first",
            ));
        }
        // The check is per sheet: a section on another layout is frozen in this
        // sheet's views and does not block a new one here.
        let has_section = drawing
            .layers()
            .filter(|layer| layer.name.to_ascii_uppercase().starts_with("SECTION_"))
            .any(|layer| {
                layout
                    .viewports
                    .iter()
                    .any(|viewport| !viewport.layer_overrides.contains_key(&layer.id))
            });
        if has_section {
            return Err(invalid(
                "drawing.section_exists",
                "this sheet already has a section view",
            ));
        }
        if layout.viewports.len() > 1 {
            return Err(invalid(
                "drawing.section_limit",
                "this build places one extra view per sheet; a projected side view already exists",
            ));
        }
        let bodies: Vec<(Point3, Point3)> = drawing
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .filter_map(body_bounds)
            .collect();
        if bodies.len() != 1 {
            return Err(invalid(
                "drawing.section_body",
                format!(
                    "SECTIONVIEW sections exactly one solid body; found {}",
                    bodies.len()
                ),
            ));
        }
        let (min, max) = bodies[0];
        let Some((horizontal, vertical)) = section_extents(min, max, &input) else {
            return Err(invalid(
                "drawing.section_miss",
                "the cut line must be axis-aligned and cross the body (a straight X or Y cut \
                 inside the body footprint, with non-zero height)",
            ));
        };
        let Some((model_min, model_max)) = crate::app_drawing_sheet::model_bounds(&drawing) else {
            return Err(invalid(
                "drawing.empty_model",
                "SECTIONVIEW needs drawable model geometry",
            ));
        };
        let plot = drawing.plot_settings(layout_id).cloned();
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let section_layer = candidate.next_layer_id();
        let layer_name = format!("SECTION_{}", section_layer.0);
        let layer_row = LayerRow {
            layer: Layer {
                id: section_layer,
                name: layer_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let mut entities = section_geometry(section_layer, horizontal, vertical);
        let label_id = candidate.allocate_entity_id();
        entities.push(label(
            label_id,
            layout_id,
            (VIEW_MID + 14.0, VIEW_MAX.1 + 3.0),
            "SECTION A-A",
        ));
        for (index, entity) in entities.iter_mut().enumerate() {
            entity.id = candidate.allocate_entity_id();
            entity.object.id = ObjectId(entity.id.0);
            entity.draw_order = 6000 + index as i64;
        }
        let mut viewports = layout.viewports.clone();
        viewports[0].clip = clip(VIEW_MIN, (VIEW_MID, VIEW_MAX.1));
        viewports[0].model_to_paper =
            fit_transform(model_min, model_max, VIEW_MIN, (VIEW_MID, VIEW_MAX.1));
        viewports[0].layer_overrides.insert(section_layer, true);
        let mut section_overrides = std::collections::BTreeMap::new();
        for layer in candidate.layers() {
            section_overrides.insert(layer.id, true);
        }
        viewports.push(PaperViewport {
            clip: clip((VIEW_MID + 10.0, VIEW_MIN.1), VIEW_MAX),
            model_to_paper: fit_transform(
                Point3 {
                    x: horizontal.0,
                    y: vertical.0,
                    z: 0.0,
                },
                Point3 {
                    x: horizontal.1,
                    y: vertical.1,
                    z: 0.0,
                },
                (VIEW_MID + 10.0, VIEW_MIN.1),
                VIEW_MAX,
            ),
            completeness: cad_domain::Completeness::Complete,
            layer_overrides: section_overrides,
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
            &[section_layer],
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
                "sectionview",
                transaction,
                &[],
                entity_changes,
                &[],
                &[(section_layer, Some(layer_row.clone()))],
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
                label: "sectionview".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![layer_patch(section_layer, None, Some(layer_row))],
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
                code: "drawing.section_created".into(),
                message: format!(
                    "SECTIONVIEW: added a {layer_name} section view ({} rows) from the display \
                     bounds of one body; the cut line/arrows on the parent view, stepped/partial \
                     sections, hollow cavities and associative updates are NOT IMPLEMENTED",
                    entities.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
