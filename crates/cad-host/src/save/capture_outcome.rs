//! `CAPTURE`: write the current CAD layer frame as a PNG.
//!
//! This is the viewport image (base scene + transient overlay), not the
//! paper-space vector plot. It reuses the one save interaction/filter (`PLOT`)
//! so the native portal/COM/NSSavePanel and the browser download all work
//! unchanged, but the writer is the frame readback and the status wording is
//! `capture.*`.
//!
//! The render session must be live and have a presented frame. A missing frame
//! is an explicit refusal; no empty/transparent PNG is ever written as success.

use super::*;

/// What one capture wrote, for the status line.
pub(crate) struct CaptureOutcome {
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl HostCore {
    /// Capture the current CAD frame as lossless PNG bytes.
    ///
    /// Runs on the owner thread: it publishes any prepared scene to the GPU,
    /// renders the current view if dirty, then reads the presented target back.
    /// The caller supplies nothing; the canvas metrics the host already owns are
    /// the capture size (logical size × DPI scale).
    pub fn capture_frame_png(&self) -> CadResult<CapturedPng> {
        if self.controller.borrow().drawing().is_none() {
            return Err(CadError::Unsupported("capture.no_document".into()));
        }
        // Publish the current view/scene the same way the present bridge does.
        self.sync_render()
            .map_err(|error| CadError::Unsupported(format!("capture.render_failed: {error}")))?;
        // Poll the (native) background preparation once so a capture requested
        // immediately after an edit can see the prepared scene; a still-busy
        // preparation leaves the previous committed scene, and `capture_png`
        // below is explicit about whether a frame exists at all.
        self.render
            .poll_preparation()
            .map_err(|error| CadError::Unsupported(format!("capture.render_failed: {error}")))?;
        self.render
            .apply_ready_updates()
            .map_err(|error| CadError::Unsupported(format!("capture.render_failed: {error}")))?;
        let metrics = self.canvas_metrics.get();
        // A captured image is the CAD layer, not the pointer UI: clear the
        // renderer-owned cursor transient for this one frame and restore it after
        // the readback. Selection/hover/preview overlays stay in the image.
        let cursor = self.render.cursor_transient();
        if cursor.is_some() {
            self.render.set_cursor_transient(None);
        }
        let captured = self
            .render
            .capture_png(metrics.size_logical, metrics.dpi_scale);
        if cursor.is_some() {
            self.render.set_cursor_transient(cursor);
        }
        captured.map_err(|error| CadError::Unsupported(format!("capture.no_frame: {error}")))
    }

    /// Open the one save interaction for a current-frame capture.
    ///
    /// The suggested name is `<drawing>.png`; the platform's plot filter now
    /// accepts PNG as well, so the same dialog can still offer SVG/PDF for a
    /// vector plot. When the user picks a non-PNG name this capture refuses
    /// (`capture.png_only`) instead of silently writing a different format.
    pub(crate) fn request_capture(&self) -> CadResult<()> {
        if !self.capabilities.plot {
            let reason = self.message("command.unsupported", &[("command", "CAPTURE")]);
            self.set_catalog_status("capture.export_failed", &[("reason", &reason)])?;
            return Err(CadError::Unsupported(reason));
        }
        if !self.document_ready() {
            let reason = self.message("save.document_not_ready", &[]);
            self.set_catalog_status("capture.export_failed", &[("reason", &reason)])?;
            return Err(CadError::Unsupported(reason));
        }
        if self.loading() || self.save_pending.get() || self.pending_save.borrow().is_some() {
            let busy = self.message("linux.busy", &[]);
            self.set_catalog_status("capture.export_failed", &[("reason", &busy)])?;
            return Err(CadError::Unsupported(busy));
        }
        if self.controller.borrow().drawing().is_none() {
            let reason = self.message("plot.no_document", &[]);
            self.set_catalog_status("capture.export_failed", &[("reason", &reason)])?;
            return Err(CadError::Unsupported(reason));
        }
        let hint = self.controller.borrow().document_name_hint.clone();
        let default_name = policy::default_save_name(&hint, "png");
        self.pending_capture_only.set(true);
        if let Err(error) = self.files.begin_save(SavePurpose::Plot, &default_name) {
            self.pending_capture_only.set(false);
            self.set_catalog_status("capture.export_failed", &[("reason", &error_text(&error))])?;
            return Err(error);
        }
        self.save_pending.set(true);
        self.drain_files()?;
        self.finish_or_wait_save(SavePurpose::Plot)
    }

    /// Write the captured frame to the chosen target (PNG only).
    pub(crate) fn export_capture(&self, target: &FileTarget) -> CadResult<CaptureOutcome> {
        let extension = policy::extension_of(&target.display_name);
        if extension != "png" {
            return Err(CadError::Unsupported(
                self.message("capture.png_only", &[("ext", &extension)]),
            ));
        }
        let frame = self.capture_frame_png()?;
        self.files.write_atomic(target, &frame.png)?;
        Ok(CaptureOutcome {
            width: frame.width,
            height: frame.height,
        })
    }
}
