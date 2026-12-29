impl CadSession {

    /// The current CAD-layer frame as lossless PNG bytes.
    ///
    /// One explicit readback on the owner thread: it publishes any prepared
    /// scene, renders the current view if dirty and reads the presented target
    /// back. A missing document/frame is the host's own explicit refusal, never
    /// an empty image.
    pub fn capture_frame(&self) -> Result<CaptureResponse, String> {
        let frame = self
            .core
            .capture_frame_png()
            .map_err(|error| crate::session::cad_error_text(&error))?;
        Ok(CaptureResponse::from_png(
            frame.width,
            frame.height,
            &frame.png,
        ))
    }
}
