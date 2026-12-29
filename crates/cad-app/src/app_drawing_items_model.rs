// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
//! `DRAWMODELITEMS`: derive one dimension per visible model LINE, CIRCLE, ARC
//! or full ELLIPSE on the active sheet's first supported projected view, or on
//! the viewport of the projected-view copy layer selected on the sheet.
//!
//! This is the bounded "Model Items" import. A LINE becomes a linear dimension
//! between its projected endpoints (dimension line, two end ticks, value text);
//! a CIRCLE a `Ø` diameter text plus leader; an ARC an `R` radius text plus
//! leader; a full ELLIPSE a major-axis `Ø` text plus leader. Projection and
//! paper-entity rules are shared with `DRAWSMARTDIM` (same `inside` tests,
//! paper-radius/midpoint/major-axis planning and entity helpers). Each result is
//! an ordinary paper-space annotation written in one transaction / one undo
//! step; it is **not associative** and does not update when the model changes.
//!
//! Only top-level model sources are annotated: model geometry on the
//! application-owned drawing-copy layers (`VIEW_*`, `SECTION_*`, `DETAIL_*`,
//! `DETAILMARK_*`, `CUTMARK_*`, compared ASCII case-insensitively) is skipped
//! via the shared `is_model_source_layer` rule. Model-source visibility is the
//! layer-table visibility plus that source-layer rule; a viewport's
//! `layer_overrides` only control sheet display, so a model layer frozen by a
//! `DRAWVIEW` top viewport still yields dimensions. Identical projected
//! geometry is deduplicated across the model rows, and the same
//! `MODEL_ITEM_CAP` applies to every supported type. Curves use the fixed
//! `DRAWSMARTDIM` leader/text anchor; a curve dimension whose generated paper
//! entities fall outside the sheet is skipped as a whole (lines keep the
//! existing `on_sheet` offset fallback) and overlapping leaders are not resolved.
//!
//! When the current selection consists entirely of whole entities on one
//! copy-geometry layer (`VIEW_*`, `SECTION_*` or `DETAIL_*`) of the active
//! sheet and that layer is the viewport's only unfrozen copy layer — or all
//! selected copy layers belong to one `DRAWVIEW ... HIDDEN` pair
//! (`VIEW_<dir>` + `VIEW_HIDDEN_<dir>`, either layer or a selection spanning
//! both) — the dimensions are projected through that viewport's transform and clip (for
//! example the right band of a `DRAWVIEW FRONT` sheet or the detail/section
//! band). Model points, curve normals and axes are first rotated into the
//! selected view's frame with the same `projection_rotation` the `DRAWVIEW`
//! copy uses (flattening the depth to zero) and then mapped by the viewport;
//! `VIEW_TOP`, `SECTION_*` and `DETAIL_*` use the identity rotation because
//! their copies are top-view (model XY) projections. When the selected
//! `VIEW_<dir>` layer was written by `DRAWVIEW ... ROTATE <deg>`, the model
//! points, curve normals and axes are also spun in the paper plane about the
//! view's pre-rotation projected bounds centre (the same angle and centre the
//! committed copy used) before the viewport mapping; that record lives in
//! `Application::drawing_view_rotations` and is persisted in
//! `tables/drawing-view-rotations.json` (minor 99), so a reopened `.ymodel`
//! replays it; an older archive without the table falls back to the unrotated
//! projection. The first-view fallback
//! also uses the identity rotation. Model measurements stay true 3D values
//! (line length, circle diameter, arc radius, ellipse major diameter). A
//! rotated CIRCLE/ARC whose plane is edge-on to the view (its normal has no
//! view-depth component) is skipped; a tilted one is dimensioned at its
//! projected ellipse/elliptical-arc position while keeping the true model
//! diameter/radius. A full source ELLIPSE that faces the view keeps the old
//! major-axis path; a tilted full ELLIPSE is dimensioned at the major axis of
//! its projected ellipse (the larger singular direction of the projected
//! axis matrix) while the value text keeps the true model major diameter;
//! edge-on, partial-ellipse-arc and degenerate ellipses are skipped. Any
//! other selection — model geometry, mixed layers, a sub-element, a foreign
//! document or an unmapped copy layer — falls back to the first supported
//! viewport with the identity rotation.
//! `DRAWSMARTDIM` uses the first supported view for model sources (a tilted
//! full model ellipse reuses the same projected SVD planning) and the copy
//! layer's view for a selected copy row.

