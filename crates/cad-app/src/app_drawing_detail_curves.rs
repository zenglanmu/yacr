//! Model-XY helpers for the `DETAILVIEW` copies of model CIRCLE, ARC, ELLIPSE,
//! SPLINE and POINT geometry.
//!
//! A CIRCLE wholly inside the detail boundary with a float margin
//! (`circle_fully_inside`, `1e-6`), or an ARC whose arc segment lies inside
//! with the same margin (`arc_fully_inside`), is copied as the exact
//! `Circle`/`Arc` entity (original center, normal, radius, start and sweep;
//! only id, `DETAIL_<id>` layer and draw order change). An ARC is tested as
//! its segment and falls back to the whole-circle test for a full turn;
//! circle and rectangle boundaries are exact, ellipse/polygon sample
//! conservatively. An exact copy adds no line segment and is not counted by
//! `Copies::curves`.
//!
//! Any other CIRCLE/ARC is sampled as clipped chords: 64 chords for a CIRCLE
//! (`CIRCLE_SEGMENTS`, `2π k / 64`, closing back to point 0), and along a
//! signed `sweep` for an ARC with `ceil(|sweep| / 2π * 64)` chords clamped to
//! `2..=256` (a full turn is the 64-chord loop). Chords are clipped by
//! `clip_segment`; the inside pieces become LINE copies reported by
//! `drawing.detail_approx`.
//!
//! An ELLIPSE source is handled only in the model XY plane (normal parallel to
//! ±Z within `1e-9`, major axis in XY with `|major_axis.z| <= 1e-9`); other
//! planes and non-finite/non-positive parameters (or `|sweep| <= 1e-9`) are
//! skipped. Parameterisation: `center + major_axis cos t + minor_dir *
//! |major_axis| * ratio sin t`, `minor_dir = normalize(cross(normalize(normal),
//! normalize(major_unit)))` with the shared `ellipse_minor_direction`
//! fallback; `sweep >= TAU - 1e-12` is the whole ellipse. An ellipse (or arc)
//! is exact when conservative samples of its range (128 per turn, at least 16
//! for an arc, endpoints included) stay strictly inside with the `1e-6`
//! margin; otherwise it is sampled as chords (64 per full ellipse,
//! `ceil(|sweep| / 2π * 64)` clamped to `2..=256`) and counted by
//! `Copies::curves` when it contributes a line.
//!
//! A SPLINE source is handled only in the model XY plane (`|z| <= 1e-9` for
//! control and sampled points); other planes are skipped. The definition is
//! validated by `cad_geometry::NurbsCurve::new` (invalid data/degree/weights
//! skipped) and sampled adaptively (`discretize`, chord tolerance `1e-4` of
//! the control-net diagonal, at least `1e-9`, at most 512 segments, minimum
//! 8; a closed spline's first sample is appended when the ends differ). All
//! samples inside with the `1e-6` margin means an exact copy (closed flag
//! kept), else clipped chords counted by `Copies::curves`. The finite-sample
//! test can miss an excursion between samples (same conservative boundary as
//! circle/arc/ellipse).
//!
//! A POINT is copied as an `AcDbPoint` when it lies inside or on the boundary
//! (`Boundary::contains_point`). Curves use the model XY plane: the center's
//! `(x, y)` and the radius (the entity `normal` is not projected).
//!
//! `add_model_sources` expands `Body3d` sources like `DRAWVIEW`
//! (`expand_source`, exact B-rep edges only, no display fallback). Body
//! CIRCLE/ARC edges must lie in the model XY plane (a −Z ARC is re-expressed
//! in the +Z frame; other normals are skipped); body LINEs clip by their XY
//! projection, so a vertical edge contributes nothing.

use cad_db::{DbEntity, DrawingDatabase};
use cad_domain::{
    CadError, CadResult, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    Transform3,
};
use cad_geometry::{NurbsCurve, TessellationParams};

use super::app_drawing_detail::{point_at, Boundary, DetailViewInput};
use crate::app_drawing_view::fit_transform;

/// Segments of one full sampled circle (and the per-turn density of an arc).
pub(crate) const CIRCLE_SEGMENTS: usize = 64;
/// Upper bound on the segments sampled for one ARC (`2..=256`).
const ARC_SEGMENT_CAP: usize = 256;
/// Sample count around a full circle for the conservative inside tests
/// against an ellipse or polygon boundary.
const CONTAINMENT_SAMPLES: usize = 128;
/// Minimum samples taken along an arc for the conservative inside tests
/// against an ellipse or polygon boundary.
const ARC_SAMPLE_MIN: usize = 16;
/// Full-turn threshold shared with the r186 DRAWVIEW ellipse projection.
const ELLIPSE_FULL_TURN_MARGIN: f64 = 1e-12;
/// Largest out-of-plane component accepted for an XY-plane ellipse source.
const XY_ELLIPSE_TOLERANCE: f64 = 1e-9;
/// Float margin kept from every boundary when deciding that a whole circle
/// lies inside it; touching or nearer curves fall back to the approximation.
const INSIDE_MARGIN: f64 = 1e-6;
/// Largest out-of-plane component accepted for an XY-plane spline source.
const XY_SPLINE_TOLERANCE: f64 = 1e-9;
/// Spline sample chord tolerance as a fraction of the control-net diagonal.
const SPLINE_SAMPLE_EXTENT_FRACTION: f64 = 1e-4;
/// Hard cap on the segments sampled for one spline.
const SPLINE_SEGMENT_CAP: usize = 512;
/// Minimum sample count requested from the adaptive spline discretiser.
const SPLINE_SEGMENT_MIN: usize = 8;

