//! On-demand texture source bytes (ADR-0114 P1b).
//!
//! `DecodedImageCache` is a **bounded cache**, not the authority: the document's
//! compressed PNG/JPEG bytes live in `cad-db`, and a bounded cache can evict a
//! texture that is still needed by a resident batch. This module carries an
//! optional content-addressed source map from the host to the renderer so a
//! cache miss can be decoded on demand, without handing the renderer a `cad-db`
//! handle or doing filesystem I/O on the render thread.
//!
//! Decoding is still full-image: PNG/JPEG has no random-access tile decoder here,
//! so this is the prerequisite for tile pages, not a replacement for them.
#![allow(unused_imports, unused_macros)]
use super::*;
use cad_resources::{decode_image, ResourceLimits};

/// Compressed texture bytes keyed by the same [`ResourceKey`] the scene uses.
pub type TextureSourceMap = Arc<HashMap<ResourceKey, Arc<[u8]>>>;

/// Decode one source image for a texture that the bounded cache no longer has.
///
/// The per-image limits are the shared image rules; `total_bytes` is deliberately
/// not the 256 MiB cache budget (that budget bounds the cache, not one texture).
/// A huge texture outside the portable pixel cap is still refused by the shared
/// `max_image_pixels` check and reported by the caller as an unresolved key.
pub(crate) fn decode_texture_source(bytes: &[u8]) -> Result<Arc<DecodedImage>, String> {
    let limits = ResourceLimits {
        total_bytes: usize::MAX,
        ..ResourceLimits::default()
    };
    decode_image(bytes, &limits)
        .map(Arc::new)
        .map_err(|issue| issue.code)
}

/// Keep a decoded RGBA buffer only when it is small enough that re-decoding on a
/// residency upgrade would be more expensive than retaining it.
pub(crate) const MAX_RETAINED_DECODED_BYTES: usize = 8 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use super::*;

    // A 1x1 PNG: valid source bytes with no external fixture.
    const ONE_PIXEL_PNG: [u8; 70] = [
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0xF8,
        0xCF, 0xC0, 0xF0, 0x1F, 0x00, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D, 0x1D, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    #[test]
    fn a_valid_source_decodes_even_when_the_cache_budget_is_small() {
        let decoded = decode_texture_source(&ONE_PIXEL_PNG).expect("1x1 PNG decodes");
        assert_eq!((decoded.width, decoded.height), (1, 1));
        assert_eq!(decoded.rgba.len(), 4);
    }

    #[test]
    fn malformed_source_is_an_error_not_a_placeholder() {
        assert!(decode_texture_source(b"not an image").is_err());
    }
}