use crate::app_drawing::next_transaction_id;
use crate::app_drawing_items::{first_supported_view, normal_faces_view, SupportedView};
use crate::app_drawing_items_tilted_ellipse::plan_tilted_ellipse_dimension;
use crate::app_drawing_sheet::{
    diameter_dimension_entities, ellipse_major_dimension_entities, invalid, line_entity,
    plan_ellipse_major_dimension, radius_dimension_entities, EllipseMajorPlanned,
};
use crate::*;
use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{EntityId, ObjectId, Point3, SemanticGeometry, SpaceId, Transform3};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

/// Most dimensions one `DRAWMODELITEMS` run writes; a document with more visible
/// model items is refused by name instead of being silently truncated.
pub(crate) const MODEL_ITEM_CAP: usize = 64;
/// Paper offset of the dimension line from the source line, in millimetres.
const DIM_OFFSET: f64 = 6.0;

fn rounded(value: f64) -> i64 {
    (value * 1e6).round() as i64
}

/// The rotation of one copy-geometry layer: `VIEW_TOP` keeps the identity
/// frame the top copies were written in, and `SECTION_*`/`DETAIL_*` copies are
/// top-view (model XY) projections with the same identity frame. Every other
/// `VIEW_<direction>` token reuses the `DRAWVIEW` projection rotation for the
/// same direction. Unknown tokens decline so the caller falls back to the
/// first view with the identity.
pub(crate) fn view_layer_rotation(layer_name: &str) -> Option<Transform3> {
    let upper = layer_name.to_ascii_uppercase();
    if let Some(direction) = upper.strip_prefix("VIEW_") {
        if direction == "TOP" {
            return Some(Transform3::identity());
        }
        return crate::app_drawing_view_rotation::projection_rotation(direction);
    }
    if upper.starts_with("SECTION_") || upper.starts_with("DETAIL_") {
        return Some(Transform3::identity());
    }
    None
}

/// Rotate a model point into the selected view's frame and drop the depth,
/// matching the flattened projected copy on the `VIEW_*` layer.
fn flatten_view_point(rotation: &Transform3, point: Point3) -> Point3 {
    let rotated = rotation.apply_point(point);
    Point3 {
        x: rotated.x,
        y: rotated.y,
        z: 0.0,
    }
}

