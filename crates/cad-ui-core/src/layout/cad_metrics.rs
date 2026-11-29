#![allow(unused_imports, unused_macros)]
use super::*;

/// A CAD viewport rect in logical pixels, plus the device pixel ratio and the
/// frontend sequence number that produced it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CadMetrics {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub dpr: f32,
    pub sequence: u64,
}
/// The insets a native CAD surface must reserve around its content, in logical
/// pixels (== CSS px at scale 1). This is a toolkit-neutral viewport inset, not
/// a specific widget toolkit's margin type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportInsets {
    pub top: i32,
    pub bottom: i32,
    pub start: i32,
    pub end: i32,
}
/// Why a rect was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    /// A value was NaN/infinite.
    NonFinite,
    /// A size/dpr was zero or negative.
    NonPositive,
    /// The rect fell outside the window's logical bounds.
    OutOfBounds,
    /// The sequence was older than the last applied one.
    StaleSequence,
}
/// Validate a rect against the window's logical size. `screen_w`/`screen_h` are
/// the window's logical (CSS) size.
pub fn validate_metrics(
    metrics: &CadMetrics,
    screen_w: f32,
    screen_h: f32,
) -> Result<(), LayoutError> {
    let values = [
        metrics.x,
        metrics.y,
        metrics.width,
        metrics.height,
        metrics.dpr,
    ];
    if values.iter().any(|v| !v.is_finite()) {
        return Err(LayoutError::NonFinite);
    }
    if metrics.width <= 0.0 || metrics.height <= 0.0 || metrics.dpr <= 0.0 {
        return Err(LayoutError::NonPositive);
    }
    if !screen_w.is_finite() || !screen_h.is_finite() || screen_w <= 0.0 || screen_h <= 0.0 {
        return Err(LayoutError::OutOfBounds);
    }
    // Small tolerance for sub-pixel rounding at the edges.
    const TOL: f32 = 2.0;
    if metrics.x < -TOL || metrics.y < -TOL {
        return Err(LayoutError::OutOfBounds);
    }
    if metrics.x + metrics.width > screen_w + TOL || metrics.y + metrics.height > screen_h + TOL {
        return Err(LayoutError::OutOfBounds);
    }
    Ok(())
}
/// Map a validated rect to clamped viewport insets for a `screen_w` x `screen_h`
/// logical window. A rect that only shifts (same size, new x/y) still produces
/// new insets.
pub fn insets_from(metrics: &CadMetrics, screen_w: f32, screen_h: f32) -> ViewportInsets {
    let clamp = |v: f32| -> i32 {
        if v.is_finite() {
            v.round().clamp(0.0, 32767.0) as i32
        } else {
            0
        }
    };
    let top = clamp(metrics.y);
    let start = clamp(metrics.x);
    let bottom = clamp(screen_h - (metrics.y + metrics.height));
    let end = clamp(screen_w - (metrics.x + metrics.width));
    ViewportInsets {
        top,
        bottom,
        start,
        end,
    }
}
/// The physical size of the CAD content at `scale`, in **device pixels**.
///
/// This is the single size authority for the CAD partition: a native host must
/// size its CAD child surface with exactly this value, and the render session
/// allocates its render target at the same value. It delegates to the session's
/// own formula ([`cad_engine::render::render_target_size`]) instead of
/// re-deriving it, so the two numbers are identical **by construction** at every
/// scale — not merely equal for integral sizes.
///
/// Why this matters: the presenter refuses to blit a texture whose size differs
/// from the surface (`ProbeError::TextureInvalid` after a bounded wait), so an
/// independently rounded size is a *total* present failure (a transparent CAD
/// region with a sticky error), not a cosmetic one. Deriving the child size from
/// scaled-and-rounded insets was exactly such a second rounding path
/// (`round(container·s) − round(start·s) − round(end·s)`), which can differ from
/// `round((container − start − end)·s)` by a pixel at fractional DPI.
///
/// The **offset** may be rounded independently: `round(x·s)` is fine, because a
/// half-pixel placement is invisible and never affects the size guard.
pub fn physical_content_size(rect: &CadMetrics, scale: f64) -> (u32, u32) {
    cad_engine::render::render_target_size([f64::from(rect.width), f64::from(rect.height)], scale)
}
/// Map an accepted frontend CAD rect (CSS/logical pixels) plus the window scale
/// factor to the [`SurfaceMetrics`] a native host reads each tick.
///
/// The surface reports the CAD rect's **logical** size (not its offset); the
/// native layout reserves the surrounding chrome via the viewport insets, so the
/// surface's own safe insets are zero here. The scale is clamped positive so a
/// degenerate window scale factor can never produce invalid canvas metrics (the
/// host then refuses to advance the viewport instead of fabricating one).
pub fn surface_metrics(rect: &CadMetrics, scale: f64) -> SurfaceMetrics {
    SurfaceMetrics {
        logical: [f64::from(rect.width), f64::from(rect.height)],
        origin: [0.0; 2],
        scale: scale.max(0.1),
        safe_insets: [0.0; 4],
    }
}
/// Surface metrics for a host that renders into a **full-window** native surface
/// while the React chrome lays the CAD content rect inside it (Android's
/// `native-below` fragment, and any other WebView-over-surface carrier).
///
/// The origin is the CAD rect's top-left in logical pixels from the native
/// surface top-left; the logical size is the CAD rect itself. Fit/zoom and
/// picking therefore use the **visible** region instead of the whole window,
/// while the render target stays the full surface. The rect is validated
/// against `window_logical` (same tolerance as [`validate_metrics`]).
pub fn window_surface_metrics(
    rect: &CadMetrics,
    window_logical: [f64; 2],
    scale: f64,
) -> Result<SurfaceMetrics, LayoutError> {
    let window_w = window_logical[0] as f32;
    let window_h = window_logical[1] as f32;
    let probe = CadMetrics {
        dpr: scale.max(0.1) as f32,
        ..*rect
    };
    validate_metrics(&probe, window_w, window_h)?;
    if window_logical.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err(LayoutError::OutOfBounds);
    }
    Ok(SurfaceMetrics {
        logical: [f64::from(rect.width), f64::from(rect.height)],
        origin: [f64::from(rect.x), f64::from(rect.y)],
        scale: scale.max(0.1),
        safe_insets: [0.0; 4],
    })
}
/// Tracks the accepted layout across GPU generations.
#[derive(Debug, Default, Clone)]
pub struct LayoutTracker {
    applied_sequence: Option<u64>,
    generation: u64,
    confirmed: bool,
    insets: Option<ViewportInsets>,
    metrics: Option<CadMetrics>,
}
impl LayoutTracker {
    /// A fresh tracker (no confirmed rect yet).
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a new GPU generation. The DOM input sequence is deliberately
    /// **not** reset: it stays monotonic across generations so a cached rect can
    /// be re-validated (see [`Self::revalidate`]) instead of blindly re-applied.
    pub fn note_generation(&mut self) {
        self.generation += 1;
    }