/// Largest accepted `DETAILVIEW ... SCALE <factor>`.
pub const DETAIL_SCALE_MAX: f64 = 1000.0;

impl DetailViewInput {
    /// Largest accepted detail-view scale factor.
    pub const SCALE_MAX: f64 = DETAIL_SCALE_MAX;

    /// The optional `SCALE <factor>` of the boundary; `None` keeps the
    /// automatic fit (the historical transform, identical to `1.0`).
    pub(crate) fn scale(&self) -> Option<f64> {
        match self {
            Self::Circle { scale, .. }
            | Self::Rect { scale, .. }
            | Self::Poly { scale, .. }
            | Self::Ellipse { scale, .. } => *scale,
        }
    }
}

/// Validate an optional detail scale: `None` is the automatic fit (`1.0`); any
/// explicit factor must be finite, positive and at most `DETAIL_SCALE_MAX`.
pub(crate) fn detail_scale(input: &DetailViewInput) -> CadResult<f64> {
    match input.scale() {
        None => Ok(1.0),
        Some(scale) if scale.is_finite() && scale > 0.0 && scale <= DETAIL_SCALE_MAX => Ok(scale),
        Some(scale) => Err(CadError::InvalidInput(format!(
            "drawing.detail_argument: the detail view scale must be finite, greater than 0 and \
             at most {DETAIL_SCALE_MAX}; got {scale}"
        ))),
    }
}

/// Scale a detail viewport transform about the viewport's paper centre.
///
/// The stored `PaperViewport::model_to_paper` transform is paper -> model
/// (`fit_transform` stores model units per paper unit), so enlarging the view
/// on paper by `factor` divides the stored linear part by `factor` and keeps
/// the transform value at `center` fixed (the paper centre maps to the same
/// model point). `factor == 1.0` returns the input bit-identically.
pub(crate) fn scale_detail_transform(
    transform: Transform3,
    factor: f64,
    center: (f64, f64),
) -> Transform3 {
    if factor == 1.0 {
        return transform;
    }
    let inverse = 1.0 / factor;
    let anchor = transform.apply_point(Point3 {
        x: center.0,
        y: center.1,
        z: 0.0,
    });
    let mut matrix = transform.matrix;
    for row in &mut matrix[..2] {
        row[0] *= inverse;
        row[1] *= inverse;
    }
    matrix[0][3] = anchor.x - matrix[0][0] * center.0 - matrix[0][1] * center.1;
    matrix[1][3] = anchor.y - matrix[1][0] * center.0 - matrix[1][1] * center.1;
    Transform3 { matrix }
}

/// `fit_transform` for a detail viewport plus its optional scale factor about
/// the paper centre of the detail clip (`clip_bounds`).
pub(crate) fn detail_fit_transform(
    model: ((f64, f64), (f64, f64)),
    clip_bounds: ((f64, f64), (f64, f64)),
    scale: f64,
) -> Transform3 {
    let transform = fit_transform(
        Point3 {
            x: model.0 .0,
            y: model.0 .1,
            z: 0.0,
        },
        Point3 {
            x: model.1 .0,
            y: model.1 .1,
            z: 0.0,
        },
        clip_bounds.0,
        clip_bounds.1,
    );
    let center = (
        (clip_bounds.0 .0 + clip_bounds.1 .0) * 0.5,
        (clip_bounds.0 .1 + clip_bounds.1 .1) * 0.5,
    );
    scale_detail_transform(transform, scale, center)
}

/// Layer-name prefixes reserved for the drawing-view, section-view and
/// detail-view copies the application itself writes: `DRAWVIEW` uses
/// `VIEW_*`, `SECTIONVIEW` uses `SECTION_*`/`CUTMARK_*`, and `DETAILVIEW`
/// uses `DETAIL_*`/`DETAILMARK_*`. A `DETAILVIEW` source scan skips
/// model-space entities on these layers so earlier copies are never re-copied
/// as top-model geometry; ordinary user layers (and `DATUM_*` reference
/// geometry) stay eligible.
const VIEW_COPY_LAYER_PREFIXES: [&str; 5] =
    ["VIEW_", "SECTION_", "DETAIL_", "DETAILMARK_", "CUTMARK_"];