/// Apply the extra in-paper rotation recorded for a `DRAWVIEW ... ROTATE`
/// copy to a projected paper-plane point: the same angle and pre-rotation
/// projected bounds centre the `DRAWVIEW` copy used, in degrees and without
/// any normalisation. `None` returns the point unchanged.
fn rotate_view_point(point: Point3, extra: Option<(f64, (f64, f64))>) -> Point3 {
    let Some((degrees, (center_x, center_y))) = extra else {
        return point;
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = point.x - center_x;
    let dy = point.y - center_y;
    Point3 {
        x: center_x + cos * dx - sin * dy,
        y: center_y + sin * dx + cos * dy,
        z: point.z,
    }
}

/// Apply an extra in-paper rotation to a projected direction vector (no
/// centre translation); the z component is preserved.
pub(crate) fn rotate_view_vector(vector: Point3, extra: Option<(f64, (f64, f64))>) -> Point3 {
    let Some((degrees, _)) = extra else {
        return vector;
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    Point3 {
        x: cos * vector.x - sin * vector.y,
        y: sin * vector.x + cos * vector.y,
        z: vector.z,
    }
}

/// The unique copy-geometry layer a viewport shows (its only unfrozen
/// `VIEW_*`/`SECTION_*`/`DETAIL_*` layer), if any. Used to find a rotation
/// record for the first-view fallback.
fn displayed_copy_layer(
    drawing: &DrawingDatabase,
    overrides: &std::collections::BTreeMap<cad_domain::LayerId, bool>,
) -> Option<cad_domain::LayerId> {
    let unfrozen = |layer: cad_domain::LayerId| !overrides.get(&layer).copied().unwrap_or(false);
    let mut copies = drawing.layers().filter(|layer| {
        crate::app_drawing_items::is_dimension_copy_layer(&layer.name) && unfrozen(layer.id)
    });
    let only = copies.next()?;
    if copies.next().is_some() {
        return None;
    }
    Some(only.id)
}

/// One planned dimension in model-entity order.
enum ModelItem {
    Line {
        start: (f64, f64),
        end: (f64, f64),
        distance: f64,
    },
    Circle {
        center: (f64, f64),
        paper_radius: f64,
        diameter: f64,
    },
    Arc {
        mid: (f64, f64),
        radius: f64,
    },
    Ellipse(EllipseMajorPlanned),
}

/// The dedup key of one projected model item. Each variant keeps the rounded
/// paper-space values that fix the written annotation: line endpoints, circle
/// centre/paper radius, arc centre/paper midpoint/start/sweep, and ellipse
/// paper centre/major endpoint/diameter/ratio.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum ItemKey {
    Line(i64, i64, i64, i64),
    Circle(i64, i64, i64),
    Arc(i64, i64, i64, i64, i64, i64),
    Ellipse(i64, i64, i64, i64, i64, i64),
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

/// Re-base entities produced by a shared `DRAWSMARTDIM` helper onto the running
/// draw-order band. The helpers order their own local pair from 100; here every
/// written paper row continues the same `100 + entities.len()` sequence as the
/// LINE path so multiple curve annotations never share a draw order.
fn push_rebased(entities: &mut Vec<DbEntity>, generated: Vec<DbEntity>) {
    for mut entity in generated {
        entity.draw_order = 100 + entities.len() as i64;
        entities.push(entity);
    }
}

/// True when every paper point of every generated curve-dimension entity lies
/// on the active sheet (`[0, sheet_w] x [0, sheet_h]`). Unknown geometry is
/// rejected conservatively.
fn generated_on_sheet(entities: &[DbEntity], on_sheet: &impl Fn(f64, f64) -> bool) -> bool {
    entities.iter().all(|entity| match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            on_sheet(start.x, start.y) && on_sheet(end.x, end.y)
        }
        SemanticGeometry::Text { position, .. } => on_sheet(position.x, position.y),
        SemanticGeometry::Circle { center, radius, .. }
        | SemanticGeometry::Arc { center, radius, .. } => {
            on_sheet(center.x - radius, center.y - radius)
                && on_sheet(center.x + radius, center.y + radius)
        }
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            ..
        } => {
            let minor = major_axis.x.hypot(major_axis.y) * ratio.abs();
            let half_x = major_axis.x.abs() + minor;
            let half_y = major_axis.y.abs() + minor;
            on_sheet(center.x - half_x, center.y - half_y)
                && on_sheet(center.x + half_x, center.y + half_y)
        }
        _ => false,
    })
}

