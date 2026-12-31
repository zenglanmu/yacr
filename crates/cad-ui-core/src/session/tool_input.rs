//! Typed tool input: exact points in the active UCS and the LINE Close/Undo
//! options.
//!
//! These are the command-line's input channels while a draw tool owns the
//! pointer. A coordinate is **exact** (no object snap, no grid/ortho
//! constraint): the user named it. The active UCS interpretation lives in
//! `cad-app` (`HostController::capture_typed_tool_point`): absolute input maps
//! through the active viewport's work plane and relative input adds a UCS-space
//! offset from the last captured world point. Close/Undo are capture-state
//! edits, not database writes. Both carriers reach the same session methods:
//! the desktop drains its bounded queue on the owner tick, `dom-canvas` applies
//! inline.

use super::*;

impl CadSession {
    /// Capture a typed UCS point, or a relative UCS offset from the current
    /// drawing tool's last captured point.
    ///
    /// `relative` is resolved by the host against the live capture, so the
    /// frontend never has to mirror capture state. With no captured point a
    /// relative input is refused by name instead of being treated as absolute.
    pub fn capture_tool_point(&self, x: f64, y: f64, z: f64, relative: bool) -> Result<(), String> {
        let mut controller = self.core.controller.borrow_mut();
        controller
            .capture_typed_tool_point(x, y, z, relative)
            .map(|_| ())
            .map_err(|error| match &error {
                // The two named input errors keep their pre-UCS bare message
                // text; every other funneled host error keeps `cad_error_text`.
                cad_domain::CadError::InvalidInput(message)
                    if message.starts_with("tool.point_not_finite:")
                        || message.starts_with("tool.point_relative_without_base:") =>
                {
                    message.clone()
                }
                _ => cad_error_text(&error),
            })
    }

    /// Close the active LINE capture back to its first point and commit it.
    pub fn close_tool_capture(&self) -> Result<(), String> {
        let mut controller = self.core.controller.borrow_mut();
        controller
            .request_draw_close()
            .map_err(|error| cad_error_text(&error))?;
        controller
            .confirm_draw()
            .map(|_| ())
            .map_err(|error| cad_error_text(&error))
    }

    /// Apply a typed numeric value and confirm the capture in one step.
    pub fn apply_tool_value(&self, number: f64) -> Result<(), String> {
        let mut controller = self.core.controller.borrow_mut();
        controller
            .apply_typed_tool_value(number)
            .map(|_| ())
            .map_err(|error| cad_error_text(&error))
    }

    /// Undo the active capture's most recent step.
    ///
    /// This is the prompt's own `Undo` option: a LINE vertex (dropping the most
    /// recent segment) or a HATCH *Pick points* internal point (the official
    /// `-HATCH` `Pick internal point or [Select objects/Undo/settings]`). It is a
    /// capture-state drop, never a database edit; a kind with no per-step undo
    /// refuses by name, and Esc cancels the whole capture.
    pub fn undo_tool_point(&self) -> Result<(), String> {
        let mut controller = self.core.controller.borrow_mut();
        controller
            .undo_draw_point()
            .map_err(|error| cad_error_text(&error))
    }

    /// Choose one `SLICE` cutting-plane option on the active capture
    /// (`3points`/`xy`/`yz`/`zx`/`zaxis`/`view`; `object`/`surface` refuse by
    /// name). Capture state only: no document write, no transaction.
    pub fn apply_slice_plane_option(&self, plane: cad_app::SlicePlane) -> Result<(), String> {
        let mut controller = self.core.controller.borrow_mut();
        controller
            .apply_slice_plane_option(plane)
            .map_err(|error| cad_error_text(&error))
    }
}