/// True when a layer name starts with one of the application-owned
/// drawing-copy prefixes, compared ASCII case-insensitively.
pub(crate) fn is_view_copy_layer(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    VIEW_COPY_LAYER_PREFIXES
        .iter()
        .any(|prefix| upper.starts_with(prefix))
}

/// True when a model-space entity on `layer` is a top-model source for
/// `DETAILVIEW`: the layer must exist and not be a drawing-copy layer (an
/// unknown layer id is treated as a plain user layer, matching the historical
/// model-space-only filter).
pub(crate) fn is_model_source_layer(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> bool {
    drawing
        .layer(layer)
        .is_none_or(|layer| !is_view_copy_layer(&layer.name))
}

/// Add every top-model `DETAILVIEW` source: model-space entities outside the
/// drawing-copy layers, with `Body3d` sources expanded into exact B-rep edges.
pub(crate) fn add_model_sources(
    drawing: &DrawingDatabase,
    boundary: &Boundary,
    copies: &mut Copies,
) {
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model || !is_model_source_layer(drawing, entity.layer) {
            continue;
        }
        let body = matches!(entity.geometry, SemanticGeometry::Body3d(_));
        for expanded in crate::app_drawing_view_body::expand_source(entity) {
            if let Some(geometry) = body_edge_geometry(&expanded.geometry, body) {
                copies.add(&geometry, boundary);
            }
        }
    }
}

/// The model-XY geometry of one `expand_source` row, or `None` when a body
/// CIRCLE/ARC leaves the model XY plane (normal not ±Z within
/// `XY_ELLIPSE_TOLERANCE`). A −Z ARC uses `arbitrary_axis(−Z) = (−X, +Y, −Z)`,
/// so it is re-expressed in `Copies::add`'s +Z frame: `start' = π − start`,
/// `sweep' = −sweep`.
fn body_edge_geometry(geometry: &SemanticGeometry, body: bool) -> Option<SemanticGeometry> {
    if !body {
        return Some(geometry.clone());
    }
    let xy = |n: &Point3| {
        n.x.abs() <= XY_ELLIPSE_TOLERANCE
            && n.y.abs() <= XY_ELLIPSE_TOLERANCE
            && (n.z.abs() - 1.0).abs() <= XY_ELLIPSE_TOLERANCE
    };
    match geometry {
        SemanticGeometry::Circle { normal, .. } | SemanticGeometry::Arc { normal, .. }
            if !xy(normal) =>
        {
            None
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } if normal.z < 0.0 => Some(SemanticGeometry::Arc {
            center: *center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: *radius,
            start: std::f64::consts::PI - *start,
            sweep: -*sweep,
        }),
        _ => Some(geometry.clone()),
    }
}

/// The copies one `DETAILVIEW` collects from the top-model geometry.
#[derive(Default)]
pub(crate) struct Copies {
    /// Clipped model-XY line segments copied as LINE entities.
    pub(crate) segments: Vec<((f64, f64), (f64, f64))>,
    /// Model-XY positions copied as POINT entities.
    pub(crate) points: Vec<(f64, f64)>,
    /// CIRCLE/ARC/ELLIPSE/SPLINE entities copied exactly because the whole
    /// circle (CIRCLE), the arc segment (ARC), the ellipse/elliptical arc in
    /// the model XY plane (ELLIPSE) or the XY-plane spline samples (SPLINE)
    /// lie inside the boundary; each keeps its original geometry.
    pub(crate) exact: Vec<SemanticGeometry>,
    /// How many CIRCLE/ARC/ELLIPSE/SPLINE curves contributed at least one line.
    pub(crate) curves: usize,
}

