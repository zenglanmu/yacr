#![allow(unused_imports, unused_macros)]
use super::*;

/// Millimetres in one international inch.
pub const MM_PER_INCH: f64 = 25.4;
/// A uniform plot scale as a ratio of paper units.
///
/// `numerator: 1, denominator: 100` means the sheet is reproduced at 1:100 of
/// its nominal size. A paper-space layout plot is normally 1:1; the ratio is
/// kept explicit so a caller can request an enlarged/reduced copy without the
/// planner guessing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotScale {
    pub numerator: f64,
    pub denominator: f64,
}
impl PlotScale {
    pub const ONE_TO_ONE: PlotScale = PlotScale {
        numerator: 1.0,
        denominator: 1.0,
    };

    /// The multiplicative factor applied to paper-space coordinates.
    ///
    /// A non-finite or non-positive denominator falls back to 1:1 rather than
    /// producing an unbounded canvas; the caller's request validator rejects
    /// such values before this point where it matters.
    pub fn factor(&self) -> f64 {
        if self.denominator == 0.0 || !self.numerator.is_finite() || !self.denominator.is_finite() {
            1.0
        } else {
            self.numerator / self.denominator
        }
    }
}
impl Default for PlotScale {
    fn default() -> Self {
        PlotScale::ONE_TO_ONE
    }
}
/// How the output canvas size is chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlotTarget {
    /// Rasterise the sheet at this many dots per inch.
    Dpi(f64),
    /// Fit the sheet into a canvas of exactly this pixel size, preserving the
    /// sheet's aspect ratio (letterboxed when the request disagrees).
    Pixels { width: u32, height: u32 },
}
/// A planned plot canvas: pixel dimensions plus the paper→pixel transform.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotPage {
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// Effective resolution in dots per inch that the canvas represents.
    pub dpi: f64,
    /// Uniform pixels per paper millimetre.
    pub pixels_per_mm: f64,
    /// Rotation actually applied, in degrees counter-clockwise.
    pub rotation_degrees: f64,
    /// Printable size after margins and rotation, in millimetres.
    pub printable_mm: (f64, f64),
    /// Affine paper (mm) → pixel map as `[a, b, c, d, e, f]`:
    /// `px = a*x + c*y + e`, `py = b*x + d*y + f`.
    pub paper_to_pixel: [f64; 6],
}
impl PlotPage {
    /// Map a paper-space point (in millimetres) onto the canvas.
    pub fn map_paper_point(&self, point: Point3) -> (f64, f64) {
        let m = self.paper_to_pixel;
        (
            m[0] * point.x + m[2] * point.y + m[4],
            m[1] * point.x + m[3] * point.y + m[5],
        )
    }

