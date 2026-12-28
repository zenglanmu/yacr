//! `SECTIONVIEW`: one planar section of a single body, drawn as paper geometry.
//!
//! A `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`
//! cut line (model XY, axis-aligned) is the cutting plane of a section view. The bounded slice
//! sections **one axis-aligned body's display bounds**: the plane must cross
//! the body, and the view is the resulting rectangle (horizontal span of the
//! body perpendicular to the cut, vertical = Z) with a bounded parallel hatch.
//! The optional `ANGLE <deg>` sets the hatch direction in degrees; the angle is
//! normalized to `[0, 180)` (a direction and the same direction + 180° are the
//! same line family). The optional `SCALE <factor>` multiplies the hatch
//! spacing (`None` = 1.0, and only 1.0 keeps the historical 45° hatch
//! coordinates exactly). Omitting the angle or giving 45 with scale 1 keeps
//! the historical 45° hatch coordinates bit-for-bit. The optional
//! `VIEWSCALE <factor>` enlarges the section view on paper by `factor` about
//! the paper centre of its viewport clip: the stored paper->model linear part
//! is divided by `factor` and the paper centre maps to the same model anchor
//! (`None` or 1.0 keeps the automatic fit transform bit-for-bit). It changes
//! only the section viewport's `model_to_paper` transform, never the section
//! rectangle, hatch, label or parent cut marker. The rectangle and hatch
//! are ordinary model entities on a `SECTION_<n>` layer plus a second paper
//! viewport, so they persist and undo like any drawing geometry. The parent
//! view gets the static cut marker on a separate `CUTMARK_<n>` layer: the
//! extended cut line, two V arrowheads that point in the viewing direction,
//! and two paper labels projected from the cut ends. Both the `SECTION <L>-<L>`
//! label and the two cut-end labels use the next free section letter: every
//! `SECTION_<n>` layer in the document (all sheets) counts as one existing
//! section, so the first section is `SECTION A-A` and a later sheet does not
//! restart the sequence (`SECTION B-B`). A document whose 26 letters A-Z are
//! already used is refused with `drawing.section_letter`. The marker is plain
//! geometry and never moves with the model.
//!
//! Explicit boundaries: stepped/offset and partial sections, hollow-cavity
//! sections, and associative updates are not implemented; the hatch is a fixed
//! line pattern capped at `HATCH_CAP` lines, not a hatch object. When more
//! hatch lines remain than the cap allows, the first `HATCH_CAP` lines are
//! drawn and the command adds a `drawing.section_hatch_truncated` diagnostic
//! after the `drawing.section_created` one.
//!
//! On a sheet that already carries one projected view (top + side), the
//! section joins the right column as a third viewport: the existing second
//! viewport keeps the right-top band, re-fitted from its own visible layers,
//! and the section takes the right-bottom band. A sheet with three or more
//! existing viewports is refused with `drawing.section_limit`; the historical
//! single-viewport layout (top + the full right band) is unchanged.

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_drawing_sheet::{detail_band_split, layout_view_region, two_band_split};
use crate::app_drawing_view::{clip, fit_transform};
use crate::*;

use cad_db::{
    DbEntity, DrawingDatabase, Layer, LayerAttributes, LayerRow, Layout, LayoutRow, PaperViewport,
};
use cad_domain::{
    EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TextAlignH, TextAlignV,
    TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};
use cad_history::{drawing_patch, layer_patch, layout_patch, DrawingPatch, DrawingUndoRecord};