impl Copies {
    /// Add one model entity's clipped copies. LINE/POLYLINE keep their
    /// historical segment-by-segment clipping; a CIRCLE wholly inside the
    /// boundary, an ARC whose segment lies inside it or an XY-plane ELLIPSE
    /// whose sampled parameter range lies inside it, or an XY-plane SPLINE
    /// whose samples lie inside it is recorded for an exact copy, otherwise
    /// they are sampled into line segments and clipped the same way; POINT is
    /// kept when it lies inside or on the boundary; every other geometry (and
    /// any non-XY-plane ELLIPSE/SPLINE) is ignored.
    pub(crate) fn add(&mut self, geometry: &SemanticGeometry, boundary: &Boundary) {
        match geometry {
            SemanticGeometry::Line { start, end } => {
                self.add_segment((start.x, start.y), (end.x, end.y), boundary);
            }
            SemanticGeometry::Polyline { points, .. } => {
                for pair in points.windows(2) {
                    self.add_segment((pair[0].x, pair[0].y), (pair[1].x, pair[1].y), boundary);
                }
            }
            SemanticGeometry::Circle { center, radius, .. } => {
                if !(center.x.is_finite()
                    && center.y.is_finite()
                    && radius.is_finite()
                    && *radius > 0.0)
                {
                    return;
                }
                if circle_fully_inside(center, *radius, boundary) {
                    self.exact.push(geometry.clone());
                    return;
                }
                let segments = circle_segments((center.x, center.y), *radius);
                self.add_curve(&segments, boundary);
            }
            SemanticGeometry::Arc {
                center,
                radius,
                start,
                sweep,
                ..
            } => {
                if !(center.x.is_finite()
                    && center.y.is_finite()
                    && radius.is_finite()
                    && *radius > 0.0)
                    || !start.is_finite()
                    || !sweep.is_finite()
                    || sweep.abs() <= 1e-9
                {
                    return;
                }
                if arc_fully_inside(center, *radius, *start, *sweep, boundary) {
                    self.exact.push(geometry.clone());
                    return;
                }
                let segments = arc_segments((center.x, center.y), *radius, *start, *sweep);
                self.add_curve(&segments, boundary);
            }
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                let Some(frame) =
                    xy_ellipse_frame(center, normal, major_axis, *ratio, *start, *sweep)
                else {
                    return;
                };
                if ellipse_fully_inside(&frame, boundary) {
                    self.exact.push(geometry.clone());
                    return;
                }
                let segments = ellipse_segments(&frame);
                self.add_curve(&segments, boundary);
            }
            SemanticGeometry::Spline {
                degree,
                knots,
                control_points,
                weights,
                closed,
            } => {
                if control_points.len() < 2 {
                    return;
                }
                let Ok(curve) = NurbsCurve::new(
                    *degree as usize,
                    control_points.clone(),
                    knots.clone(),
                    weights.clone(),
                ) else {
                    return;
                };
                let Some(points) = xy_spline_points(&curve, *closed) else {
                    return;
                };
                if points
                    .iter()
                    .all(|point| boundary_contains_with_margin(*point, boundary))
                {
                    self.exact.push(geometry.clone());
                    return;
                }
                let segments: Vec<((f64, f64), (f64, f64))> =
                    points.windows(2).map(|pair| (pair[0], pair[1])).collect();
                self.add_curve(&segments, boundary);
            }
            SemanticGeometry::Point(position) => {
                let point = (position.x, position.y);
                if point.0.is_finite() && point.1.is_finite() && boundary.contains_point(point) {
                    self.points.push(point);
                }
            }
            _ => {}
        }
    }

    /// Whether no LINE/POLYLINE segment, POINT or exact curve was copied.
    pub(crate) fn is_empty(&self) -> bool {
        self.segments.is_empty() && self.points.is_empty() && self.exact.is_empty()
    }

    fn add_segment(&mut self, a: (f64, f64), b: (f64, f64), boundary: &Boundary) {
        if (b.0 - a.0).hypot(b.1 - a.1) <= 1e-9 {
            // A collapsed XY segment (e.g. a vertical body edge projected to
            // model XY) is not a line; never write a zero-length LINE copy.
            return;
        }
        for (lo, hi) in boundary.clip_segment(a, b) {
            if hi - lo > 1e-9 {
                self.segments.push((point_at(a, b, lo), point_at(a, b, hi)));
            }
        }
    }

    fn add_curve(&mut self, segments: &[((f64, f64), (f64, f64))], boundary: &Boundary) {
        let before = self.segments.len();
        for (a, b) in segments {
            self.add_segment(*a, *b, boundary);
        }
        if self.segments.len() > before {
            self.curves += 1;
        }
    }
}

/// Whether the full circle centered at `center` with `radius` lies inside
/// `boundary` with a `1e-6` margin. This is the full-circle-only test for
/// CIRCLE; an ARC uses `arc_fully_inside`, which falls back to this test for a
/// full turn. Conservative: curves touching or within the margin return
/// `false`. Non-finite or non-positive inputs also return `false`.
fn circle_fully_inside(center: &Point3, radius: f64, boundary: &Boundary) -> bool {
    if !(center.x.is_finite() && center.y.is_finite() && radius.is_finite() && radius > 0.0) {
        return false;
    }
    match boundary {
        Boundary::Circle {
            center: bc,
            radius: br,
        } => {
            if !(bc.0.is_finite() && bc.1.is_finite() && br.is_finite()) {
                return false;
            }
            (center.x - bc.0).hypot(center.y - bc.1) + radius <= *br - INSIDE_MARGIN
        }
        Boundary::Rect { min, max } => {
            center.x - radius >= min.0 + INSIDE_MARGIN
                && center.x + radius <= max.0 - INSIDE_MARGIN
                && center.y - radius >= min.1 + INSIDE_MARGIN
                && center.y + radius <= max.1 - INSIDE_MARGIN
        }
        Boundary::Ellipse {
            center: ec,
            rx,
            ry,
            angle,
        } => {
            if !(ec.0.is_finite()
                && ec.1.is_finite()
                && rx.is_finite()
                && ry.is_finite()
                && *rx > 0.0
                && *ry > 0.0
                && angle.is_finite())
            {
                return false;
            }
            let (sin, cos) = (*angle).sin_cos();
            (0..CONTAINMENT_SAMPLES).all(|index| {
                let theta = std::f64::consts::TAU * index as f64 / CONTAINMENT_SAMPLES as f64;
                let dx = center.x + radius * theta.cos() - ec.0;
                let dy = center.y + radius * theta.sin() - ec.1;
                let u = (dx * cos + dy * sin) / *rx;
                let v = (-dx * sin + dy * cos) / *ry;
                u * u + v * v <= 1.0 - INSIDE_MARGIN
            })
        }
        Boundary::Poly { vertices } => (0..CONTAINMENT_SAMPLES).all(|index| {
            let theta = std::f64::consts::TAU * index as f64 / CONTAINMENT_SAMPLES as f64;
            let point = (
                center.x + radius * theta.cos(),
                center.y + radius * theta.sin(),
            );
            crate::app_drawing_detail_poly::point_strictly_inside(point, vertices)
        }),
    }
}

