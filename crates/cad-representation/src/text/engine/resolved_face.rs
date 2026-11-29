#![allow(unused_imports, unused_macros)]
use super::*;

/// A face from the resolved fallback chain that can actually supply glyphs.
///
/// `Sfnt` faces are parsed once per [`FontEngine::outline`] call and borrow the
/// caller's kept-alive `Arc<[u8]>`; `Shx` faces are borrowed from the chain.
pub(crate) enum ResolvedFace<'a> {
    Sfnt {
        // Boxed: `ttf_parser::Face` is several KiB and would dominate this enum.
        face: Box<ttf_parser::Face<'a>>,
        kern: Option<ttf_parser::kern::Table<'a>>,
        /// World units per font unit: `height / units_per_em`.
        scale: f64,
    },
    Shx(&'a ShxFont),
}
/// A bounded, in-memory set of font faces with an optional fallback chain.
///
/// Faces are keyed by the name a drawing references (`arial.ttf`) and by the
/// file stem (`arial`), so a drawing that names a `.ttf` still resolves to the
/// matching `.woff` catalog entry. No I/O happens here.
#[derive(Default)]
pub struct FontEngine {
    pub(crate) faces: HashMap<String, Arc<FaceData>>,
    pub(crate) fallback: Vec<String>,
    /// The text locale the current fallback chain was built for, when the host
    /// recorded one (see [`Self::set_locale_tag`]). `None` for a hand-built
    /// engine or one whose chain has no locale provenance.
    pub(crate) locale_tag: Option<String>,
}
