#![allow(unused_imports, unused_macros)]
use super::*;

/// Which vertex streams a PBR pipeline consumes (ADR-0039 D6).
///
/// Chosen from the batch's own buffers at draw time, so a pipeline never declares
/// an attribute the batch cannot supply and no UV/tangent is fabricated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PbrVertexLayout {
    /// position/normal/colour/UV0/tangent (`vs_main`): all five channels usable.
    Full,
    /// position/normal/colour/UV0 (`vs_uv`): no normal map (no tangent frame).
    Uv,
    /// position/normal/colour (`vs_flat`): scalar factors only, no UV0 at all.
    Flat,
}
impl PbrVertexLayout {
    /// The layout a batch's own streams allow: tangents imply UVs.
    pub(crate) fn of(has_uvs: bool, has_tangents: bool) -> Self {
        if has_tangents {
            PbrVertexLayout::Full
        } else if has_uvs {
            PbrVertexLayout::Uv
        } else {
            PbrVertexLayout::Flat
        }
    }
}
