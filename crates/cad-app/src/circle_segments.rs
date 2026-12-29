
/// Segments of one full sampled circle (and the per-turn density of an arc).
pub(crate) const CIRCLE_SEGMENTS: usize = 64;
/// Upper bound on the segments sampled for one ARC (`2..=256`).
pub(crate) const ARC_SEGMENT_CAP: usize = 256;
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

    /// Add a sampled polyline projected onto model XY (non-XY body
    /// CIRCLE/ARC edges): every adjacent point pair is clipped through the
    /// existing `add_segment` path (including the `<= 1e-9` degenerate guard),
    /// and the curve is counted once by `curves` when at least one clipped
    /// chord survives. No exact curve or POINT is recorded.
    pub(crate) fn add_sampled_curve(&mut self, points: &[(f64, f64)], boundary: &Boundary) {
        let before = self.segments.len();
        for pair in points.windows(2) {
            self.add_segment(pair[0], pair[1], boundary);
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
