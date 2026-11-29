//! One projected 2D constraint glyph anchor on the `cad_status` wire.

use serde::Serialize;

pub(crate) fn is_zero(value: &usize) -> bool {
    *value == 0
}

/// One constraint glyph anchor in viewport-normalized coordinates.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadConstraintGlyph {
    /// Stable relation token (`HORIZONTAL`, `VERTICAL`, ...).
    pub kind: String,
    /// Horizontal fraction in `0..=1`.
    pub x: f64,
    /// Vertical fraction in `0..=1`.
    pub y: f64,
    /// The dimension text for a driving `LENGTH` relation (e.g. `80.5`); absent
    /// for geometric relations, which render their kind glyph instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}
