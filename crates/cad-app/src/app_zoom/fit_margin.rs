#![allow(unused_imports, unused_macros)]
use super::*;

/// The `FIT` breathing-room factor around the framed bounds (see the module
/// docs). Kept at the historical value so existing framing is unchanged.
pub const FIT_MARGIN: f64 = 1.05;
/// What the active space offered to a fit.
pub(crate) enum ActiveSpaceFrame {
    /// A real world rectangle to frame.
    Rect { min: Point3, max: Point3 },
    /// Model space has no geometry.
    EmptyModel,
    /// The paper layout has neither paper geometry nor a usable paper size.
    EmptyLayout(LayoutId),
}
/// The outcome of fitting the active space.
///
/// A caller that has a diagnostic channel (the `FIT` command and a space
/// switch) can report the two empty cases by name instead of treating a no-op
/// as success. `Framed` is the only case that moved the camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FitResult {
    Framed,
    EmptyModel,
    EmptyLayout(LayoutId),
}
impl FitResult {
    /// Whether the camera was changed.
    pub(crate) fn framed(self) -> bool {
        matches!(self, FitResult::Framed)
    }
}
/// Bounds of one paper layout: its own sheet entities plus every viewport's
/// paper rectangle.
///
/// Viewport paper rectangles come from the representation layer's verified
/// `ViewportTransform` when the viewport is drawable. An unsupported viewport
/// still occupies paper area, so its raw clip extent is used: a four-corner clip
/// contributes all four corners, while the legacy three-point form contributes
/// only its two opposite paper corners (the third point is a *model* view
/// centre and must not inflate a paper fit).
pub(crate) fn paper_layout_bounds(
    database: &DrawingDatabase,
    layout_id: LayoutId,
) -> Option<(Point3, Point3)> {
    let layout = database.layout(layout_id)?;
    let mut acc = BoundsAccumulator::new();
    for entity in database.layout_entities(layout_id) {
        // A sheet entity the source baked `invisible` is not drawn, so it must
        // not stretch the paper-space extents either (model space already skips
        // them inside `bounds()`).
        if database.entity_hidden(entity.id) {
            continue;
        }
        acc.add_geometry(&entity.geometry);
    }
    for viewport in &layout.viewports {
        match viewport_transform(viewport) {
            ViewportState::Supported(transform) => {
                for corner in transform.paper_corners.iter() {
                    acc.add_point(*corner);
                }
            }
            ViewportState::Unsupported(_) => {
                let corners = if viewport.clip.len() == 4 { 4 } else { 2 };
                for corner in viewport.clip.iter().take(corners) {
                    acc.add_point(*corner);
                }
            }
        }
    }
    acc.finish()
}
/// The `ZOOM WINDOW` margin: the picked rectangle fills the viewport exactly
/// (see the module docs for why this is our declared choice).
pub const WINDOW_MARGIN: f64 = 1.0;
/// Canonicalise a two-corner **logical-pixel** rectangle to `[min, max]`.
///
/// One rule for every producer (the typed capture, the host's box gesture and a
/// programmatic caller): the corners may arrive in any order, and a non-finite
/// corner or a rectangle with no extent on either axis is an explicit
/// `InvalidInput` — never clamped, never reordered into a fabricated window.
/// The two refusal codes are stable so a host can report them by name.
pub fn canonical_logical_rect(rect_logical: [[f64; 2]; 2]) -> CadResult<[[f64; 2]; 2]> {
    let [first, second] = rect_logical;
    if !first
        .iter()
        .chain(second.iter())
        .all(|value| value.is_finite())
    {
        return Err(CadError::InvalidInput(
            "zoom.window.invalid_rect: the ZOOM WINDOW corners must be finite logical pixels"
                .into(),
        ));
    }
    let min = [first[0].min(second[0]), first[1].min(second[1])];
    let max = [first[0].max(second[0]), first[1].max(second[1])];
    if max[0] <= min[0] || max[1] <= min[1] {
        return Err(CadError::InvalidInput(
            "zoom.window.degenerate_rect: the ZOOM WINDOW rectangle must have an extent on both \
             axes"
                .into(),
        ));
    }
    Ok([min, max])
}