    /// Current generation.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether a valid rect has been accepted for the current generation.
    pub fn confirmed(&self) -> bool {
        self.confirmed
    }

    /// The last applied viewport insets.
    pub fn insets(&self) -> Option<ViewportInsets> {
        self.insets
    }

    /// The last accepted CAD rect (logical px).
    pub fn metrics(&self) -> Option<CadMetrics> {
        self.metrics
    }

    /// The last applied DOM sequence, if any.
    pub fn applied_sequence(&self) -> Option<u64> {
        self.applied_sequence
    }

    /// Validate and accept a **new** rect (strictly newer sequence). Returns the
    /// insets to apply on success.
    pub fn accept(
        &mut self,
        metrics: &CadMetrics,
        screen_w: f32,
        screen_h: f32,
    ) -> Result<ViewportInsets, LayoutError> {
        if let Some(last) = self.applied_sequence {
            if metrics.sequence <= last {
                return Err(LayoutError::StaleSequence);
            }
        }
        self.commit(metrics, screen_w, screen_h)
    }

    /// Re-validate the **cached** rect against the current top-level geometry
    /// when the native surface is rebuilt. The sequence may equal the last applied
    /// one (the DOM rect did not change); only the geometry is re-checked, so an
    /// invalid rect waits for fresh metrics instead of applying stale insets. A
    /// strictly newer sequence is also accepted.
    pub fn revalidate(
        &mut self,
        metrics: &CadMetrics,
        screen_w: f32,
        screen_h: f32,
    ) -> Result<ViewportInsets, LayoutError> {
        if let Some(last) = self.applied_sequence {
            if metrics.sequence < last {
                return Err(LayoutError::StaleSequence);
            }
        }
        self.commit(metrics, screen_w, screen_h)
    }

    fn commit(
        &mut self,
        metrics: &CadMetrics,
        screen_w: f32,
        screen_h: f32,
    ) -> Result<ViewportInsets, LayoutError> {
        validate_metrics(metrics, screen_w, screen_h)?;
        let insets = insets_from(metrics, screen_w, screen_h);
        self.applied_sequence = Some(metrics.sequence);
        self.insets = Some(insets);
        self.metrics = Some(*metrics);
        self.confirmed = true;
        Ok(insets)
    }
}
