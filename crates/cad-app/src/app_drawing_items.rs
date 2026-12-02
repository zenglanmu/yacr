//! `DRAWMODELITEMS`: derive one linear dimension per visible model line on the
//! active sheet's first supported projected view.
//!
//! This is the bounded "Model Items" import. The model in this build is 2D line
//! geometry, so the only model-derived annotation it can produce is a linear
//! dimension between each visible line's endpoints. Each result is an ordinary
//! paper-space annotation (dimension line, two end ticks, value text) written in
//! one transaction / one undo step; it is **not associative** and does not update
//! when the model changes.

use crate::app_drawing::next_transaction_id;
use crate::app_drawing_sheet::{invalid, line_entity, linear_dimension_entities, SHEET_H, SHEET_W};
use crate::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{EntityId, ObjectId, Point3, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// Most dimensions one `DRAWMODELITEMS` run writes; a document with more visible
/// lines is refused by name instead of being silently truncated.
pub(crate) const MODEL_ITEM_CAP: usize = 64;
/// Paper offset of the dimension line from the source line, in millimetres.
const DIM_OFFSET: f64 = 6.0;

fn rounded(value: f64) -> i64 {
    (value * 1e6).round() as i64
}

/// One planned dimension: projected paper endpoints and the model distance.
struct ModelItem {
    start: (f64, f64),
    end: (f64, f64),
    distance: f64,
}

/// Append one paper-space line and return nothing (the id comes from the batch).
fn push_paper_line(
    candidate: &mut DrawingDatabase,
    entities: &mut Vec<DbEntity>,
    layout: cad_domain::LayoutId,
    a: (f64, f64),
    b: (f64, f64),
) {
    let id = candidate.allocate_entity_id();
    entities.push(line_entity(id, layout, a, b, 100 + entities.len() as i64));
}

/// The first viewport this build can project, with its layer freeze map.
type SupportedView<'a> = (
    Box<cad_representation::layout::ViewportTransform>,
    &'a std::collections::BTreeMap<cad_domain::LayerId, bool>,
);

fn first_supported_view(layout_row: &cad_db::Layout) -> Option<SupportedView<'_>> {
    layout_row.viewports.iter().find_map(|viewport| {
        match cad_representation::layout::viewport_transform(viewport) {
            cad_representation::layout::ViewportState::Supported(transform) => {
                Some((transform, &viewport.layer_overrides))
            }
            _ => None,
        }
    })
}

