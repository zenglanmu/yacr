#![allow(unused_imports, unused_macros)]
use super::*;

/// The characters a generated block name must not contain (the `BLOCK` set).
pub(crate) const ILLEGAL_BLOCK_NAME_CHARS: &[char] = &[
    '<', '>', '/', '\\', '"', ':', ';', '?', '*', '|', '=', '`', '\'',
];
/// The bound on generated-name attempts before `shp2blk.block_name` is refused.
pub(crate) const MAX_GENERATED_NAME_ATTEMPTS: usize = 10_000;
/// One glyph identity: the SHX font key plus the shape code.
pub(crate) type GlyphKey = (String, u32);
/// The unit-size, unrotated outline of one glyph (each run with its closed flag).
pub(crate) struct GlyphOutline {
    pub(crate) key: GlyphKey,
    pub(crate) contours: Vec<(Vec<Point3>, bool)>,
}
/// A `<selector>.<reason>` invalid-input refusal.
pub(crate) fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// A `<selector>.<reason>` `Unsupported` refusal.
pub(crate) fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{code}: {detail}"))
}