/// Whether the arc segment centered at `center` with `radius`, starting at
/// angle `start` and spanning the signed `sweep` (radians), lies inside
/// `boundary` with a `1e-6` margin. Non-finite inputs, a non-positive radius
/// and a degenerate `|sweep| <= 1e-9` return `false`. A sweep of one full turn
/// or more (the `TAU - 1e-9` threshold shared with `arc_segments`) uses the
/// whole-circle `circle_fully_inside` test.
///
/// The circle and rectangle boundaries are exact. For a circle boundary the
/// farthest arc point is an endpoint or the angle of `center - boundary
/// center` (mod `2π`) inside the parameter interval; for a rectangle boundary
/// the extreme `x`/`y` values are endpoints or the angles where `cos`/`sin`
/// reach ±1 inside the interval. The ellipse and polygon boundaries first try
/// the whole-circle fast path and otherwise conservatively sample the arc.
fn arc_fully_inside(
    center: &Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    boundary: &Boundary,
) -> bool {
    if !(center.x.is_finite() && center.y.is_finite() && radius.is_finite() && radius > 0.0)
        || !start.is_finite()
        || !sweep.is_finite()
        || sweep.abs() <= 1e-9
    {
        return false;
    }
    let full_turn = std::f64::consts::TAU;
    if sweep.abs() >= full_turn - 1e-9 {
        return circle_fully_inside(center, radius, boundary);
    }
    let start = start.rem_euclid(full_turn);
    let end = start + sweep;
    let (lo, hi) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    match boundary {
        Boundary::Circle {
            center: bc,
            radius: br,
        } => {
            if !(bc.0.is_finite() && bc.1.is_finite() && br.is_finite()) {
                return false;
            }
            let limit = *br - INSIDE_MARGIN;
            if limit < 0.0 {
                return false;
            }
            let limit_sq = limit * limit;
            if !limit_sq.is_finite() {
                return false;
            }
            let mut max_sq = 0.0_f64;
            let mut check = |angle: f64| {
                let dx = center.x + radius * angle.cos() - bc.0;
                let dy = center.y + radius * angle.sin() - bc.1;
                max_sq = max_sq.max(dx * dx + dy * dy);
            };
            check(start);
            check(end);
            let dx = center.x - bc.0;
            let dy = center.y - bc.1;
            if dx.hypot(dy) > 0.0 {
                visit_congruent(lo, hi, dy.atan2(dx), full_turn, &mut check);
            }
            max_sq <= limit_sq
        }
        Boundary::Rect { min, max } => {
            let mut min_x = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            let mut check = |angle: f64| {
                let x = center.x + radius * angle.cos();
                let y = center.y + radius * angle.sin();
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            };
            check(start);
            check(end);
            visit_congruent(lo, hi, 0.0, std::f64::consts::PI, &mut check);
            visit_congruent(
                lo,
                hi,
                std::f64::consts::FRAC_PI_2,
                std::f64::consts::PI,
                &mut check,
            );
            max_x <= max.0 - INSIDE_MARGIN
                && min_x >= min.0 + INSIDE_MARGIN
                && max_y <= max.1 - INSIDE_MARGIN
                && min_y >= min.1 + INSIDE_MARGIN
        }
        Boundary::Ellipse {
            center: ec,
            rx,
            ry,
            angle,
        } => {
            if circle_fully_inside(center, radius, boundary) {
                return true;
            }
            if !(ec.0.is_finite()
                && ec.1.is_finite()
                && rx.is_finite()
                && ry.is_finite()
                && *rx > 0.0
                && *ry > 0.0
                && angle.is_finite())
            {
                return false;
            }
            let (sin, cos) = (*angle).sin_cos();
            let samples = arc_inside_samples(sweep);
            (0..=samples).all(|index| {
                let theta = start + sweep * index as f64 / samples as f64;
                let point = circle_point((center.x, center.y), radius, theta);
                let dx = point.0 - ec.0;
                let dy = point.1 - ec.1;
                let u = (dx * cos + dy * sin) / *rx;
                let v = (-dx * sin + dy * cos) / *ry;
                u * u + v * v <= 1.0 - INSIDE_MARGIN
            })
        }
        Boundary::Poly { vertices } => {
            if circle_fully_inside(center, radius, boundary) {
                return true;
            }
            let samples = arc_inside_samples(sweep);
            (0..=samples).all(|index| {
                let theta = start + sweep * index as f64 / samples as f64;
                let point = circle_point((center.x, center.y), radius, theta);
                crate::app_drawing_detail_poly::point_strictly_inside(point, vertices)
            })
        }
    }
}

