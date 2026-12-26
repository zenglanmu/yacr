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
use crate::app_drawing_sheet::{
    diameter_dimension_entities, ellipse_major_dimension_entities, invalid, line_entity,
    linear_dimension_entities, plan_ellipse_major_dimension, plan_parallel_line_dimension,
    radius_dimension_entities, EllipseMajorPlanned, ParallelLinesPlanned,
};
use crate::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{EntityId, ObjectId, Point3, SelectionRef, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// Most dimensions one `DRAWMODELITEMS` run writes; a document with more visible
/// lines is refused by name instead of being silently truncated.
pub(crate) const MODEL_ITEM_CAP: usize = 64;
/// Paper offset of the dimension line from the source line, in millimetres.
const DIM_OFFSET: f64 = 6.0;

fn rounded(value: f64) -> i64 {
    (value * 1e6).round() as i64
}

/// Whether a curve plane normal faces the active (XY) sheet view: the unit
/// normal is parallel to ±Z. Shared by the CIRCLE, ARC and ELLIPSE smart
/// dimensions.
pub(crate) fn normal_faces_view(normal: &Point3) -> bool {
    let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
    length.is_finite()
        && length > 1e-12
        && (normal.x / length).abs() <= 1e-9
        && (normal.y / length).abs() <= 1e-9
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

/// Paper radius of the angle-dimension arc, in millimetres.
const ANGLE_ARC_RADIUS: f64 = 12.0;
/// Gap between the angle-dimension arc and its value text, in millimetres.
const ANGLE_TEXT_GAP: f64 = 3.0;
/// Two lines whose acute angle is below this (radians) are parallel: there is
/// no sector to dimension.
const ANGLE_PARALLEL_EPS: f64 = 1e-6;

/// The paper-space geometry of one two-line angle dimension.
struct PaperAngle {
    center: (f64, f64),
    start: f64,
    sweep: f64,
    degrees: f64,
}

/// Solve the intersection of the two paper-space lines and the acute-angle
/// sector between them. Both segments' projected endpoints were validated
/// earlier (finite, non-degenerate length, inside the view).
fn paper_angle(
    first: ((f64, f64), (f64, f64)),
    second: ((f64, f64), (f64, f64)),
) -> CadResult<PaperAngle> {
    let ((a1x, a1y), (b1x, b1y)) = first;
    let ((a2x, a2y), (b2x, b2y)) = second;
    let d1 = (b1x - a1x, b1y - a1y);
    let d2 = (b2x - a2x, b2y - a2y);
    let l1 = d1.0.hypot(d1.1);
    let l2 = d2.0.hypot(d2.1);
    let u1 = (d1.0 / l1, d1.1 / l1);
    let u2 = (d2.0 / l2, d2.1 / l2);
    let dot = (u1.0 * u2.0 + u1.1 * u2.1).clamp(-1.0, 1.0);
    let theta = dot.abs().clamp(0.0, 1.0).acos();
    if !theta.is_finite() || theta < ANGLE_PARALLEL_EPS {
        return Err(invalid(
            "drawsmartdim.parallel",
            "the two lines are parallel; there is no angle to dimension",
        ));
    }
    // Line 1 is A1 + t * d1; cross both sides of A1 + t*d1 = A2 + s*d2 with d2.
    let denominator = d1.0 * d2.1 - d1.1 * d2.0;
    let offset = (a2x - a1x) * d2.1 - (a2y - a1y) * d2.0;
    let t = offset / denominator;
    let center = (a1x + t * d1.0, a1y + t * d1.1);
    // Pick the rays that enclose the acute sector: flip the second direction
    // when the raw directions disagree, so the two rays span `theta <= 90°`.
    let (r1, r2) = if dot >= 0.0 {
        (u1, u2)
    } else {
        (u1, (-u2.0, -u2.1))
    };
    let start = r1.1.atan2(r1.0);
    let sweep = (r1.0 * r2.1 - r1.1 * r2.0).atan2(r1.0 * r2.0 + r1.1 * r2.1);
    Ok(PaperAngle {
        center,
        start,
        sweep,
        degrees: theta.to_degrees(),
    })
}

/// Build the two paper entities of one angle dimension: an ARC on the same
/// annotation band as the other smart dimensions (layer 0, draw order 100)
/// and the `{degrees:.2}°` value TEXT just outside the arc (draw order 101,
/// height 3.5). The arc center is the paper intersection of the two lines and
/// its fixed radius is [`ANGLE_ARC_RADIUS`] mm. Returned in `[arc, text]` order.
fn angle_dimension_entities(
    candidate: &mut DrawingDatabase,
    layout: cad_domain::LayoutId,
    center: (f64, f64),
    start: f64,
    sweep: f64,
    degrees: f64,
) -> Vec<DbEntity> {
    let mut entities = Vec::new();
    let id = candidate.allocate_entity_id();
    entities.push(DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbArc".into(),
            revision: cad_domain::Revision(0),
            source_handle: None,
        },
        id,
        layer: cad_domain::LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Arc {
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
            radius: ANGLE_ARC_RADIUS,
            start,
            sweep,
        },
        draw_order: 100,
    });
    let id = candidate.allocate_entity_id();
    let mid = start + sweep / 2.0;
    let offset = ANGLE_ARC_RADIUS + ANGLE_TEXT_GAP;
    entities.push(crate::drawing_title::paper_text(
        id,
        layout,
        Point3 {
            x: center.0 + offset * mid.cos(),
            y: center.1 + offset * mid.sin(),
            z: 0.0,
        },
        format!("{degrees:.2}\u{00B0}"),
        3.5,
        101,
    ));
    entities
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
        let (sheet_w, sheet_h) = crate::app_drawing_sheet::sheet_size(&candidate, layout);
        let on_sheet =
            |x: f64, y: f64| (0.0..=sheet_w).contains(&x) && (0.0..=sheet_h).contains(&y);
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
    /// `DRAWSMARTDIM`: one auto-typed linear, diameter or radius dimension on
    /// the selected model geometry, or an acute angle dimension on two
    /// selected model lines (a distance dimension when the two lines are
    /// parallel).
    ///
    /// The selected row must be a model-space `LINE`, `CIRCLE`, `ARC` or
    /// `ELLIPSE` visible in the active sheet's first supported projected view.
    /// A `LINE` is
    /// projected by its endpoints and reuses the `DRAWDIM` paper annotation
    /// writer; a `CIRCLE` must lie in the view's XY plane (normal parallel to
    /// ±Z), is projected by its centre and one radius point, and is written as
    /// a `Ø` diameter text with one leader line on the same paper-annotation
    /// band. An `ARC` must lie in that plane too, is projected by its midpoint
    /// (start + sweep / 2, counter-clockwise around its normal), and is written
    /// as an `R` radius text with one leader line. Two selected model `LINE`s
    /// are projected by their endpoints, intersect on paper, and write one
    /// paper-space ARC (radius 12 mm, centered at the intersection) plus an
    /// acute `{angle:.2}°` value text. A full `ELLIPSE` on that plane is
    /// written as a major-axis diameter `Ø` text with one leader line.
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
                "select one model LINE, CIRCLE or ARC to dimension",
            ));
        }
        if refs.len() > 2 {
            return Err(invalid(
                "drawsmartdim.one_entity",
                "DRAWSMARTDIM dimensions one entity, or two model LINEs for an angle, at a time",
            ));
        }
        if refs.len() == 2 {
            return self.draw_smart_angle_dim(session, command, refs, layout);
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
                "DRAWSMARTDIM reads a whole model LINE, CIRCLE or ARC, never a block member or \
                 sub-element",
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
        if !matches!(
            &entity.geometry,
            SemanticGeometry::Line { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Arc { .. }
                | SemanticGeometry::Ellipse { .. }
        ) {
            return Err(invalid(
                "drawsmartdim.not_line",
                "DRAWSMARTDIM dimensions a LINE, CIRCLE, ARC or ELLIPSE, or two model LINEs \
                 for an angle; other geometry is not implemented",
            ));
        }
        let layer_visible = drawing
            .layers()
            .any(|layer| layer.id == entity.layer && layer.visible);
        if !layer_visible || frozen.get(&entity.layer).copied().unwrap_or(false) {
            return Err(invalid(
                "drawsmartdim.not_in_view",
                "the selected LINE, CIRCLE or ARC is not visible in the active view",
            ));
        }
        let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
        let inside = |point: &Point3| {
            point.x >= min_x - 1e-9
                && point.x <= max_x + 1e-9
                && point.y >= min_y - 1e-9
                && point.y <= max_y + 1e-9
        };
        enum PlannedDim {
            Linear {
                start: (f64, f64),
                end: (f64, f64),
                distance: f64,
            },
            Diameter {
                center: (f64, f64),
                paper_radius: f64,
                diameter: f64,
            },
            Radius {
                mid: (f64, f64),
                radius: f64,
            },
            Ellipse(Box<EllipseMajorPlanned>),
        }
        let planned = match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                let a = viewport.model_to_paper(*start);
                let b = viewport.model_to_paper(*end);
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
                PlannedDim::Linear {
                    start: (a.x, a.y),
                    end: (b.x, b.y),
                    distance,
                }
            }
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                let center = *center;
                let normal = *normal;
                let radius = *radius;
                if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE has a non-finite centre",
                    ));
                }
                if !(radius.is_finite() && radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE has a zero or non-finite radius",
                    ));
                }
                let diameter = radius * 2.0;
                if !(diameter.is_finite() && diameter > 0.0) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE has a non-finite diameter",
                    ));
                }
                if !normal_faces_view(&normal) {
                    return Err(invalid(
                        "drawsmartdim.not_in_view",
                        "the selected CIRCLE does not face the active view",
                    ));
                }
                let paper_center = viewport.model_to_paper(center);
                if !inside(&paper_center) {
                    return Err(invalid(
                        "drawsmartdim.outside_view",
                        "the selected CIRCLE centre does not project inside the active view",
                    ));
                }
                let radius_edge = viewport.model_to_paper(Point3 {
                    x: center.x + radius,
                    y: center.y,
                    z: center.z,
                });
                let paper_radius =
                    (radius_edge.x - paper_center.x).hypot(radius_edge.y - paper_center.y);
                if !(paper_radius.is_finite() && paper_radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected CIRCLE projects to a zero or non-finite paper radius",
                    ));
                }
                PlannedDim::Diameter {
                    center: (paper_center.x, paper_center.y),
                    paper_radius,
                    diameter,
                }
            }
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                let center = *center;
                let normal = *normal;
                let radius = *radius;
                let start = *start;
                let sweep = *sweep;
                if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a non-finite centre",
                    ));
                }
                if !(radius.is_finite() && radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a zero or non-finite radius",
                    ));
                }
                if !(start.is_finite() && sweep.is_finite() && sweep.abs() > 1e-12) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a zero or non-finite sweep",
                    ));
                }
                let mid_angle = start + sweep / 2.0;
                if !mid_angle.is_finite() {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC has a non-finite mid angle",
                    ));
                }
                if !normal_faces_view(&normal) {
                    return Err(invalid(
                        "drawsmartdim.not_in_view",
                        "the selected ARC does not face the active view",
                    ));
                }
                let paper_center = viewport.model_to_paper(center);
                if !inside(&paper_center) {
                    return Err(invalid(
                        "drawsmartdim.outside_view",
                        "the selected ARC centre does not project inside the active view",
                    ));
                }
                let mid = crate::app_extended_w9_draw::arc_point(center, normal, radius, mid_angle);
                let paper_mid = viewport.model_to_paper(mid);
                if !inside(&paper_mid) {
                    return Err(invalid(
                        "drawsmartdim.outside_view",
                        "the selected ARC midpoint does not project inside the active view",
                    ));
                }
                let paper_radius =
                    (paper_mid.x - paper_center.x).hypot(paper_mid.y - paper_center.y);
                if !(paper_radius.is_finite() && paper_radius > 1e-9) {
                    return Err(invalid(
                        "drawsmartdim.degenerate",
                        "the selected ARC projects to a zero or non-finite paper radius",
                    ));
                }
                PlannedDim::Radius {
                    mid: (paper_mid.x, paper_mid.y),
                    radius,
                }
            }
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => PlannedDim::Ellipse(Box::new(plan_ellipse_major_dimension(
                center,
                normal,
                major_axis,
                *ratio,
                *start,
                *sweep,
                viewport.as_ref(),
            )?)),
            _ => unreachable!("the supported geometry was checked above"),
        };

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let (entities, diagnostic_message) = match planned {
            PlannedDim::Linear {
                start,
                end,
                distance,
            } => {
                let entities =
                    linear_dimension_entities(&mut candidate, layout, start, end, distance);
                (
                    entities,
                    format!(
                        "DRAWSMARTDIM: measured {distance:.2} model units on layout {} and wrote a \
                         paper-space linear annotation (angular smart dimensions are NOT \
                         IMPLEMENTED)",
                        layout.0
                    ),
                )
            }
            PlannedDim::Diameter {
                center,
                paper_radius,
                diameter,
            } => {
                let entities = diameter_dimension_entities(
                    &mut candidate,
                    layout,
                    center,
                    paper_radius,
                    diameter,
                );
                (
                    entities,
                    format!(
                        "DRAWSMARTDIM: measured diameter {diameter:.2} model units on layout {} \
                         and wrote a paper-space diameter annotation (angular smart \
                         dimensions are NOT IMPLEMENTED)",
                        layout.0
                    ),
                )
            }
            PlannedDim::Radius { mid, radius } => {
                let entities = radius_dimension_entities(&mut candidate, layout, mid, radius);
                (
                    entities,
                    format!(
                        "DRAWSMARTDIM: measured radius {radius:.2} model units on layout {} and \
                         wrote a paper-space radius annotation (angular smart dimensions are NOT \
                         IMPLEMENTED)",
                        layout.0
                    ),
                )
            }
            PlannedDim::Ellipse(planned) => {
                ellipse_major_dimension_entities(&mut candidate, layout, &planned)
            }
        };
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
                message: diagnostic_message,
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `DRAWSMARTDIM` on two selected model `LINE`s: validate both rows exactly
    /// like the single-entity path (addressability, existence, model space,
    /// LINE geometry, layer visibility, view bounds, non-degenerate paper
    /// length), then write one paper-space ARC + acute angle TEXT, or a linear
    /// distance dimension when the lines are parallel; one transaction/undo step.
    fn draw_smart_angle_dim(
        &mut self,
        _session: &SessionState,
        command: &Command,
        refs: &[SelectionRef],
        layout: cad_domain::LayoutId,
    ) -> CadResult<CommandOutcome> {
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
        let ([min_x, min_y], [max_x, max_y]) = viewport.paper_bounds();
        let inside = |point: &Point3| {
            point.x >= min_x - 1e-9
                && point.x <= max_x + 1e-9
                && point.y >= min_y - 1e-9
                && point.y <= max_y + 1e-9
        };
        let mut lines: Vec<((f64, f64), (f64, f64))> = Vec::with_capacity(2);
        let mut model_lines: Vec<(Point3, Point3)> = Vec::with_capacity(2);
        for reference in refs {
            if reference.document != command.document {
                return Err(invalid(
                    "drawsmartdim.foreign_document",
                    "the selected row belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "drawsmartdim.not_addressable",
                    "DRAWSMARTDIM reads whole model LINEs, never a block member or sub-element",
                ));
            }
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
                    "drawsmartdim.angle_lines",
                    "DRAWSMARTDIM needs two model LINEs for an angle dimension",
                ));
            };
            let layer_visible = drawing
                .layers()
                .any(|layer| layer.id == entity.layer && layer.visible);
            if !layer_visible || frozen.get(&entity.layer).copied().unwrap_or(false) {
                return Err(invalid(
                    "drawsmartdim.not_in_view",
                    "the selected geometry is not visible in the active view",
                ));
            }
            let a = viewport.model_to_paper(*start);
            let b = viewport.model_to_paper(*end);
            if !inside(&a) || !inside(&b) {
                return Err(invalid(
                    "drawsmartdim.outside_view",
                    "the selected LINE does not project inside the active view",
                ));
            }
            let length = (b.x - a.x).hypot(b.y - a.y);
            if !(length.is_finite() && length > 1e-9) {
                return Err(invalid(
                    "drawsmartdim.degenerate",
                    "the selected LINE projects to a zero or non-finite paper length",
                ));
            }
            lines.push(((a.x, a.y), (b.x, b.y)));
            model_lines.push((*start, *end));
        }
        let parallel: Option<ParallelLinesPlanned> =
            plan_parallel_line_dimension(model_lines[0], model_lines[1], viewport.as_ref())?;
        if let Some(planned) = parallel {
            return self.draw_smart_parallel_dim(command, layout, planned);
        }
        let planned = paper_angle(lines[0], lines[1])?;
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let entities = angle_dimension_entities(
            &mut candidate,
            layout,
            planned.center,
            planned.start,
            planned.sweep,
            planned.degrees,
        );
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
                    "DRAWSMARTDIM: measured angle {:.2} degrees on layout {} and wrote a \
                     paper-space angular annotation (arc and text)",
                    planned.degrees, layout.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
