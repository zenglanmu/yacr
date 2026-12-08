//! Explicit one-shot capture of the CAD layer's current frame.
//!
//! A live host presents GPU-to-GPU; this module is the **only** production
//! readback path and it runs only when a user, a test or a plugin explicitly
//! asks for a capture. The frame is the renderer's presented overlay target
//! (base scene + transient overlay), exactly what the surface shows. Nothing
//! here re-parses the drawing or changes the camera.

use super::*;
use cad_render_wgpu::capture::{encode_png, RgbaImage};

/// The captured CAD frame as lossless PNG bytes plus its pixel size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedPng {
    /// Frame width in physical pixels.
    pub width: u32,
    /// Frame height in physical pixels.
    pub height: u32,
    /// Lossless PNG bytes (sRGB-encoded target values, no recolouring).
    pub png: Vec<u8>,
}

impl RenderSessionHandle {
    /// Render the current view (if dirty) and read the presented frame back as
    /// PNG.
    ///
    /// `logical` is the canvas size in logical pixels and `scale` the physical
    /// pixels per logical pixel (the same values the host presents with). The
    /// scene must already be prepared and uploaded (`apply_ready_updates`); this
    /// method never waits for an asynchronous preparation.
    ///
    /// Returns [`RenderError::NotInitialized`] when no device is attached or no
    /// frame exists, so a caller can never mistake an empty capture for success.
    pub fn capture_png(&self, logical: [f64; 2], scale: f64) -> Result<CapturedPng, RenderError> {
        // Let the renderer bring the presented target up to date with the current
        // camera/view. A `None` frame is fine when a retained frame is still the
        // current view; the readback below is the authority on whether a frame
        // exists at all.
        let _ = self.render(logical, scale)?;
        let state = self.0.borrow();
        let renderer = state.runtime.renderer.as_ref().ok_or_else(|| {
            RenderError::NotInitialized("no GPU device attached to the render session".into())
        })?;
        let image: RgbaImage = renderer.read_target_rgba()?;
        let width = image.width;
        let height = image.height;
        let png = encode_png(&image).map_err(RenderError::Frame)?;
        Ok(CapturedPng { width, height, png })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_without_an_attached_device_is_an_explicit_refusal() {
        let session = RenderSessionHandle::new(BackendPreference::Auto);
        let error = session
            .capture_png([320.0, 200.0], 1.0)
            .expect_err("no device and no frame");
        assert!(
            matches!(error, RenderError::NotInitialized(_)),
            "a missing frame is NotInitialized, not empty bytes: {error:?}"
        );
    }
}