impl Application {
    /// `DRAWMODELITEMS`: one derived linear dimension per visible model line.
    pub(crate) fn draw_model_items(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "DRAWMODELITEMS")?;
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWMODELITEMS annotates the active paper sheet; switch to a sheet first",
            ));
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layout_row = drawing.layout(layout).ok_or_else(|| {
            invalid(
                "drawing.no_sheet",
                format!("layout {} is not in this document", layout.0),
            )
        })?;
        let (viewport, frozen) = first_supported_view(layout_row).ok_or_else(|| {
            invalid(
                "drawing.no_view",
                format!("layout {} has no supported projected view", layout.0),
            )
        })?;
        let visible_layers: std::collections::BTreeSet<cad_domain::LayerId> = drawing
            .layers()
            .filter(|layer| layer.visible)
            .map(|layer| layer.id)
            .collect();
        let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
        let inside = |point: &Point3| {
            point.x >= min_x - 1e-9
                && point.x <= max_x + 1e-9
                && point.y >= min_y - 1e-9
                && point.y <= max_y + 1e-9
        };

        let mut seen: std::collections::BTreeSet<(i64, i64, i64, i64)> =
            std::collections::BTreeSet::new();
        let mut plans: Vec<ModelItem> = Vec::new();
        for entity in drawing.entities() {
            if entity.space != SpaceId::Model || !visible_layers.contains(&entity.layer) {
                continue;
            }
            if frozen.get(&entity.layer).copied().unwrap_or(false) {
                continue;
            }
            let SemanticGeometry::Line { start, end } = &entity.geometry else {
                continue;
            };
            let distance = (end.x - start.x)
                .hypot(end.y - start.y)
                .hypot(end.z - start.z);
            if !(distance.is_finite() && distance > 1e-9) {
                continue;
            }
            let a = viewport.model_to_paper(*start);
            let b = viewport.model_to_paper(*end);
            if !inside(&a) || !inside(&b) {
                continue;
            }
            let (a_key, b_key) = if (a.x, a.y) <= (b.x, b.y) {
                ((a.x, a.y), (b.x, b.y))
            } else {
                ((b.x, b.y), (a.x, a.y))
            };
            let key = (
                rounded(a_key.0),
                rounded(a_key.1),
                rounded(b_key.0),
                rounded(b_key.1),
            );
            if !seen.insert(key) {
                continue;
            }
            if plans.len() >= MODEL_ITEM_CAP {
                return Err(invalid(
                    "drawitem.cap",
                    format!(
                        "the active view has more than {MODEL_ITEM_CAP} visible model lines; \
                         DRAWMODELITEMS refuses rather than silently truncating"
                    ),
                ));
            }
            plans.push(ModelItem {
                start: (a.x, a.y),
                end: (b.x, b.y),
                distance,
            });
        }
        if plans.is_empty() {
            return Err(invalid(
                "drawitem.nothing",
                "the active view has no visible model lines to dimension",
            ));
        }

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities: Vec<DbEntity> = Vec::new();
        let on_sheet =
            |x: f64, y: f64| (0.0..=SHEET_W).contains(&x) && (0.0..=SHEET_H).contains(&y);
        for item in plans {
            let (ax, ay) = item.start;
            let (bx, by) = item.end;
            let distance = item.distance;
            let dx = bx - ax;
            let dy = by - ay;
            let length = dx.hypot(dy);
            if !(length.is_finite() && length > 1e-9) {
                continue;
            }
            let mut nx = -dy / length * DIM_OFFSET;
            let mut ny = dx / length * DIM_OFFSET;
            if !on_sheet(ax + nx, ay + ny) || !on_sheet(bx + nx, by + ny) {
                nx = -nx;
                ny = -ny;
                if !on_sheet(ax + nx, ay + ny) || !on_sheet(bx + nx, by + ny) {
                    continue;
                }
            }
            let a = (ax + nx, ay + ny);
            let b = (bx + nx, by + ny);
            push_paper_line(&mut candidate, &mut entities, layout, a, b);
            let (tx, ty) = (-dy / length, dx / length);
            for (px, py) in [a, b] {
                push_paper_line(
                    &mut candidate,
                    &mut entities,
                    layout,
                    (px - tx, py - ty),
                    (px + tx, py + ty),
                );
            }
            let id = candidate.allocate_entity_id();
            entities.push(crate::drawing_title::paper_text(
                id,
                layout,
                Point3 {
                    x: (a.0 + b.0) * 0.5 + tx * 1.6,
                    y: (a.1 + b.1) * 0.5 + ty * 1.6,
                    z: 0.0,
                },
                format!("{distance:.2}"),
                3.5,
                100 + entities.len() as i64,
            ));
        }
        if entities.is_empty() {
            return Err(invalid(
                "drawitem.nothing",
                "no visible model line could be placed on the sheet",
            ));
        }
        let count = entities.len() / 4;
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "draw model items",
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
                label: "draw model items".into(),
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
                code: "drawing.model_items".into(),
                message: format!(
                    "DRAWMODELITEMS: wrote {count} linear dimension(s) on layout {} from the \
                     visible model lines (static annotations; associative model items are NOT \
                     IMPLEMENTED)",
                    layout.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

impl Application {
    /// `DRAWSMARTDIM`: one auto-typed linear dimension on the selected model line.
    ///
    /// The selected row must be a model-space `LINE` visible in the active
    /// sheet's first supported projected view. The command projects its
    /// endpoints to paper through that viewport and reuses the `DRAWDIM` paper
    /// annotation writer, so the displayed value is the model length.
    pub(crate) fn draw_smart_dim(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "DRAWSMARTDIM")?;
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DRAWSMARTDIM annotates the active paper sheet; switch to a sheet first",
            ));
        };
        let refs = session.selection.refs();
        if refs.is_empty() {
            return Err(invalid(
                "drawsmartdim.selection_required",
                "select one model LINE to dimension",
            ));
        }
        if refs.len() != 1 {
            return Err(invalid(
                "drawsmartdim.one_entity",
                "DRAWSMARTDIM dimensions one selected LINE at a time",
            ));
        }
        let reference = &refs[0];
        if reference.document != command.document {
            return Err(invalid(
                "drawsmartdim.foreign_document",
                "the selected row belongs to another document",
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "drawsmartdim.not_addressable",
                "DRAWSMARTDIM reads a whole model LINE, never a block member or sub-element",
            ));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let layout_row = drawing.layout(layout).ok_or_else(|| {
            invalid(
                "drawing.no_sheet",
                format!("layout {} is not in this document", layout.0),
            )
        })?;
        let (viewport, frozen) = first_supported_view(layout_row).ok_or_else(|| {
            invalid(
                "drawing.no_view",
                format!("layout {} has no supported projected view", layout.0),
            )
        })?;
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                "drawsmartdim.missing",
                format!("entity {} does not exist any more", reference.entity.0),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "drawsmartdim.not_model",
                format!("entity {} is not a model-space row", entity.id.0),
            ));
        }
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            return Err(invalid(
                "drawsmartdim.not_line",
                "DRAWSMARTDIM currently dimensions a LINE; circles and arcs are not implemented",
            ));
        };
        let layer_visible = drawing
            .layers()
            .any(|layer| layer.id == entity.layer && layer.visible);
        if !layer_visible || frozen.get(&entity.layer).copied().unwrap_or(false) {
            return Err(invalid(
                "drawsmartdim.not_in_view",
                "the selected LINE is not visible in the active view",
            ));
        }
        let a = viewport.model_to_paper(*start);
        let b = viewport.model_to_paper(*end);
        let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
        let inside = |point: &Point3| {
            point.x >= min_x - 1e-9
                && point.x <= max_x + 1e-9
                && point.y >= min_y - 1e-9
                && point.y <= max_y + 1e-9
        };
        if !inside(&a) || !inside(&b) {
            return Err(invalid(
                "drawsmartdim.outside_view",
                "the selected LINE does not project inside the active view",
            ));
        }
        let distance = (end.x - start.x)
            .hypot(end.y - start.y)
            .hypot(end.z - start.z);
        if !(distance.is_finite() && distance > 1e-9) {
            return Err(invalid(
                "drawsmartdim.degenerate",
                "the selected LINE has zero length",
            ));
        }

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let entities =
            linear_dimension_entities(&mut candidate, layout, (a.x, a.y), (b.x, b.y), distance);
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "drawsmartdim",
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
                label: "drawsmartdim".into(),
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
                code: "drawing.smart_dimension".into(),
                message: format!(
                    "DRAWSMARTDIM: measured {distance:.2} model units on layout {} and wrote a \
                     paper-space linear annotation (radius/angular smart dimensions are NOT \
                     IMPLEMENTED)",
                    layout.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
