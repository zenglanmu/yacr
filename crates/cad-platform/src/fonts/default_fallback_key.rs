#![allow(unused_imports, unused_macros)]
use super::*;

/// Reserved engine key for a host-supplied default fallback face.
///
/// A desktop host registers its system default font under this key so a
/// drawing font that is missing falls back to the platform default; see
/// [`register_default_face`].
pub const DEFAULT_FALLBACK_KEY: &str = "__yacr_default__";
/// Catalogue names tried, in order, for the last-resort default outline face.
///
/// `noto sans cjk sc` is the committed OFL Noto Sans CJK SC face
/// (`fonts/NotoSansCJKsc-Regular.otf`) and the **default fallback** for every
/// host: it covers Latin, kana and CJK, so a drawing whose own font is missing
/// does not silently lose CJK glyphs. `osifont` (QCAD ISO 3098) and the
/// `arial`/`simplex` catalog fallbacks remain after it so a package that lacks
/// Noto still has a usable outline face.
pub const DEFAULT_FALLBACK_NAMES: &[&str] = &["noto sans cjk sc", "osifont", "arial", "simplex"];
/// Outcome of one catalog-driven loading pass.
///
/// Failures are recorded verbatim instead of being folded into a success;
/// callers surface them so a missing font is visible in diagnostics.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontLoadReport {
    /// Number of entries in the fetched catalog.
    pub catalog_entries: usize,
    /// Font keys the drawing asked for (before catalog resolution).
    pub requested: Vec<String>,
    /// Catalog file names the plan selected (deduplicated by file).
    pub planned: Vec<String>,
    /// Keys successfully registered in the engine.
    pub registered: Vec<String>,
    /// `<file>: <reason>` for each planned font that could not be registered.
    pub failed: Vec<String>,
    /// Original names missing from the catalog, even when fallback rendering succeeds.
    pub unresolved: Vec<String>,
    /// The default outline face actually registered as the last-resort fallback
    /// (catalog name file when available, or [`DEFAULT_FALLBACK_KEY`] for a
    /// host-supplied system default), if any.
    pub default_face: Option<String>,
    /// The text locale the fallback chain was built for.
    pub locale: TextLocale,
    /// Locale-preferred faces registered for this document, in preference order.
    pub locale_faces: Vec<String>,
    /// `Some` when the locale prefers a face this font package/system cannot
    /// supply. Callers surface [`Self::diagnostics`] so a Chinese drawing with no
    /// CJK face is a named gap, not a silent Latin substitution.
    pub locale_missing: Option<LocaleFallbackGap>,
    /// Every face this load touched, in discovery order, for a UI list.
    ///
    /// Additive to `registered`/`failed`/`unresolved`; rows are deduplicated by
    /// `(file, status)` so a face registered as default and again as the locale
    /// face appears once.
    pub faces: Vec<FontFaceRecord>,
}
impl FontLoadReport {
    /// Whether no fonts were requested (the drawing uses no CAD text fonts).
    pub fn is_empty(&self) -> bool {
        self.requested.is_empty() && self.planned.is_empty() && self.registered.is_empty()
    }

    /// Stable diagnostics this load produced (currently the locale gap only).
    ///
    /// Emitted once per load/open, never per text entity. The code and its
    /// payload are ASCII machine detail; the UI localises by code.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        self.locale_missing
            .as_ref()
            .map(LocaleFallbackGap::diagnostic)
            .into_iter()
            .collect()
    }

    /// Append a face record unless an equivalent row is already present.
    ///
    /// Rows that resolved to a file dedupe by `(file, status)`, so the planned,
    /// default and locale-preferred passes cannot record the same face twice.
    /// Rows without a file (unresolved names) dedupe by `(key, status)` so two
    /// different missing names stay two rows.
    pub fn push_face(&mut self, face: FontFaceRecord) {
        let duplicate = self.faces.iter().any(|existing| {
            existing.status == face.status
                && match (&existing.file, &face.file) {
                    (Some(a), Some(b)) => a == b,
                    _ => existing.key == face.key,
                }
        });
        if !duplicate {
            self.faces.push(face);
        }
    }

    /// One-line, platform-neutral summary for diagnostics.
    pub fn summary(&self) -> String {
        format!(
            "catalog={} requested={} planned={} registered={} failed={} unresolved={} locale={} locale_faces={}",
            self.catalog_entries,
            self.requested.len(),
            self.planned.len(),
            self.registered.len(),
            self.failed.len(),
            self.unresolved.len(),
            self.locale.as_str(),
            self.locale_faces.len(),
        )
    }
}
/// The URL of the catalog JSON under a font base such as
/// `https://…/fonts/` or `asset://fonts/`.
pub fn catalog_url(base: &str) -> String {
    format!("{}/fonts.json", base.trim_end_matches('/'))
}
/// Fetch the catalog, plan the `requested` names and register the bytes.
///
/// `text_needed` says the drawing contains text even when `requested` is empty
/// (see [`needs_text_shaping`]): the last-resort default face is then registered
/// so that text shapes through the fallback chain instead of being dropped.
///
/// Returns the populated engine plus a [`FontLoadReport`]. An empty catalog or
/// an empty plan is not an error: the caller decides whether an empty engine
/// should be installed or `clear_fonts` used instead.
///
/// This variant assumes [`TextLocale::Latin`] (the historical behaviour); use
/// [`load_font_engine_for_locale`] for a document whose code page is known.
pub fn load_font_engine<'a>(
    loader: &'a dyn FontLoader,
    requested: &'a [String],
    text_needed: bool,
    base: &'a str,
) -> HostFuture<'a, (Arc<FontEngine>, FontLoadReport)> {
    load_font_engine_for_locale(loader, requested, text_needed, base, TextLocale::Latin)
}
