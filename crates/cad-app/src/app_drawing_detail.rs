//! `DETAILVIEW`: one circular, rectangular, polygonal or elliptical detail view
//! of the top-model geometry.
//!
//! `DETAILVIEW cx cy r` copies the top model geometry inside the model-XY
//! circle: LINE/POLYLINE segments are clipped to the disc, CIRCLE/ARC/ELLIPSE/
//! SPLINE curves (ELLIPSE/SPLINE only in the model XY plane) wholly inside the boundary are
//! copied as exact curve entities while the ones crossing or outside are
//! sampled into clipped line segments (approximations reported by
//! `drawing.detail_approx`), and POINTs inside or
//! on the boundary are copied as POINT entities. The clipped paper copies go
//! on a `DETAIL_<id>` layer with a
//! circle border, a second/third paper viewport and a `DETAIL A` sheet label.
//! `DETAILVIEW RECT x1 y1 x2 y2` does the same with
//! an axis-aligned rectangular boundary: the border is four LINEs closing the
//! rectangle. `DETAILVIEW POLY x1 y1 x2 y2 ...` takes a simple closed polygon in
//! input order: the border and marker use one LINE per polygon edge, the
//! viewport and the paper label fit the polygon's axis-aligned bounding box,
//! and every model segment is clipped to the polygon's interior (a concave
//! segment may contribute several copies). `DETAILVIEW ELLIPSE cx cy rx ry
//! [angle-deg]` takes an ellipse (positive semi-axes and an optional rotation
//! about the model +Z axis in counter-clockwise degrees; omitted = 0, the
//! axis-aligned ellipse): the border and marker are one exact ELLIPSE entity
//! centered at `(cx, cy)` whose major axis is rotated by the angle, segments
//! are clipped to the ellipse (rotated and scaled to the unit disc), and the
//! viewport fits the ellipse's rotated axis-aligned bounding box. The copies
//! persist and undo like any drawing geometry (no associative update).
//! The source scan only takes model-space entities on non-copy layers: layer
//! names with the ASCII case-insensitive prefixes `VIEW_`, `SECTION_`,
//! `DETAIL_`, `DETAILMARK_` and `CUTMARK_` (written by earlier `DRAWVIEW`,
//! `SECTIONVIEW` and `DETAILVIEW` runs) are excluded, so view/section/detail
//! copies are never re-copied; ordinary user layers stay model sources.
//!
//! The parent view gets the static detail marker on a separate
//! `DETAILMARK_<n>` layer: for a circle, the boundary CIRCLE at the model center
//! and one paper `A` label just outside the 45° point on its rim; for a
//! rectangle, the four boundary LINEs and the paper `A` label just outside the
//! top-right corner; for an ellipse, the boundary ELLIPSE and the paper `A`
//! label just outside its rotated 45° parameter point. The marker is plain
//! geometry and never moves with the model.
//!
//! Explicit boundaries: rotated rectangles/polygons, rounded, arc, spline and
//! self-intersecting boundaries, associative updates, and detail views taken
//! from a projected side/section view are not implemented.
//! ELLIPSE/SPLINE sources outside the model XY plane are skipped (the exact copies
//! and sampled approximations cover the XY-plane sources only).
//! A `Body3d` source is expanded like `DRAWVIEW` into its deduplicated exact
//! B-rep edges (`app_drawing_view_body::expand_source_with_stats`; `Unavailable` bodies and
//! `Unsupported` edges produce nothing, no display fallback) before the same
//! boundary rules apply.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_sheet::{detail_band_split, layout_view_region, two_band_split};
use crate::app_drawing_view::{clip, fit_transform};
use crate::app_drawing_view_body::push_source_expansion_diagnostics as push_body_diag;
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

/// A detail boundary in model XY: a circle (`cx cy r`), an axis-aligned
/// rectangle (`x1 y1 x2 y2`, lower-left and upper-right corners), a simple
/// closed polygon (`x1 y1 x2 y2 ...`, vertices in input order), or an ellipse
/// (`cx cy rx ry [angle-deg]`, positive semi-axes and an optional rotation).
#[derive(Debug, Clone, PartialEq)]
pub enum DetailViewInput {
    /// Circular boundary: model center and radius, plus an optional scale factor.
    Circle {
        center: [f64; 2],
        radius: f64,
        scale: Option<f64>,
    },
    /// Axis-aligned rectangular boundary: min/max corners and an optional scale.
    Rect {
        min: [f64; 2],
        max: [f64; 2],
        scale: Option<f64>,
    },
    /// Simple closed polygon boundary: at least three model-space vertices in
    /// input order; the last vertex closes back to the first.
    Poly {
        vertices: Vec<[f64; 2]>,
        scale: Option<f64>,
    },
    /// Elliptical boundary: model center, the positive semi-axes along the
    /// ellipse's local X and Y axes, and the rotation of those axes in degrees
    /// (counter-clockwise about the model +Z axis; 0 is axis-aligned).
    Ellipse {
        center: [f64; 2],
        rx: f64,
        ry: f64,
        angle_deg: f64,
        scale: Option<f64>,
    },
}