/// Calls `visit` with every value `base + k * period` (integer `k`) lying in
/// the closed interval `[lo, hi]`. Callers keep the interval shorter than one
/// full turn, so at most a few angles are visited.
fn visit_congruent(lo: f64, hi: f64, base: f64, period: f64, visit: &mut impl FnMut(f64)) {
    let mut angle = lo + (base - lo).rem_euclid(period);
    while angle <= hi {
        visit(angle);
        angle += period;
    }
}

/// Samples taken along an arc for the conservative ellipse/polygon inside
/// tests: `CONTAINMENT_SAMPLES` per full turn of `|sweep|`, at least
/// `ARC_SAMPLE_MIN` (both arc endpoints are included by the caller).
fn arc_inside_samples(sweep: f64) -> usize {
    ((sweep.abs() / std::f64::consts::TAU * CONTAINMENT_SAMPLES as f64).ceil() as usize)
        .max(ARC_SAMPLE_MIN)
}

fn circle_point(center: (f64, f64), radius: f64, angle: f64) -> (f64, f64) {
    (
        center.0 + radius * angle.cos(),
        center.1 + radius * angle.sin(),
    )
}

/// The closed `CIRCLE_SEGMENTS`-chord polyline of a full circle, with the last
/// chord closing exactly back to the first sampled point.
fn circle_segments(center: (f64, f64), radius: f64) -> Vec<((f64, f64), (f64, f64))> {
    let count = CIRCLE_SEGMENTS;
    let points: Vec<(f64, f64)> = (0..count)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / count as f64;
            circle_point(center, radius, angle)
        })
        .collect();
    (0..count)
        .map(|index| (points[index], points[(index + 1) % count]))
        .collect()
}

/// The model-XY parameter frame of an eligible ellipse source.
struct EllipseFrame {
    center: (f64, f64),
    /// Semi-major axis vector in model XY (`major_axis.x`, `major_axis.y`).
    major: (f64, f64),
    /// Semi-minor axis vector in model XY:
    /// `minor_dir * |major_axis| * ratio`.
    minor: (f64, f64),
    start: f64,
    sweep: f64,
}