/// The viewport named by the copy-geometry layers the current selection sits
/// on, when every selected whole entity lies on one copy layer or on both
/// layers of one `DRAWVIEW ... HIDDEN` pair.
///
/// `DRAWVIEW` and `DRAWVIEW STANDARD` write their projected copies as
/// model-space rows on `VIEW_*` layers; `SECTIONVIEW` and `DETAILVIEW` write
/// them on `SECTION_*`/`DETAIL_*` layers. A viewport shows one such copy layer
/// (its only unfrozen copy layer in `layer_overrides`), or the paired
/// `VIEW_<dir>` + `VIEW_HIDDEN_<dir>` layers of a `DRAWVIEW ... HIDDEN` view;
/// the default `MAKEDRAWING` viewport freezes any existing copy layer, so it
/// never matches and the caller falls back to the first supported view. Whole
/// entities only: block members, sub-elements, rows from another document and
/// selections spanning different copy-layer owners all decline. On success the
/// returned rotation is the visible layer's projection rotation (`VIEW_TOP`,
/// `SECTION_*` and `DETAIL_*` identity; other `VIEW_<direction>` tokens the
/// `DRAWVIEW` rotation; a HIDDEN pair uses its visible `VIEW_<dir>` layer).
fn selected_view_viewport<'a>(
    session: &SessionState,
    drawing: &DrawingDatabase,
    command: &Command,
    layout: cad_domain::LayoutId,
    layout_row: &'a cad_db::Layout,
) -> Option<(SupportedView<'a>, Transform3, cad_domain::LayerId)> {
    let refs = session.selection.refs();
    if refs.is_empty() {
        return None;
    }
    let mut selected_layers: Vec<cad_domain::LayerId> = Vec::new();
    for reference in refs {
        if reference.document != command.document
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return None;
        }
        let entity = drawing.entity(reference.entity)?;
        if entity.space != SpaceId::Model && entity.space != SpaceId::Paper(layout) {
            return None;
        }
        let layer = drawing.layer(entity.layer)?;
        if !crate::app_drawing_items::is_dimension_copy_layer(&layer.name) {
            return None;
        }
        if !selected_layers.contains(&entity.layer) {
            selected_layers.push(entity.layer);
        }
    }
    if selected_layers.is_empty() {
        return None;
    }
    let mut resolved: Option<(SupportedView<'a>, crate::app_drawing_view_owner::CopyLayers)> = None;
    for selected_layer in selected_layers {
        let (view, layers) =
            crate::app_drawing_view_owner::copy_layer_view(drawing, layout_row, selected_layer)?;
        match &resolved {
            Some((_, owner)) if *owner == layers => {}
            Some(_) => return None,
            None => resolved = Some((view, layers)),
        }
    }
    let (view, layers) = resolved?;
    let rotation = view_layer_rotation(&drawing.layer(layers.visible)?.name)?;
    Some((view, rotation, layers.visible))
}

impl Application {
    /// `DRAWMODELITEMS`: one derived dimension per visible model item.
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
        let selected = selected_view_viewport(session, &drawing, command, layout, layout_row);
        let ((viewport, _), rotation, extra_rotation) = selected
            .map(|(view, rotation, layer)| {
                let extra = self
                    .drawing_view_rotations
                    .get(&(document_id, layout, layer))
                    .copied();
                (view, rotation, extra)
            })
            .or_else(|| {
                first_supported_view(layout_row).map(|view| {
                    let extra = displayed_copy_layer(&drawing, view.1).and_then(|layer| {
                        self.drawing_view_rotations
                            .get(&(document_id, layout, layer))
                            .copied()
                    });
                    (view, Transform3::identity(), extra)
                })
            })
            .ok_or_else(|| {
                invalid(
                    "drawing.no_view",
                    format!("layout {} has no supported projected view", layout.0),
                )
            })?;
        let to_paper = |view_point: Point3| {
            viewport.model_to_paper(rotate_view_point(view_point, extra_rotation))
        };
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
        let cap_error = |saw_curve: bool| {
            let noun = if saw_curve {
                "model items"
            } else {
                "model lines"
            };
            invalid(
                "drawitem.cap",
                format!(
                    "the active view has more than {MODEL_ITEM_CAP} visible {noun}; \
                     DRAWMODELITEMS refuses rather than silently truncating"
                ),
            )
        };