/// Which boundary grammar produced a detail view (messages and the diagnostic
/// keep the historical circle/rect wording).
#[derive(Debug, Clone, Copy, PartialEq)]
enum DetailShape {
    Circle,
    Rect,
    Poly,
    Ellipse,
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
pub(crate) fn clip_to_disc(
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

/// The parameter interval of `a + t(b - a)` inside the axis-aligned rectangle,
/// `0..=1` clipped (Liang–Barsky). A degenerate segment resolves to `(0, 1)`
/// when its point is inside the rectangle and `None` when it is outside.
fn clip_to_rect(
    a: (f64, f64),
    b: (f64, f64),
    min: (f64, f64),
    max: (f64, f64),
) -> Option<(f64, f64)> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;
    for (p, q) in [
        (-dx, a.0 - min.0),
        (dx, max.0 - a.0),
        (-dy, a.1 - min.1),
        (dy, max.1 - a.1),
    ] {
        if p.abs() <= 1e-18 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 && r > t1 {
            return None;
        }
        if p > 0.0 && r < t0 {
            return None;
        }
        if p < 0.0 {
            t0 = t0.max(r);
        } else if p > 0.0 {
            t1 = t1.min(r);
        }
    }
    (t1 - t0 > 1e-9).then_some((t0, t1))
}

/// The detail boundary the top-model geometry is clipped against.
#[derive(Debug, Clone)]
pub(crate) enum Boundary {
    Circle {
        center: (f64, f64),
        radius: f64,
    },
    Rect {
        min: (f64, f64),
        max: (f64, f64),
    },
    Poly {
        vertices: Vec<[f64; 2]>,
    },
    Ellipse {
        center: (f64, f64),
        rx: f64,
        ry: f64,
        /// Counter-clockwise rotation of the semi-axes about the model +Z
        /// axis, in radians normalised to `[0, 2π)`.
        angle: f64,
    },
}

impl Boundary {
    /// The clipped parameter intervals of one segment that lie inside the
    /// boundary. Circle and rectangle return at most one interval; a polygon
    /// may return several (concave boundaries) or none.
    pub(crate) fn clip_segment(&self, a: (f64, f64), b: (f64, f64)) -> Vec<(f64, f64)> {
        match self {
            Boundary::Circle { center, radius } => {
                clip_to_disc(a, b, *center, *radius).into_iter().collect()
            }
            Boundary::Rect { min, max } => clip_to_rect(a, b, *min, *max).into_iter().collect(),
            Boundary::Poly { vertices } => {
                crate::app_drawing_detail_poly::clip_to_polygon(a, b, vertices)
            }
            Boundary::Ellipse {
                center,
                rx,
                ry,
                angle,
            } => {
                crate::app_drawing_detail_ellipse::clip_to_ellipse(a, b, *center, *rx, *ry, *angle)
                    .into_iter()
                    .collect()
            }
        }
    }

    /// Whether a model-XY point lies inside or on the boundary. Circle and
    /// rectangle accept a boundary point within `1e-9` model units; the ellipse
    /// evaluates its unit-disc form `u² + v² <= 1 + 1e-9`; the polygon reuses
    /// `point_in_or_on_polygon` (strict interior or on an edge).
    pub(crate) fn contains_point(&self, point: (f64, f64)) -> bool {
        match self {
            Boundary::Circle { center, radius } => {
                (point.0 - center.0).hypot(point.1 - center.1) <= radius + 1e-9
            }
            Boundary::Rect { min, max } => {
                (min.0 - 1e-9..=max.0 + 1e-9).contains(&point.0)
                    && (min.1 - 1e-9..=max.1 + 1e-9).contains(&point.1)
            }
            Boundary::Poly { vertices } => {
                crate::app_drawing_detail_poly::point_in_or_on_polygon(point, vertices)
            }
            Boundary::Ellipse {
                center,
                rx,
                ry,
                angle,
            } => crate::app_drawing_detail_ellipse::ellipse_contains_point(
                point, *center, *rx, *ry, *angle,
            ),
        }
    }