/// Build the XY-plane parameter frame of an ellipse source, or `None` when
/// the ellipse must be skipped: only the model XY plane is supported (normal
/// parallel to ±Z, major axis in XY), and the centre, axes, ratio, start and
/// sweep must be finite with `ratio > 0`, `|major_axis| > 0` and a
/// non-degenerate sweep (`|sweep| > 1e-9`, the ARC rule).
fn xy_ellipse_frame(
    center: &Point3,
    normal: &Point3,
    major_axis: &Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> Option<EllipseFrame> {
    if !(center.x.is_finite()
        && center.y.is_finite()
        && normal.x.is_finite()
        && normal.y.is_finite()
        && normal.z.is_finite()
        && major_axis.x.is_finite()
        && major_axis.y.is_finite()
        && major_axis.z.is_finite()
        && ratio.is_finite()
        && ratio > 0.0
        && start.is_finite()
        && sweep.is_finite()
        && sweep.abs() > 1e-9)
    {
        return None;
    }
    if normal.x.abs() > XY_ELLIPSE_TOLERANCE
        || normal.y.abs() > XY_ELLIPSE_TOLERANCE
        || (normal.z.abs() - 1.0).abs() > XY_ELLIPSE_TOLERANCE
        || major_axis.z.abs() > XY_ELLIPSE_TOLERANCE
    {
        return None;
    }
    let major_len = cad_geometry::length(*major_axis);
    if !major_len.is_finite() || major_len <= 0.0 {
        return None;
    }
    let major_unit = cad_geometry::scale(*major_axis, 1.0 / major_len);
    let minor_scale = major_len * ratio;
    let minor_dir = crate::app_drawing_view_curves::ellipse_minor_direction(*normal, major_unit);
    let minor = (minor_dir.x * minor_scale, minor_dir.y * minor_scale);
    if !(minor.0.is_finite() && minor.1.is_finite()) {
        return None;
    }
    Some(EllipseFrame {
        center: (center.x, center.y),
        major: (major_axis.x, major_axis.y),
        minor,
        start,
        sweep,
    })
}

/// A parameter point of the ellipse frame following the r186 DRAWVIEW
/// parameterisation `center + major cos t + minor sin t`.
fn ellipse_point(frame: &EllipseFrame, angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    (
        frame.center.0 + frame.major.0 * cos + frame.minor.0 * sin,
        frame.center.1 + frame.major.1 * cos + frame.minor.1 * sin,
    )
}

/// Whether every conservative sample of the ellipse/elliptical arc lies
/// strictly inside `boundary` with the `1e-6` margin. Samples: 128 around a
/// full turn (or a sweep at least `TAU - 1e-12`), otherwise
/// `max(16, ceil(|sweep| / 2π * 128))` with both endpoints included. All four
/// boundary types are sampled point by point; a sample inside does not exclude
/// an excursion between samples, which falls back to the approximation.
fn ellipse_fully_inside(frame: &EllipseFrame, boundary: &Boundary) -> bool {
    let full_turn = std::f64::consts::TAU;
    if frame.sweep.abs() >= full_turn - ELLIPSE_FULL_TURN_MARGIN {
        let samples = CONTAINMENT_SAMPLES;
        return (0..samples).all(|index| {
            let angle = frame.start + full_turn * index as f64 / samples as f64;
            boundary_contains_with_margin(ellipse_point(frame, angle), boundary)
        });
    }
    let samples = ((frame.sweep.abs() / full_turn * CONTAINMENT_SAMPLES as f64).ceil() as usize)
        .max(ARC_SAMPLE_MIN);
    (0..=samples).all(|index| {
        let angle = frame.start + frame.sweep * index as f64 / samples as f64;
        boundary_contains_with_margin(ellipse_point(frame, angle), boundary)
    })
}

/// Whether one model-XY point lies strictly inside `boundary` with the
/// `1e-6` margin: circle boundary distance `<= R - M`; rectangle within
/// `[min + M, max - M]`; rotated ellipse `u² + v² <= 1 - M` after the inverse
/// rotation and axis scaling; polygon `point_strictly_inside` (strict
/// interior, touching an edge is outside).
fn boundary_contains_with_margin(point: (f64, f64), boundary: &Boundary) -> bool {
    if !(point.0.is_finite() && point.1.is_finite()) {
        return false;
    }
    match boundary {
        Boundary::Circle { center, radius } => {
            if !(center.0.is_finite() && center.1.is_finite() && radius.is_finite()) {
                return false;
            }
            (point.0 - center.0).hypot(point.1 - center.1) <= *radius - INSIDE_MARGIN
        }
        Boundary::Rect { min, max } => {
            (min.0 + INSIDE_MARGIN..=max.0 - INSIDE_MARGIN).contains(&point.0)
                && (min.1 + INSIDE_MARGIN..=max.1 - INSIDE_MARGIN).contains(&point.1)
        }
        Boundary::Ellipse {
            center,
            rx,
            ry,
            angle,
        } => {
            if !(center.0.is_finite()
                && center.1.is_finite()
                && rx.is_finite()
                && ry.is_finite()
                && *rx > 0.0
                && *ry > 0.0
                && angle.is_finite())
            {
                return false;
            }
            let (sin, cos) = angle.sin_cos();
            let dx = point.0 - center.0;
            let dy = point.1 - center.1;
            let u = (dx * cos + dy * sin) / rx;
            let v = (-dx * sin + dy * cos) / ry;
            u * u + v * v <= 1.0 - INSIDE_MARGIN
        }
        Boundary::Poly { vertices } => {
            crate::app_drawing_detail_poly::point_strictly_inside(point, vertices)
        }
    }
}

/// The sampled chords of an ellipse or elliptical arc in the model XY plane.
/// A full turn (or more) becomes the `CIRCLE_SEGMENTS` (64) chord closed loop
/// starting at `start`; a shorter arc gets `ceil(|sweep| / 2π * 64)` chords,
/// at least 2 and at most 256 (the ARC cap).
fn ellipse_segments(frame: &EllipseFrame) -> Vec<((f64, f64), (f64, f64))> {
    let full_turn = std::f64::consts::TAU;
    if frame.sweep.abs() >= full_turn - ELLIPSE_FULL_TURN_MARGIN {
        let count = CIRCLE_SEGMENTS;
        let points: Vec<(f64, f64)> = (0..count)
            .map(|index| {
                ellipse_point(frame, frame.start + full_turn * index as f64 / count as f64)
            })
            .collect();
        return (0..count)
            .map(|index| (points[index], points[(index + 1) % count]))
            .collect();
    }
    let count = ((frame.sweep.abs() / full_turn * CIRCLE_SEGMENTS as f64).ceil() as usize)
        .clamp(2, ARC_SEGMENT_CAP);
    let points: Vec<(f64, f64)> = (0..=count)
        .map(|index| {
            ellipse_point(
                frame,
                frame.start + frame.sweep * index as f64 / count as f64,
            )
        })
        .collect();
    points.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

/// The sampled chords of an arbitrary arc (signed sweep in radians). A full
/// turn or more becomes the 64-chord closed loop; a shorter arc gets
/// `ceil(|sweep| / 2π * 64)` chords, at least 2 and at most 256.
fn arc_segments(
    center: (f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> Vec<((f64, f64), (f64, f64))> {
    let full_turn = std::f64::consts::TAU;
    if sweep.abs() >= full_turn - 1e-9 {
        // Close the loop exactly on the first sampled point instead of the
        // floating `start + sweep` endpoint.
        let count = CIRCLE_SEGMENTS;
        let points: Vec<(f64, f64)> = (0..count)
            .map(|index| {
                let angle = start + full_turn * index as f64 / count as f64;
                circle_point(center, radius, angle)
            })
            .collect();
        return (0..count)
            .map(|index| (points[index], points[(index + 1) % count]))
            .collect();
    }
    let count = ((sweep.abs() / full_turn * CIRCLE_SEGMENTS as f64).ceil() as usize)
        .clamp(2, ARC_SEGMENT_CAP);
    let points: Vec<(f64, f64)> = (0..=count)
        .map(|index| {
            let angle = start + sweep * index as f64 / count as f64;
            circle_point(center, radius, angle)
        })
        .collect();
    points.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

/// Sample a spline source into ordered model-XY points, or `None` when the
/// spline must be skipped: a control point outside the XY tolerance
/// (`|z| > 1e-9`), a non-finite sample, a sample outside the XY tolerance,
/// or fewer than two samples. A `closed` spline whose sampled first and last
/// points differ is closed by appending the first point (the discretiser
/// itself does not add a closing segment).
fn xy_spline_points(curve: &NurbsCurve, closed: bool) -> Option<Vec<(f64, f64)>> {
    if curve
        .control_points()
        .iter()
        .any(|point| !cad_geometry::is_finite(*point) || point.z.abs() > XY_SPLINE_TOLERANCE)
    {
        return None;
    }
    let tolerance =
        (spline_control_span(curve.control_points()) * SPLINE_SAMPLE_EXTENT_FRACTION).max(1e-9);
    let params = TessellationParams {
        tolerance,
        max_segments: SPLINE_SEGMENT_CAP,
        min_segments: SPLINE_SEGMENT_MIN,
    };
    let samples = curve.discretize(tolerance, &params);
    if samples
        .iter()
        .any(|point| !cad_geometry::is_finite(*point) || point.z.abs() > XY_SPLINE_TOLERANCE)
    {
        return None;
    }
    let mut points: Vec<(f64, f64)> = samples.iter().map(|point| (point.x, point.y)).collect();
    if closed {
        let first = *points.first()?;
        let last = *points.last()?;
        if (first.0 - last.0).hypot(first.1 - last.1) > XY_SPLINE_TOLERANCE {
            points.push(first);
        }
    }
    (points.len() >= 2).then_some(points)
}

/// Diagonal of the control net's axis-aligned box (`0.0` when every control
/// point coincides), used as the spline sampling tolerance scale.
fn spline_control_span(points: &[Point3]) -> f64 {
    let Some(first) = points.first() else {
        return 0.0;
    };
    let mut min = *first;
    let mut max = *first;
    for point in points {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    (max.x - min.x).hypot(max.y - min.y).hypot(max.z - min.z)
}

/// One copied model POINT: an `AcDbPoint` on the detail layer in model space
/// with the depth dropped (`z = 0`), like the clipped LINE copies.
pub(crate) fn point_entity(id: EntityId, layer: LayerId, position: (f64, f64)) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 {
            x: position.0,
            y: position.1,
            z: 0.0,
        }),
        draw_order: 0,
    }
}

/// One copied CIRCLE/ARC/ELLIPSE/SPLINE entity that lies wholly inside the
/// boundary: the original geometry is kept exactly and only the identity,
/// layer, space and draw order change. Returns `None` for any other geometry.
pub(crate) fn exact_entity(
    id: EntityId,
    layer: LayerId,
    geometry: &SemanticGeometry,
) -> Option<DbEntity> {
    let type_key = match geometry {
        SemanticGeometry::Circle { .. } => "AcDbCircle",
        SemanticGeometry::Arc { .. } => "AcDbArc",
        SemanticGeometry::Ellipse { .. } => "AcDbEllipse",
        SemanticGeometry::Spline { .. } => "AcDbSpline",
        _ => return None,
    };
    Some(DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: geometry.clone(),
        draw_order: 0,
    })
}