        let mut seen: std::collections::BTreeSet<ItemKey> = std::collections::BTreeSet::new();
        let mut plans: Vec<ModelItem> = Vec::new();
        let mut saw_curve = false;
        for entity in drawing.entities() {
            if entity.space != SpaceId::Model
                || !visible_layers.contains(&entity.layer)
                || !crate::app_drawing_detail_curves::is_model_source_layer(&drawing, entity.layer)
            {
                continue;
            }
            match &entity.geometry {
                SemanticGeometry::Line { start, end } => {
                    let distance = (end.x - start.x)
                        .hypot(end.y - start.y)
                        .hypot(end.z - start.z);
                    if !(distance.is_finite() && distance > 1e-9) {
                        continue;
                    }
                    let a = to_paper(flatten_view_point(&rotation, *start));
                    let b = to_paper(flatten_view_point(&rotation, *end));
                    if !inside(&a) || !inside(&b) {
                        continue;
                    }
                    let (a_key, b_key) = if (a.x, a.y) <= (b.x, b.y) {
                        ((a.x, a.y), (b.x, b.y))
                    } else {
                        ((b.x, b.y), (a.x, a.y))
                    };
                    let key = ItemKey::Line(
                        rounded(a_key.0),
                        rounded(a_key.1),
                        rounded(b_key.0),
                        rounded(b_key.1),
                    );
                    if !seen.insert(key) {
                        continue;
                    }
                    if plans.len() >= MODEL_ITEM_CAP {
                        return Err(cap_error(saw_curve));
                    }
                    plans.push(ModelItem::Line {
                        start: (a.x, a.y),
                        end: (b.x, b.y),
                        distance,
                    });
                }
                SemanticGeometry::Circle {
                    center,
                    normal,
                    radius,
                } => {
                    saw_curve = true;
                    let (center, normal, radius) = (*center, *normal, *radius);
                    if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
                        continue;
                    }
                    if !(radius.is_finite() && radius > 1e-9) {
                        continue;
                    }
                    let diameter = radius * 2.0;
                    if !(diameter.is_finite() && diameter > 0.0) {
                        continue;
                    }
                    let view_normal = rotation.apply_vector(normal);
                    let normal_len = view_normal.x.hypot(view_normal.y).hypot(view_normal.z);
                    if !(normal_len.is_finite() && normal_len > 1e-12) {
                        continue;
                    }
                    let (nx, ny, nz) = (
                        view_normal.x / normal_len,
                        view_normal.y / normal_len,
                        view_normal.z / normal_len,
                    );
                    // Edge-on plane: the projected image is a line segment.
                    if nz.abs() <= 1e-9 {
                        continue;
                    }
                    if !normal_faces_view(&view_normal) {
                        // Tilted circle: the projection is an ellipse whose
                        // major semi-axis is the true radius `r` in the paper
                        // plane, perpendicular to the paper projection of the
                        // normal, with minor/major ratio `|nz|`.
                        let normal_xy = nx.hypot(ny);
                        if !(normal_xy.is_finite() && normal_xy > 1e-9) {
                            continue;
                        }
                        let major_view = Point3 {
                            x: -radius * ny / normal_xy,
                            y: radius * nx / normal_xy,
                            z: 0.0,
                        };
                        let view_center = flatten_view_point(&rotation, center);
                        let view_center = rotate_view_point(view_center, extra_rotation);
                        let view_major = rotate_view_vector(major_view, extra_rotation);
                        let ratio = nz.abs();
                        // The projected ellipse lies in the paper plane; its
                        // own unit normal is ±Z (the sign follows `nz`), while
                        // `ratio` and `major_view` carry the circle's tilt.
                        let paper_normal = Point3 {
                            x: 0.0,
                            y: 0.0,
                            z: if nz < 0.0 { -1.0 } else { 1.0 },
                        };
                        let Ok(planned) = plan_ellipse_major_dimension(
                            &view_center,
                            &paper_normal,
                            &view_major,
                            ratio,
                            0.0,
                            std::f64::consts::TAU,
                            viewport.as_ref(),
                        ) else {
                            continue;
                        };
                        let paper_center = viewport.model_to_paper(view_center);
                        let key = ItemKey::Ellipse(
                            rounded(paper_center.x),
                            rounded(paper_center.y),
                            rounded(planned.paper_major.0),
                            rounded(planned.paper_major.1),
                            rounded(planned.diameter),
                            rounded(ratio),
                        );
                        if !seen.insert(key) {
                            continue;
                        }
                        if plans.len() >= MODEL_ITEM_CAP {
                            return Err(cap_error(saw_curve));
                        }
                        plans.push(ModelItem::Ellipse(planned));
                        continue;
                    }
                    let view_center = flatten_view_point(&rotation, center);
                    let paper_center = to_paper(view_center);
                    if !inside(&paper_center) {
                        continue;
                    }
                    let radius_edge = to_paper(Point3 {
                        x: view_center.x + radius,
                        y: view_center.y,
                        z: 0.0,
                    });
                    let paper_radius =
                        (radius_edge.x - paper_center.x).hypot(radius_edge.y - paper_center.y);
                    if !(paper_radius.is_finite() && paper_radius > 1e-9) {
                        continue;
                    }
                    let key = ItemKey::Circle(
                        rounded(paper_center.x),
                        rounded(paper_center.y),
                        rounded(paper_radius),
                    );
                    if !seen.insert(key) {
                        continue;
                    }
                    if plans.len() >= MODEL_ITEM_CAP {
                        return Err(cap_error(saw_curve));
                    }
                    plans.push(ModelItem::Circle {
                        center: (paper_center.x, paper_center.y),
                        paper_radius,
                        diameter,
                    });
                }
                SemanticGeometry::Arc {
                    center,
                    normal,
                    radius,
                    start,
                    sweep,
                } => {
                    saw_curve = true;
                    let (center, normal, radius, start, sweep) =
                        (*center, *normal, *radius, *start, *sweep);
                    if !(center.x.is_finite() && center.y.is_finite() && center.z.is_finite()) {
                        continue;
                    }
                    if !(radius.is_finite() && radius > 1e-9) {
                        continue;
                    }
                    if !(start.is_finite() && sweep.is_finite() && sweep.abs() > 1e-12) {
                        continue;
                    }
                    let mid_angle = start + sweep / 2.0;
                    if !mid_angle.is_finite() {
                        continue;
                    }
                    let view_normal = rotation.apply_vector(normal);
                    let normal_len = view_normal.x.hypot(view_normal.y).hypot(view_normal.z);
                    if !(normal_len.is_finite() && normal_len > 1e-12) {
                        continue;
                    }
                    // Edge-on plane: the projected image is a line segment.
                    if (view_normal.z / normal_len).abs() <= 1e-9 {
                        continue;
                    }
                    let view_center = flatten_view_point(&rotation, center);
                    let paper_center = to_paper(view_center);
                    if !inside(&paper_center) {
                        continue;
                    }
                    let mid =
                        crate::app_extended_w9_draw::arc_point(center, normal, radius, mid_angle);
                    let paper_mid = to_paper(flatten_view_point(&rotation, mid));
                    if !inside(&paper_mid) {
                        continue;
                    }
                    let paper_radius =
                        (paper_mid.x - paper_center.x).hypot(paper_mid.y - paper_center.y);
                    if !(paper_radius.is_finite() && paper_radius > 1e-9) {
                        continue;
                    }
                    let key = ItemKey::Arc(
                        rounded(paper_center.x),
                        rounded(paper_center.y),
                        rounded(paper_mid.x),
                        rounded(paper_mid.y),
                        rounded(start),
                        rounded(sweep),
                    );
                    if !seen.insert(key) {
                        continue;
                    }
                    if plans.len() >= MODEL_ITEM_CAP {
                        return Err(cap_error(saw_curve));
                    }
                    plans.push(ModelItem::Arc {
                        mid: (paper_mid.x, paper_mid.y),
                        radius,
                    });
                }
                SemanticGeometry::Ellipse {
                    center,
                    normal,
                    major_axis,
                    ratio,
                    start,
                    sweep,
                } => {
                    saw_curve = true;
                    let view_center =
                        rotate_view_point(flatten_view_point(&rotation, *center), extra_rotation);
                    let view_normal =
                        rotate_view_vector(rotation.apply_vector(*normal), extra_rotation);
                    let view_major =
                        rotate_view_vector(rotation.apply_vector(*major_axis), extra_rotation);
                    let (planned, ratio_key) = if normal_faces_view(&view_normal) {
                        // Facing ellipse: keep the old major-axis path and
                        // the true model ratio verbatim.
                        let Ok(planned) = plan_ellipse_major_dimension(
                            &view_center,
                            &view_normal,
                            &view_major,
                            *ratio,
                            *start,
                            *sweep,
                            viewport.as_ref(),
                        ) else {
                            continue;
                        };
                        (planned, *ratio)
                    } else {
                        let Some((planned, projected_ratio)) = plan_tilted_ellipse_dimension(
                            center,
                            normal,
                            major_axis,
                            *ratio,
                            *start,
                            *sweep,
                            &rotation,
                            extra_rotation,
                            view_center,
                            view_normal,
                            viewport.as_ref(),
                        ) else {
                            continue;
                        };
                        (planned, projected_ratio)
                    };
                    let paper_center = viewport.model_to_paper(view_center);
                    let key = ItemKey::Ellipse(
                        rounded(paper_center.x),
                        rounded(paper_center.y),
                        rounded(planned.paper_major.0),
                        rounded(planned.paper_major.1),
                        rounded(planned.diameter),
                        rounded(ratio_key),
                    );
                    if !seen.insert(key) {
                        continue;
                    }
                    if plans.len() >= MODEL_ITEM_CAP {
                        return Err(cap_error(saw_curve));
                    }
                    plans.push(ModelItem::Ellipse(planned));
                }
                _ => continue,
            }
        }
        if plans.is_empty() {
            let detail = if saw_curve {
                "the active view has no visible model geometry to dimension"
            } else {
                "the active view has no visible model lines to dimension"
            };
            return Err(invalid("drawitem.nothing", detail));
        }

        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut entities: Vec<DbEntity> = Vec::new();
        let (sheet_w, sheet_h) = crate::app_drawing_sheet::sheet_size(&candidate, layout);
        let on_sheet =
            |x: f64, y: f64| (0.0..=sheet_w).contains(&x) && (0.0..=sheet_h).contains(&y);
        let mut written = 0usize;
        for item in plans {
            match item {
                ModelItem::Line {
                    start: (ax, ay),
                    end: (bx, by),
                    distance,
                } => {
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
                    written += 1;
                }
                ModelItem::Circle {
                    center,
                    paper_radius,
                    diameter,
                } => {
                    let generated = diameter_dimension_entities(
                        &mut candidate,
                        layout,
                        center,
                        paper_radius,
                        diameter,
                    );
                    if !generated_on_sheet(&generated, &on_sheet) {
                        continue;
                    }
                    push_rebased(&mut entities, generated);
                    written += 1;
                }
                ModelItem::Arc { mid, radius } => {
                    let generated = radius_dimension_entities(&mut candidate, layout, mid, radius);
                    if !generated_on_sheet(&generated, &on_sheet) {
                        continue;
                    }
                    push_rebased(&mut entities, generated);
                    written += 1;
                }
                ModelItem::Ellipse(planned) => {
                    let (generated, _) =
                        ellipse_major_dimension_entities(&mut candidate, layout, &planned);
                    if !generated_on_sheet(&generated, &on_sheet) {
                        continue;
                    }
                    push_rebased(&mut entities, generated);
                    written += 1;
                }
            }
        }
        if entities.is_empty() {
            let detail = if saw_curve {
                "no visible model geometry could be placed on the sheet"
            } else {
                "no visible model line could be placed on the sheet"
            };
            return Err(invalid("drawitem.nothing", detail));
        }
        let count = written;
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
        let message = if saw_curve {
            format!(
                "DRAWMODELITEMS: wrote {count} dimension(s) on layout {} from the visible model \
                 geometry (static annotations; associative model items are NOT IMPLEMENTED)",
                layout.0
            )
        } else {
            format!(
                "DRAWMODELITEMS: wrote {count} linear dimension(s) on layout {} from the \
                 visible model lines (static annotations; associative model items are NOT \
                 IMPLEMENTED)",
                layout.0
            )
        };
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.model_items".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