    /// The model-space box the detail viewport fits: the circle's bounding
    /// square, the rectangle's own corners, or the polygon's or rotated
    /// ellipse's AABB.
    fn fit_bounds(&self) -> ((f64, f64), (f64, f64)) {
        match self {
            Boundary::Circle { center, radius } => (
                (center.0 - radius, center.1 - radius),
                (center.0 + radius, center.1 + radius),
            ),
            Boundary::Rect { min, max } => (*min, *max),
            Boundary::Poly { vertices } => crate::app_drawing_detail_poly::polygon_bounds(vertices),
            Boundary::Ellipse {
                center,
                rx,
                ry,
                angle,
            } => crate::app_drawing_detail_ellipse::ellipse_bounds(*center, *rx, *ry, *angle),
        }
    }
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
    /// `DETAILVIEW cx cy r` / `DETAILVIEW RECT x1 y1 x2 y2` / `DETAILVIEW POLY
    /// x1 y1 ...` / `DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]`: one circular,
    /// rectangular, polygonal or (optionally rotated) elliptical detail of the
    /// top model geometry.
    pub(crate) fn detail_view(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::DetailView(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "drawing.detail_payload",
                    "DETAILVIEW takes a DetailViewInput circle, rect, poly or ellipse payload",
                ))
            }
        };
        let scale = crate::app_drawing_detail_curves::detail_scale(&input)?;
        let SpaceId::Paper(layout_id) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "DETAILVIEW adds a view to the active paper sheet; switch to a sheet first",
            ));
        };
        let (boundary, shape) = match &input {
            DetailViewInput::Circle { center, radius, .. } => {
                let [cx, cy] = *center;
                let radius = *radius;
                if !(cx.is_finite() && cy.is_finite()) {
                    return Err(invalid(
                        "drawing.detail_center",
                        "DETAILVIEW needs finite model coordinates",
                    ));
                }
                if !(radius.is_finite() && radius > 0.0 && radius <= 10_000.0) {
                    return Err(invalid(
                        "drawing.detail_radius",
                        "DETAILVIEW needs a positive radius of at most 10000 model units",
                    ));
                }
                (
                    Boundary::Circle {
                        center: (cx, cy),
                        radius,
                    },
                    DetailShape::Circle,
                )
            }
            DetailViewInput::Rect { min, max, .. } => {
                let [x1, y1] = *min;
                let [x2, y2] = *max;
                let finite = x1.is_finite()
                    && y1.is_finite()
                    && x2.is_finite()
                    && y2.is_finite()
                    && (x2 - x1).is_finite()
                    && (y2 - y1).is_finite();
                if !(finite && x2 - x1 > 1e-9 && y2 - y1 > 1e-9) {
                    return Err(invalid(
                        "drawing.detail_rect",
                        "DETAILVIEW RECT needs finite model coordinates with x1 < x2 and y1 < y2",
                    ));
                }
                (
                    Boundary::Rect {
                        min: (x1, y1),
                        max: (x2, y2),
                    },
                    DetailShape::Rect,
                )
            }
            DetailViewInput::Poly { vertices, .. } => {
                if let Err(reason) = crate::app_drawing_detail_poly::validate_polygon(vertices) {
                    return Err(invalid(
                        "drawing.detail_poly",
                        format!("the detail boundary is not a simple polygon ({reason})"),
                    ));
                }
                (
                    Boundary::Poly {
                        vertices: vertices.clone(),
                    },
                    DetailShape::Poly,
                )
            }
            DetailViewInput::Ellipse {
                center,
                rx,
                ry,
                angle_deg,
                ..
            } => {
                let [cx, cy] = *center;
                let (rx, ry) = (*rx, *ry);
                let angle_deg = *angle_deg;
                if !(cx.is_finite() && cy.is_finite()) {
                    return Err(invalid(
                        "drawing.detail_center",
                        "DETAILVIEW needs finite model coordinates",
                    ));
                }
                if !(rx.is_finite()
                    && ry.is_finite()
                    && rx > 0.0
                    && ry > 0.0
                    && rx <= 10_000.0
                    && ry <= 10_000.0)
                {
                    return Err(invalid(
                        "drawing.detail_ellipse",
                        "DETAILVIEW ELLIPSE needs positive semi-axes of at most 10000 model units",
                    ));
                }
                if !angle_deg.is_finite() {
                    return Err(invalid(
                        "drawing.detail_ellipse",
                        "DETAILVIEW ELLIPSE needs a finite rotation angle in degrees",
                    ));
                }
                // Normalise to one counter-clockwise turn so 360° is exactly
                // the axis-aligned ellipse and -30° equals 330°.
                let angle = angle_deg.rem_euclid(360.0).to_radians();
                (
                    Boundary::Ellipse {
                        center: (cx, cy),
                        rx,
                        ry,
                        angle,
                    },
                    DetailShape::Ellipse,
                )
            }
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
                "DETAILVIEW needs an existing sheet view; run MAKEDRAWING first",
            ));
        }
        if layout.viewports.len() >= 3 {
            return Err(invalid(
                "drawing.detail_limit",
                "this sheet already has three views; one detail view is the limit",
            ));
        }
        let mut copies = crate::app_drawing_detail_curves::Copies::default();
        let expansion_stats =
            crate::app_drawing_detail_body::add_model_sources(&drawing, &boundary, &mut copies);
        if copies.is_empty() {
            let kind = match shape {
                DetailShape::Circle => "circle",
                DetailShape::Rect => "rectangle",
                DetailShape::Poly => "polygon",
                DetailShape::Ellipse => "ellipse",
            };
            return Err(invalid(
                "drawing.detail_empty",
                format!(
                    "the detail {kind} contains no model \
                     LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT geometry"
                ),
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
            .segments
            .iter()
            .map(|(a, b)| {
                let id = candidate.allocate_entity_id();
                line(id, detail_layer, *a, *b, 0)
            })
            .collect();
        for position in &copies.points {
            let id = candidate.allocate_entity_id();
            entities.push(crate::app_drawing_detail_curves::point_entity(
                id,
                detail_layer,
                *position,
            ));
        }
        for geometry in &copies.exact {
            let id = candidate.allocate_entity_id();
            if let Some(curve) =
                crate::app_drawing_detail_curves::exact_entity(id, detail_layer, geometry)
            {
                entities.push(curve);
            }
        }
        match &boundary {
            Boundary::Circle {
                center: (cx, cy),
                radius,
            } => {
                let circle_id = candidate.allocate_entity_id();
                entities.push(circle(circle_id, detail_layer, (*cx, *cy), *radius));
            }
            Boundary::Rect { min, max } => {
                let corners = [
                    (min.0, min.1),
                    (max.0, min.1),
                    (max.0, max.1),
                    (min.0, max.1),
                ];
                for index in 0..4 {
                    let id = candidate.allocate_entity_id();
                    entities.push(line(
                        id,
                        detail_layer,
                        corners[index],
                        corners[(index + 1) % 4],
                        0,
                    ));
                }
            }
            Boundary::Poly { vertices } => {
                let count = vertices.len();
                for index in 0..count {
                    let a = vertices[index];
                    let b = vertices[(index + 1) % count];
                    let id = candidate.allocate_entity_id();
                    entities.push(line(id, detail_layer, (a[0], a[1]), (b[0], b[1]), 0));
                }
            }
            Boundary::Ellipse {
                center: (cx, cy),
                rx,
                ry,
                angle,
            } => {
                let id = candidate.allocate_entity_id();
                entities.push(crate::app_drawing_detail_ellipse::ellipse(
                    id,
                    detail_layer,
                    (*cx, *cy),
                    *rx,
                    *ry,
                    *angle,
                ));
            }
        }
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
                viewports[1].model_to_paper =
                    fit_transform(min, max, (right_min, second_top), (max_x, max_y));
            }
            viewports[1].layer_overrides.insert(detail_layer, true);
            ((right_min, min_y), (max_x, second_bottom))
        };
        // The parent viewport keeps `mark_layer` visible (no override); every
        // existing non-parent viewport freezes it.
        for viewport in viewports.iter_mut().skip(1) {
            viewport.layer_overrides.insert(mark_layer, true);
        }
        // Parent-view detail marker: the boundary itself (CIRCLE at the model
        // center, four LINEs closing the rectangle, one LINE per polygon edge,
        // or one ELLIPSE) plus one paper `A` label just outside the 45° rim
        // point (circle, and the ellipse's rotated 45° parameter point), the
        // top-right corner (rectangle) or the AABB top-right corner (polygon),
        // projected through the parent viewport's recomputed transform.
        let diagonal = std::f64::consts::FRAC_1_SQRT_2;
        let anchor = match &boundary {
            Boundary::Circle {
                center: (cx, cy),
                radius,
            } => {
                let mut mark_circle = circle(
                    candidate.allocate_entity_id(),
                    mark_layer,
                    (*cx, *cy),
                    *radius,
                );
                mark_circle.draw_order = DETAILMARK_ORDER;
                entities.push(mark_circle);
                (*cx + *radius * diagonal, *cy + *radius * diagonal)
            }
            Boundary::Rect { min, max } => {
                let corners = [
                    (min.0, min.1),
                    (max.0, min.1),
                    (max.0, max.1),
                    (min.0, max.1),
                ];
                for index in 0..4 {
                    let id = candidate.allocate_entity_id();
                    let mut edge =
                        line(id, mark_layer, corners[index], corners[(index + 1) % 4], 0);
                    edge.draw_order = DETAILMARK_ORDER + index as i64;
                    entities.push(edge);
                }
                (max.0, max.1)
            }
            Boundary::Poly { vertices } => {
                let count = vertices.len();
                for index in 0..count {
                    let a = vertices[index];
                    let b = vertices[(index + 1) % count];
                    let id = candidate.allocate_entity_id();
                    let mut edge = line(id, mark_layer, (a[0], a[1]), (b[0], b[1]), 0);
                    edge.draw_order = DETAILMARK_ORDER + index as i64;
                    entities.push(edge);
                }
                let ((_, _), (max_x, max_y)) =
                    crate::app_drawing_detail_poly::polygon_bounds(vertices);
                (max_x, max_y)
            }
            Boundary::Ellipse {
                center,
                rx,
                ry,
                angle,
            } => {
                let mut mark_ellipse = crate::app_drawing_detail_ellipse::ellipse(
                    candidate.allocate_entity_id(),
                    mark_layer,
                    *center,
                    *rx,
                    *ry,
                    *angle,
                );
                mark_ellipse.draw_order = DETAILMARK_ORDER;
                entities.push(mark_ellipse);
                crate::app_drawing_detail_ellipse::ellipse_marker_anchor(*center, *rx, *ry, *angle)
            }
        };
        if let Some(transform) = viewports[0].model_to_paper.inverse() {
            let mapped = transform.apply_point(Point3 {
                x: anchor.0,
                y: anchor.1,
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
        let (fit_min, fit_max) = boundary.fit_bounds();
        viewports.push(PaperViewport {
            clip: clip(detail_min, detail_max),
            model_to_paper: crate::app_drawing_detail_curves::detail_fit_transform(
                (fit_min, fit_max),
                (detail_min, detail_max),
                scale,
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
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.detail_created".into(),
            message: match shape {
                DetailShape::Rect => format!(
                    "DETAILVIEW RECT: added a {layer_name} detail view ({detail_rows} rows) \
                     from the top model projected into the rectangle and a {mark_name} parent \
                     detail marker ({} rows: boundary rectangle and A label); rotated or \
                     rounded boundaries, side-view details and associative updates are NOT \
                     IMPLEMENTED",
                    entities.len() - detail_rows
                ),
                DetailShape::Poly => format!(
                    "DETAILVIEW POLY: added a {layer_name} detail view ({detail_rows} rows) \
                     from the top model projected into the polygon and a {mark_name} parent \
                     detail marker ({} rows: boundary polygon and A label); rounded or arc \
                     boundaries, side-view details and associative updates are NOT \
                     IMPLEMENTED",
                    entities.len() - detail_rows
                ),
                DetailShape::Ellipse => format!(
                    "DETAILVIEW ELLIPSE: added a {layer_name} detail view ({detail_rows} \
                     rows) from the top model projected into the ellipse and a {mark_name} \
                     parent detail marker ({} rows: boundary ellipse and A label); side-view \
                     details and associative updates are NOT IMPLEMENTED",
                    entities.len() - detail_rows
                ),
                DetailShape::Circle => format!(
                    "DETAILVIEW: added a {layer_name} detail view ({detail_rows} rows) from the \
                     top model projected into the circle and a {mark_name} parent detail marker \
                     ({} rows: boundary circle and A label); non-circular boundaries, side-view \
                     details and associative updates are NOT IMPLEMENTED",
                    entities.len() - detail_rows
                ),
            },
        }];
        if copies.curves > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "drawing.detail_approx".into(),
                message: format!(
                    "DETAILVIEW: copied {} CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped \
                     line-segment approximations",
                    copies.curves
                ),
            });
        }
        push_body_diag(&mut diagnostics, "DETAILVIEW", expansion_stats);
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
