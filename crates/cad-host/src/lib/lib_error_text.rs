#![allow(unused_imports, unused_macros)]
use super::*;

/// A user-facing rendering of a command error.
///
/// `CadError::Display` delegates to `Debug`, so `to_string()` would print
/// `Unsupported("…")`/`NotImplemented("…")` with Debug quoting. This unwraps
/// those two variants to their inner (already-localized) string and falls back
/// to `Display` for the rest.
pub(crate) fn error_text(error: &CadError) -> String {
    match error {
        CadError::Unsupported(reason) => reason.clone(),
        CadError::NotImplemented(feature) => (*feature).to_string(),
        other => other.to_string(),
    }
}
/// Select valid platform surface metrics for the host canvas (rect + origin).
pub(crate) fn select_canvas_metrics(surface: SurfaceMetrics) -> CadResult<CanvasMetrics> {
    cad_app::input::inset_canvas_metrics(
        surface.origin,
        surface.logical,
        surface.safe_insets,
        surface.scale,
    )
    .ok_or_else(|| CadError::InvalidInput("canvas metrics are degenerate".into()))
}