const HATCH_CAP: usize = 40;
/// Largest accepted `SECTIONVIEW ... SCALE <factor>` hatch spacing factor,
/// the same bound as `DRAWVIEW ... SCALE <factor>`.
pub const SECTION_HATCH_SCALE_MAX: f64 = 1000.0;
/// Desired extension of the cut line past each input endpoint (model units).
/// The extension is clamped to the original model XY bounds, so a cut ending on
/// a model bound is not extended and the marker never grows `model_bounds`.
const CUT_EXTEND: f64 = 6.0;
/// Length of one leg of the V-shaped view-direction arrowhead (model units).
const CUT_ARROW_LENGTH: f64 = 6.0;
/// Half of the V arrowhead opening (15°, so the two legs span 30°).
const CUT_ARROW_HALF_ANGLE: f64 = std::f64::consts::PI / 12.0;
/// Paper offset of each section-letter label past the projected cut-line end (mm).
const CUT_LABEL_OFFSET: f64 = 2.0;
/// Draw-order band of the parent cut marker: model rows `6100..=6104`, paper
/// labels `6110..=6111` (clear of the section rows at `6000+index`).
const CUTMARK_MODEL_ORDER: i64 = 6100;
const CUTMARK_LABEL_ORDER: i64 = 6110;

/// A straight section cut line in model coordinates (`x1 y1 x2 y2`) plus an
/// optional hatch angle in degrees (`None` = the historical 45° hatch), an
/// optional hatch spacing scale factor (`None` = 1.0) and an optional section
/// view scale factor (`None` = the automatic fit, 1.0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionViewInput {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub hatch_angle_deg: Option<f64>,
    pub hatch_scale: Option<f64>,
    pub view_scale: Option<f64>,
}

