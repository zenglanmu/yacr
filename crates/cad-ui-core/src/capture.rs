//! Explicit CAD-layer frame capture over the host-read seam.
//!
//! A live host presents GPU-to-GPU; capture is the one explicit readback of the
//! current viewport image (base scene + transient overlay), exposed to tests and
//! plugins without a system screenshot tool. The bytes are lossless PNG, already
//! sRGB-encoded target values.
//!
//! `width`/`height` are **physical pixels** (the rendered target size), so a
//! caller can assert geometry without guessing the device pixel ratio. The
//! payload is base64 because the shared host-read answer is JSON; a caller
//! decodes exactly one spelling (`STANDARD` alphabet, padded).

use base64::Engine;
use serde::{Deserialize, Serialize};

/// The wire spelling of the capture request kind.
pub const CAPTURE_KIND: &str = "capture";

/// The wire spelling of the full-window composite capture request kind.
pub const FULL_CAPTURE_KIND: &str = "fullCapture";

/// Stable refusal for a carrier with no capture lane.
///
/// Distinct from `capture.no_document`/`capture.no_frame`, which mean the lane
/// exists but the current state cannot produce an image.
pub const CAPTURE_UNSUPPORTED: &str = "unsupported-runtime: capture";

/// Stable refusal for a carrier that cannot snapshot its WebView/UI layer.
///
/// The CAD-only `capture` lane may still work; this marker means "no composite
/// full-window image on this carrier", never an empty/partial success.
pub const FULL_CAPTURE_UNSUPPORTED: &str = "unsupported-runtime: fullCapture";

/// One captured CAD frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureResponse {
    /// Frame width in physical pixels.
    pub width: u32,
    /// Frame height in physical pixels.
    pub height: u32,
    /// Lossless PNG bytes, base64 (standard alphabet, padded).
    pub png_base64: String,
}

impl CaptureResponse {
    /// Build the wire answer from one captured frame.
    pub fn from_png(width: u32, height: u32, png: &[u8]) -> Self {
        Self {
            width,
            height,
            png_base64: base64::engine::general_purpose::STANDARD.encode(png),
        }
    }

    /// Decode the PNG bytes (the inverse of [`Self::from_png`]).
    pub fn png_bytes(&self) -> Result<Vec<u8>, String> {
        base64::engine::general_purpose::STANDARD
            .decode(&self.png_base64)
            .map_err(|error| format!("capture.invalid_base64: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_bytes_round_trip_through_the_wire_encoding() {
        let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 1, 2, 3];
        let response = CaptureResponse::from_png(320, 200, &png);
        assert_eq!(response.width, 320);
        assert_eq!(response.height, 200);
        assert_eq!(response.png_bytes().expect("decodes"), png);
    }

    #[test]
    fn malformed_base64_is_a_named_refusal_not_empty_bytes() {
        let response = CaptureResponse {
            width: 1,
            height: 1,
            png_base64: "not base64!".to_string(),
        };
        let error = response.png_bytes().expect_err("must refuse");
        assert!(error.starts_with("capture.invalid_base64: "), "{error}");
    }
}
