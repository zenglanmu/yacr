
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

/// The hatch line pattern of a section view. `Ansi31` is the historical single
/// family at the hatch angle (also what `pattern: None` means); `Ansi32` is two
/// parallel dashed families at `3 * step` normal spacing (family 2 shifted by
/// `sqrt(2) * step`, dash = `step`, gap = `step / 2`); `Ansi37` is a crossing
/// family at the hatch angle + 90°.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionPattern {
    Ansi31,
    Ansi32,
    Ansi37,
}

/// A straight section cut line in model coordinates (`x1 y1 x2 y2`) plus an
/// optional hatch angle in degrees (`None` = the historical 45° hatch), an
/// optional hatch spacing scale factor (`None` = 1.0), an optional section
/// view scale factor (`None` = the automatic fit, 1.0) and an optional hatch
/// pattern (`None` = `ANSI31`, the historical single family).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionViewInput {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub hatch_angle_deg: Option<f64>,
    pub hatch_scale: Option<f64>,
    pub view_scale: Option<f64>,
    pub pattern: Option<SectionPattern>,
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

/// The section outline plus its bounded parallel hatch, and whether the hatch
/// hit `HATCH_CAP` while more hatch lines remained.
struct SectionGeometry {
    entities: Vec<DbEntity>,
    truncated: bool,
}

/// The outline plus a bounded hatch inside it at `angle_deg` (already
/// normalized to `[0, 180)`) with spacing multiplied by `scale` (validated by
/// the caller: finite, positive and at most `SECTION_HATCH_SCALE_MAX`). The
/// pattern families come from `app_drawing_section_hatch`; `None` is the
/// historical `ANSI31` single family.
fn section_geometry(
    layer: LayerId,
    horizontal: (f64, f64),
    vertical: (f64, f64),
    angle_deg: f64,
    scale: f64,
    pattern: Option<SectionPattern>,
) -> SectionGeometry {
    let hatch = section_hatch(horizontal, vertical, angle_deg, scale, pattern);
    SectionGeometry {
        entities: hatch
            .segments
            .into_iter()
            .map(|(a, b)| line(EntityId(0), layer, a, b, 0))
            .collect(),
        truncated: hatch.truncated,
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