/// Normalize a hatch angle in degrees to `[0, 180)`: a hatch direction and the
/// same direction turned by 180° are the same line family, so `-30` and `150`
/// normalize to `150` and `180` normalizes to `0`.
pub(crate) fn normalized_hatch_angle(angle: f64) -> f64 {
    let normalized = angle.rem_euclid(180.0);
    if normalized == 0.0 || normalized >= 180.0 {
        0.0
    } else {
        normalized
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The next free section label letter for this document: every `SECTION_<n>`
/// copy layer in every layout counts as one existing section view (new sheets
/// do not restart the sequence). None = `A` (the historical first section),
/// one = `B`, and so on up to `Z`; a document with all 26 letters already used
/// is a named error.
fn next_section_letter(drawing: &DrawingDatabase) -> CadResult<char> {
    let count = drawing
        .layers()
        .filter(|layer| layer.name.to_ascii_uppercase().starts_with("SECTION_"))
        .count();
    if count > 25 {
        return Err(invalid(
            "drawing.section_letter",
            "this document already has 26 section labels; the section letter limit is A-Z",
        ));
    }
    Ok((b'A' + count as u8) as char)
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

/// The layers one viewport shows (its `layer_overrides` freeze everything else).
fn own_layers(drawing: &DrawingDatabase, viewport: &PaperViewport) -> Vec<LayerId> {
    drawing
        .layers()
        .filter(|layer| !viewport.layer_overrides.contains_key(&layer.id))
        .map(|layer| layer.id)
        .collect()
}

/// The model-space box of the copy geometry on one existing viewport's own
/// layers, used to re-fit it into the right-top band. Mirrors the second-view
/// refit of `DETAILVIEW` (lines, polylines, circles/arcs and points).
fn viewport_bounds(entities: &[DbEntity]) -> Option<(Point3, Point3)> {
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

/// Clip the hatch line `normal · p = offset` against the section rectangle.
/// `direction` is the unit line direction `(cos θ, sin θ)` and `normal` is
/// `(-sin θ, cos θ)`. Returns the endpoints of the inside span when it is
/// longer than the 1e-9 degeneracy tolerance.
fn clip_hatch_segment(
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    direction: (f64, f64),
    normal: (f64, f64),
    offset: f64,
) -> Option<((f64, f64), (f64, f64))> {
    let mut low = f64::NEG_INFINITY;
    let mut high = f64::INFINITY;
    for (anchor, dir, min, max) in [
        (offset * normal.0, direction.0, x0, x1),
        (offset * normal.1, direction.1, y0, y1),
    ] {
        if dir.abs() < 1e-12 {
            if anchor < min || anchor > max {
                return None;
            }
        } else {
            let first = (min - anchor) / dir;
            let second = (max - anchor) / dir;
            low = low.max(first.min(second));
            high = high.min(first.max(second));
        }
    }
    if high - low <= 1e-9 {
        return None;
    }
    let point = |t: f64| {
        (
            offset * normal.0 + t * direction.0,
            offset * normal.1 + t * direction.1,
        )
    };
    Some((point(low), point(high)))
}

/// The section outline plus its bounded parallel hatch, and whether the hatch
/// hit `HATCH_CAP` while more hatch lines remained.
struct SectionGeometry {
    entities: Vec<DbEntity>,
    truncated: bool,
}

/// The outline plus a bounded parallel hatch inside it at `angle_deg` (already
/// normalized to `[0, 180)`) with spacing multiplied by `scale` (validated by
/// the caller: finite, positive and at most `SECTION_HATCH_SCALE_MAX`).
///
/// `truncated` is `true` exactly when the loop stopped because `HATCH_CAP`
/// hatch lines were already drawn while the next candidate offset still lies
/// inside the section rectangle; the first `HATCH_CAP` hatch lines are kept so
/// geometry is unchanged.
fn section_geometry(
    layer: LayerId,
    horizontal: (f64, f64),
    vertical: (f64, f64),
    angle_deg: f64,
    scale: f64,
) -> SectionGeometry {
    let (x0, x1) = horizontal;
    let (y0, y1) = vertical;
    let mut segments: Vec<((f64, f64), (f64, f64))> = vec![
        ((x0, y0), (x1, y0)),
        ((x1, y0), (x1, y1)),
        ((x1, y1), (x0, y1)),
        ((x0, y1), (x0, y0)),
    ];
    let mut truncated = false;
    let spacing = (x1 - x0).max(y1 - y0) / 8.0;
    if spacing > 1e-9 {
        if angle_deg == 45.0 && scale == 1.0 {
            // Historical 45° hatch: the lines `y = x + c` have normal distance
            // `spacing / sqrt(2)` and step by `spacing` in `c`. Kept verbatim
            // so the default section view (omitted or `ANGLE 45`) draws the
            // exact same coordinates as before.
            let mut c = y0 - x1;
            loop {
                if segments.len() >= HATCH_CAP + 4 {
                    truncated = c <= y1 - x0;
                    break;
                }
                if c > y1 - x0 {
                    break;
                }
                let start = x0.max(y0 - c);
                let end = x1.min(y1 - c);
                if end - start > 1e-9 {
                    segments.push(((start, start + c), (end, end + c)));
                }
                c += spacing;
            }
        } else {
            let theta = angle_deg.to_radians();
            let mut direction = (theta.cos(), theta.sin());
            if direction.0.abs() < 1e-12 {
                direction.0 = 0.0;
            }
            if direction.1.abs() < 1e-12 {
                direction.1 = 0.0;
            }
            let normal = (-direction.1, direction.0);
            // The legacy 45° family has normal spacing `spacing / sqrt(2)`;
            // use the same normal step for every angle, multiplied by the
            // hatch scale factor.
            let step = spacing / std::f64::consts::SQRT_2 * scale;
            let mut offset_low = f64::INFINITY;
            let mut offset_high = f64::NEG_INFINITY;
            for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
                let offset = normal.0 * x + normal.1 * y;
                offset_low = offset_low.min(offset);
                offset_high = offset_high.max(offset);
            }
            let mut offset = offset_low;
            loop {
                if segments.len() >= HATCH_CAP + 4 {
                    truncated = offset <= offset_high;
                    break;
                }
                if offset > offset_high {
                    break;
                }
                if let Some((a, b)) = clip_hatch_segment(x0, x1, y0, y1, direction, normal, offset)
                {
                    segments.push((a, b));
                }
                offset += step;
            }
        }
    }
    SectionGeometry {
        entities: segments
            .into_iter()
            .map(|(a, b)| line(EntityId(0), layer, a, b, 0))
            .collect(),
        truncated,
    }
}

/// The parent-view cut marker in model XY: the extended cut line and two V
/// arrowheads, plus the two extended ends and whether the cut runs along X.
struct CutMarker {
    segments: Vec<((f64, f64), (f64, f64))>,
    ends: [(f64, f64); 2],
    along_x: bool,
}

/// Append the two LINEs of a V arrowhead whose apex is `tip` and whose legs
/// open away from the unit viewing `direction` by ±`CUT_ARROW_HALF_ANGLE`.
fn arrow_segments(
    segments: &mut Vec<((f64, f64), (f64, f64))>,
    tip: (f64, f64),
    direction: (f64, f64),
) {
    let (nx, ny) = direction;
    let (px, py) = (-ny, nx);
    let cos = CUT_ARROW_HALF_ANGLE.cos();
    let sin = CUT_ARROW_HALF_ANGLE.sin();
    for sign in [-1.0, 1.0] {
        let vx = -CUT_ARROW_LENGTH * (cos * nx + sign * sin * px);
        let vy = -CUT_ARROW_LENGTH * (cos * ny + sign * sin * py);
        segments.push((tip, (tip.0 + vx, tip.1 + vy)));
    }
}

/// Build the parent-view marker for an axis-aligned straight cut. Both ends
/// extend outward by `CUT_EXTEND`, clamped to the original model XY bounds.
/// An X-axis cut looks along +Y and a Y-axis cut looks along +X: the axes the
/// section view keeps perpendicular to the cut line in `section_extents`.
fn cut_marker(input: &SectionViewInput, model_min: Point3, model_max: Point3) -> Option<CutMarker> {
    let tolerance = 1e-6;
    let dx = (input.end[0] - input.start[0]).abs();
    let dy = (input.end[1] - input.start[1]).abs();
    if dy <= tolerance && dx > tolerance {
        // Along X at y = constant; the section view shows model X × Z.
        let y = (input.start[1] + input.end[1]) * 0.5;
        let low = input.start[0].min(input.end[0]);
        let high = input.start[0].max(input.end[0]);
        let low = low - CUT_EXTEND.min((low - model_min.x).max(0.0));
        let high = high + CUT_EXTEND.min((model_max.x - high).max(0.0));
        let ends = [(low, y), (high, y)];
        let direction = (0.0, 1.0);
        let mut segments = vec![(ends[0], ends[1])];
        arrow_segments(&mut segments, ends[0], direction);
        arrow_segments(&mut segments, ends[1], direction);
        Some(CutMarker {
            segments,
            ends,
            along_x: true,
        })
    } else if dx <= tolerance && dy > tolerance {
        // Along Y at x = constant; the section view shows model Y × Z.
        let x = (input.start[0] + input.end[0]) * 0.5;
        let low = input.start[1].min(input.end[1]);
        let high = input.start[1].max(input.end[1]);
        let low = low - CUT_EXTEND.min((low - model_min.y).max(0.0));
        let high = high + CUT_EXTEND.min((model_max.y - high).max(0.0));
        let ends = [(x, low), (x, high)];
        let direction = (1.0, 0.0);
        let mut segments = vec![(ends[0], ends[1])];
        arrow_segments(&mut segments, ends[0], direction);
        arrow_segments(&mut segments, ends[1], direction);
        Some(CutMarker {
            segments,
            ends,
            along_x: false,
        })
    } else {
        None
    }
}

impl Application {
    /// `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>] [VIEWSCALE <factor>]`:
    /// one planar section of the single body.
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
                    "SECTIONVIEW takes a SectionView { start, end, hatch_angle_deg, hatch_scale, view_scale } payload",
                ))
            }
        };
        let hatch_angle = match input.hatch_angle_deg {
            Some(angle) if angle.is_finite() => normalized_hatch_angle(angle),
            Some(_) => {
                return Err(invalid(
                    "drawing.section_argument",
                    "the section hatch angle must be a finite number of degrees",
                ))
            }
            None => 45.0,
        };
        let hatch_scale = match input.hatch_scale {
            Some(scale) if scale.is_finite() && scale > 0.0 && scale <= SECTION_HATCH_SCALE_MAX => {
                scale
            }
            Some(scale) => {
                return Err(invalid(
                    "drawing.section_argument",
                    format!(
                        "the section hatch scale must be finite, greater than 0 and at most \
                         {SECTION_HATCH_SCALE_MAX}; got {scale}"
                    ),
                ))
            }
            None => 1.0,
        };
        let view_scale = match input.view_scale {
            Some(scale) if scale.is_finite() && scale > 0.0 && scale <= SECTION_HATCH_SCALE_MAX => {
                scale
            }
            Some(scale) => {
                return Err(invalid(
                    "drawing.section_argument",
                    format!(
                        "the section view scale must be finite, greater than 0 and at most \
                         {SECTION_HATCH_SCALE_MAX}; got {scale}"
                    ),
                ))
            }
            None => 1.0,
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
        if layout.viewports.len() > 2 {
            return Err(invalid(
                "drawing.section_limit",
                "this build places a section view beside at most one projected view",
            ));
        }
        // Sections are lettered document-wide: `SECTION_` layers on any sheet
        // count, so a new sheet continues the sequence instead of restarting.
        let letter = next_section_letter(&drawing)?;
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
        let region = layout_view_region(&drawing, layout_id);
        let ((min_x, min_y), (max_x, max_y)) = region;
        let (left_max, right_min) = two_band_split(region);
        // The top of the section band: the region top in the historical
        // single-viewport layout, or the right-bottom band when an existing
        // second viewport keeps the right-top band. `second_top` is that upper
        // band's lower edge; `None` leaves the historical layout untouched.
        let (section_band_top, second_top) = if layout.viewports.len() == 2 {
            let (lower_max_y, upper_min_y) = detail_band_split(region);
            (lower_max_y, Some(upper_min_y))
        } else {
            (max_y, None)
        };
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
        let mark_layer = LayerId(section_layer.0 + 1);
        let mark_name = format!("CUTMARK_{}", mark_layer.0);
        let mark_row = LayerRow {
            layer: Layer {
                id: mark_layer,
                name: mark_name.clone(),
                visible: true,
            },
            attributes: LayerAttributes::default(),
        };
        let Some(marker) = cut_marker(&input, model_min, model_max) else {
            return Err(invalid(
                "drawing.section_miss",
                "the cut line must be axis-aligned and cross the body (a straight X or Y cut \
                 inside the body footprint, with non-zero height)",
            ));
        };
        let SectionGeometry {
            mut entities,
            truncated,
        } = section_geometry(
            section_layer,
            horizontal,
            vertical,
            hatch_angle,
            hatch_scale,
        );
        let label_id = candidate.allocate_entity_id();
        let section_label = format!("SECTION {letter}-{letter}");
        entities.push(label(
            label_id,
            layout_id,
            (left_max + 14.0, section_band_top + 3.0),
            &section_label,
        ));
        for (index, entity) in entities.iter_mut().enumerate() {
            entity.id = candidate.allocate_entity_id();
            entity.object.id = ObjectId(entity.id.0);
            entity.draw_order = 6000 + index as i64;
        }
        let section_rows = entities.len();
        let mut viewports = layout.viewports.clone();
        viewports[0].clip = clip((min_x, min_y), (left_max, max_y));
        viewports[0].model_to_paper =
            fit_transform(model_min, model_max, (min_x, min_y), (left_max, max_y));
        viewports[0].layer_overrides.insert(section_layer, true);
        if let Some(second_top) = second_top {
            // The existing second viewport keeps the right-top band, re-fitted
            // from its own visible copy geometry; the section takes the lower
            // band. Its layer overrides are preserved and freeze the new
            // section and cut-marker layers.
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
            if let Some((min, max)) = viewport_bounds(&second_entities) {
                viewports[1].clip = clip((right_min, second_top), (max_x, max_y));
                viewports[1].model_to_paper =
                    fit_transform(min, max, (right_min, second_top), (max_x, max_y));
            }
            viewports[1].layer_overrides.insert(section_layer, true);
            viewports[1].layer_overrides.insert(mark_layer, true);
        }
        // The parent viewport keeps `mark_layer` visible: it is not inserted in
        // `viewports[0].layer_overrides`. The marker is model geometry (cut line
        // + arrows) plus paper labels, all added to this one transaction.
        for (index, (a, b)) in marker.segments.into_iter().enumerate() {
            let id = candidate.allocate_entity_id();
            entities.push(line(
                id,
                mark_layer,
                a,
                b,
                CUTMARK_MODEL_ORDER + index as i64,
            ));
        }
        if let Some(paper) = viewports[0].model_to_paper.inverse() {
            let marker_label = letter.to_string();
            for (index, end) in marker.ends.into_iter().enumerate() {
                let mapped = paper.apply_point(Point3 {
                    x: end.0,
                    y: end.1,
                    z: 0.0,
                });
                let outward = if index == 0 {
                    -CUT_LABEL_OFFSET
                } else {
                    CUT_LABEL_OFFSET
                };
                let position = if marker.along_x {
                    (mapped.x + outward, mapped.y)
                } else {
                    (mapped.x, mapped.y + outward)
                };
                let id = candidate.allocate_entity_id();
                let mut text = label(id, layout_id, position, &marker_label);
                text.layer = mark_layer;
                text.draw_order = CUTMARK_LABEL_ORDER + index as i64;
                entities.push(text);
            }
        }
        let mut section_overrides = std::collections::BTreeMap::new();
        for layer in candidate.layers() {
            section_overrides.insert(layer.id, true);
        }
        // `mark_layer` is not installed in `candidate` yet, so the section
        // viewport freezes it explicitly: a section view shows only the
        // `SECTION_<id>` rows, never the parent cut marker.
        section_overrides.insert(mark_layer, true);
        let section_transform = fit_transform(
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
            (right_min, min_y),
            (max_x, section_band_top),
        );
        let view_center = ((right_min + max_x) * 0.5, (min_y + section_band_top) * 0.5);
        let section_transform = crate::app_drawing_detail_curves::scale_detail_transform(
            section_transform,
            view_scale,
            view_center,
        );
        viewports.push(PaperViewport {
            clip: clip((right_min, min_y), (max_x, section_band_top)),
            model_to_paper: section_transform,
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
            &[section_layer, mark_layer],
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
                &[
                    (section_layer, Some(layer_row.clone())),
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
                label: "sectionview".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches: vec![
                    layer_patch(section_layer, None, Some(layer_row)),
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
            code: "drawing.section_created".into(),
            message: format!(
                "SECTIONVIEW: added a {layer_name} section view ({section_rows} rows, hatch \
                 {hatch_angle} deg, scale {hatch_scale}) from the display bounds of one \
                 body and a {mark_name} \
                 parent cut marker ({} rows: cut line, two view arrows, two {letter} labels); \
                 stepped/partial sections, hollow cavities and associative updates are NOT \
                 IMPLEMENTED",
                entities.len() - section_rows
            ),
        }];
        if truncated {
            diagnostics.push(Diagnostic {
                object: None,
                code: "drawing.section_hatch_truncated".into(),
                message: format!(
                    "SECTIONVIEW: the hatch was capped at {HATCH_CAP} lines (angle {hatch_angle} \
                     deg, scale {hatch_scale}); increase SCALE to draw fewer, longer-spaced lines"
                ),
            });
        }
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