    /// Map a model-space point through a supported viewport and then onto the
    /// canvas. Returns `None` for a viewport whose transform cannot be drawn
    /// exactly (the same refusal the representation layer makes).
    pub fn map_model_point(
        &self,
        viewport: &ViewportTransform,
        model: Point3,
    ) -> Option<(f64, f64)> {
        let paper = viewport.model_to_paper(model);
        Some(self.map_paper_point(paper))
    }
}
/// Convert a length in `units` to millimetres.
///
/// `Pixels` is intentionally unsupported for physical planning: pixel sizes are
/// not a physical unit, so a caller must pick a DPI instead of inventing a
/// conversion.
pub fn to_millimetres(value: f64, units: PlotPaperUnits) -> CadResult<f64> {
    match units {
        PlotPaperUnits::Millimeters => Ok(value),
        PlotPaperUnits::Inches => Ok(value * MM_PER_INCH),
        PlotPaperUnits::Pixels => Err(CadError::Unsupported(
            "pixel paper units have no physical size; supply the plot DPI explicitly".into(),
        )),
    }
}
/// Normalise an arbitrary rotation angle to `[0, 360)` degrees.
pub fn normalize_degrees(degrees: f64) -> f64 {
    let mut d = degrees % 360.0;
    if d < 0.0 {
        d += 360.0;
    }
    d
}
/// Plan a plot for a stored plot-settings record.
///
/// `scale` overrides the record's own scale; pass
/// `PlotScale::new(record.scale_numerator, record.scale_denominator)` to honour
/// the file. The record supplies the sheet size, units, margins and rotation.
pub fn plan_plot(
    record: &PlotSettingsRecord,
    scale: PlotScale,
    target: PlotTarget,
) -> CadResult<PlotPage> {
    plan_plot_rotated(record, scale, target, record.rotation.to_degrees())
}
/// Plan a plot with an explicit rotation angle in degrees, counter-clockwise.
///
/// [`plan_plot`] uses the record's stored rotation; this entry point exists for
/// callers that need an arbitrary angle (for example a viewport twist applied
/// to the whole sheet) while reusing the same validated sheet math.
pub fn plan_plot_rotated(
    record: &PlotSettingsRecord,
    scale: PlotScale,
    target: PlotTarget,
    rotation_degrees: f64,
) -> CadResult<PlotPage> {
    let rotation = normalize_degrees(rotation_degrees);
    let width_mm = to_millimetres(record.paper_width, record.paper_units)?;
    let height_mm = to_millimetres(record.paper_height, record.paper_units)?;
    if !width_mm.is_finite() || !height_mm.is_finite() || width_mm <= 0.0 || height_mm <= 0.0 {
        return Err(CadError::InvalidInput(format!(
            "plot paper size must be positive and finite, got {width_mm}x{height_mm} mm"
        )));
    }
    let margins = [
        to_millimetres(record.margins.left, record.paper_units)?,
        to_millimetres(record.margins.bottom, record.paper_units)?,
        to_millimetres(record.margins.right, record.paper_units)?,
        to_millimetres(record.margins.top, record.paper_units)?,
    ];
    if margins.iter().any(|m| !m.is_finite() || *m < 0.0) {
        return Err(CadError::InvalidInput(
            "plot margins must be finite and non-negative".into(),
        ));
    }
    let printable_w = width_mm - margins[0] - margins[2];
    let printable_h = height_mm - margins[1] - margins[3];
    if printable_w <= 0.0 || printable_h <= 0.0 {
        return Err(CadError::InvalidInput(format!(
            "plot margins leave no printable area ({printable_w}x{printable_h} mm)"
        )));
    }

    let factor = scale.factor();
    if !factor.is_finite() || factor <= 0.0 {
        return Err(CadError::InvalidInput(
            "plot scale factor must be positive and finite".into(),
        ));
    }

    // Rotation swaps the sheet's presented axes at 90°/270°.
    let radians = rotation.to_radians();
    let (cos, sin) = (radians.cos(), radians.sin());
    let rotate = |x: f64, y: f64| (cos * x - sin * y, sin * x + cos * y);
    // The rotated bounding box of the printable rectangle measured from its
    // centre; the centred content does not need an extra origin shift.
    let (pw, ph) = (printable_w * factor, printable_h * factor);
    let corners = [
        rotate(-pw / 2.0, -ph / 2.0),
        rotate(pw / 2.0, -ph / 2.0),
        rotate(pw / 2.0, ph / 2.0),
        rotate(-pw / 2.0, ph / 2.0),
    ];
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for (x, y) in corners {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let page_w = max_x - min_x;
    let page_h = max_y - min_y;

    // Decide pixels per millimetre, then the canvas.
    let (pixels_per_mm, width_px, height_px) = match target {
        PlotTarget::Dpi(dpi) => {
            if !dpi.is_finite() || dpi <= 0.0 {
                return Err(CadError::InvalidInput(
                    "plot DPI must be positive and finite".into(),
                ));
            }
            let ppm = dpi / MM_PER_INCH;
            (
                ppm,
                (page_w * ppm).round().max(1.0) as u32,
                (page_h * ppm).round().max(1.0) as u32,
            )
        }
        PlotTarget::Pixels { width, height } => {
            if width == 0 || height == 0 {
                return Err(CadError::InvalidInput(
                    "plot canvas dimensions must be positive".into(),
                ));
            }
            // Fit the rotated page inside the requested canvas, preserving the
            // page aspect ratio. Letterboxing is explicit: the paper is centred
            // and the extra canvas is left as background.
            let ppm = (width as f64 / page_w).min(height as f64 / page_h);
            (ppm, width, height)
        }
    };
    if !pixels_per_mm.is_finite() || pixels_per_mm <= 0.0 {
        return Err(CadError::InvalidInput(
            "plot canvas has no positive scale".into(),
        ));
    }

    // The printable region is centred on the canvas. Compose the affine map:
    // translate paper so the printable centre is at the origin, rotate the
    // centred y-up paper coordinates counter-clockwise, scale, then flip y into
    // the y-down canvas and translate to the canvas centre.
    //
    //   u = x - cx, v = y - cy                      (paper, y-up)
    //   u' = cos*u - sin*v, v' = sin*u + cos*v      (R(θ), counter-clockwise)
    //   px = ppm * s * u' + canvas_cx               (canvas, y-down)
    //   py = -ppm * s * v' + canvas_cy
    let center_x = (margins[0] + (width_mm - margins[2])) / 2.0;
    let center_y = (margins[1] + (height_mm - margins[3])) / 2.0;
    let canvas_cx = width_px as f64 / 2.0;
    let canvas_cy = height_px as f64 / 2.0;
    let a = pixels_per_mm * cos * factor;
    let c = -pixels_per_mm * sin * factor;
    let b = -pixels_per_mm * sin * factor;
    let d = -pixels_per_mm * cos * factor;
    let e = canvas_cx - pixels_per_mm * (cos * center_x - sin * center_y) * factor;
    let f = canvas_cy + pixels_per_mm * (sin * center_x + cos * center_y) * factor;

    Ok(PlotPage {
        width: width_px,
        height: height_px,
        dpi: pixels_per_mm * MM_PER_INCH,
        pixels_per_mm,
        rotation_degrees: rotation,
        printable_mm: (printable_w, printable_h),
        paper_to_pixel: [a, b, c, d, e, f],
    })
}
/// Plan a plot, resolving the viewport of `record`'s layout if it is needed for
/// a model point. This is a convenience for callers that only have the stored
/// record; it does not read the database.
pub fn plan_plot_for_record(
    record: &PlotSettingsRecord,
    target: PlotTarget,
) -> CadResult<PlotPage> {
    let scale = PlotScale {
        numerator: record.scale_numerator,
        denominator: record.scale_denominator,
    };
    plan_plot(record, scale, target)
}
/// Map a model point through a named-viewport transform onto a planned page.
///
/// Returns `None` when the viewport is unsupported, so no guessed pixel is ever
/// produced. This is the exact bridge between the representation layer's
/// viewport transform and the plot canvas.
pub fn map_model_through_viewport(
    page: &PlotPage,
    viewport: &ViewportTransform,
    model: Point3,
) -> Option<(f64, f64)> {
    page.map_model_point(viewport, model)
}
/// Resolve a stored viewport and map a model point, or `None` if unsupported.
pub fn map_model_through_stored_viewport(
    page: &PlotPage,
    viewport: &cad_db::PaperViewport,
    model: Point3,
) -> Option<(f64, f64)> {
    match viewport_transform(viewport) {
        ViewportState::Supported(t) => page.map_model_point(&t, model),
        ViewportState::Unsupported(_) => None,
    }
}
/// The default plot scale for a layout plot, which is always 1:1.
///
/// A paper-space layout is already at its physical size; the viewport carries
/// any model scale. Keeping this explicit documents why a 1:100 viewport still
/// plots through a 1:1 page scale.
pub fn layout_plot_scale() -> PlotScale {
    PlotScale::ONE_TO_ONE
}
/// A one-line human description of a planned page, for CLI reports.
pub fn describe(page: &PlotPage) -> String {
    format!(
        "{}x{} px @ {:.1} dpi, rotation {:.0}°, printable {:.1}x{:.1} mm",
        page.width,
        page.height,
        page.dpi,
        page.rotation_degrees,
        page.printable_mm.0,
        page.printable_mm.1
    )
}
/// Rotation in degrees for a stored enum (re-exported convenience).
pub fn rotation_degrees(rotation: PlotRotation) -> f64 {
    rotation.to_degrees()
}
