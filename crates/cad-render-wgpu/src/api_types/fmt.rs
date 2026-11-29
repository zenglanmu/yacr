#![allow(unused_imports, unused_macros)]
use super::*;

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RenderError {}
/// Outcome of [`Renderer::upload_images`]: how many image quads became resident
/// and which resources could not be resolved.
///
/// A resource that is absent from the [`DecodedImageCache`] (or whose decoded
/// buffer is malformed) is **never** replaced by a placeholder: it is skipped
/// and listed in [`ImageUploadReport::unresolved`] so the caller can surface
/// `image.unresolved`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageUploadReport {
    /// Image quads successfully uploaded and made resident this call.
    pub uploaded: usize,
    /// Resource keys that could not be resolved to a decodable image. Non-empty
    /// means part of the scene was not drawn; the caller must surface it.
    pub unresolved: Vec<ResourceKey>,
    /// Bytes uploaded for the resident quads: every quad's vertex + index
    /// buffers plus, once per unique resource, the padded RGBA texture bytes
    /// (`height` rows of `width * 4`, rounded up to the 256-byte copy
    /// alignment).
    pub bytes: u64,
}
impl ImageUploadReport {
    /// A structured diagnostic for the unresolved images, or `None` when every
    /// requested image resolved.
    ///
    /// The code is [`codes::RESOURCE_MISSING`] (the image's resource is not
    /// available); the caller maps it to its `image.unresolved` surface. This is
    /// a report, not a fabricated draw.
    pub fn diagnostic(&self) -> Option<DiagnosticReason> {
        if self.unresolved.is_empty() {
            return None;
        }
        let keys = self
            .unresolved
            .iter()
            .map(|key| key.as_str())
            .collect::<Vec<_>>()
            .join(";");
        Some(DiagnosticReason::missing(
            codes::RESOURCE_MISSING,
            vec![
                DiagnosticParameter::Count(self.unresolved.len() as u64),
                DiagnosticParameter::Key(keys),
            ],
        ))
    }
}
/// The widest 2D texture dimension a host can rely on.
pub const MIN_GUARANTEED_TEXTURE_DIMENSION: u32 = 2048;
/// Byte size of one packed instanced line segment on the GPU (2-vertex
/// `LineList` pair). Public so callers can reason about the exact instance-stream
/// byte charge without duplicating the layout.
///
/// This is the **universal** tier's stride. The accelerated tier packs the same
/// instance into a 64-byte `VERTEX | STORAGE` record (the extra 8 bytes are the
/// per-chunk origin index the pulled shader reads); see
/// `docs/adr/0007-entity-as-data-renderer.md`.
pub const LINE_INSTANCE_BYTES: u32 = plan::LINE_INSTANCE_STRIDE;
/// Bytes of one **legacy** anti-aliased line-quad vertex (the pre-expanded
/// per-batch path: two `vec3<f32>` endpoints plus a `vec2<f32>` quad corner).
/// Six such vertices make one segment's quad.
pub const LINE_QUAD_BYTES: u32 = plan::LINE_QUAD_STRIDE;
// Compile-time floor: mirrors `texture_dimension_floor_is_guaranteed`.
const _: () = assert!(MIN_GUARANTEED_TEXTURE_DIMENSION >= 2048);
