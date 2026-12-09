//! Typed tool input: exact world points and the LINE Close/Undo options.
//!
//! These are the command-line's input channels while a draw tool owns the
//! pointer. A coordinate is **exact** (no object snap, no grid/ortho
//! constraint): the user named it. Close/Undo are capture-state edits, not
//! database writes. Both carriers reach the same session methods: the desktop
//! drains its bounded queue on the owner tick, `dom-canvas` applies inline.

use super::*;
use cad_domain::Point3;

impl CadSession {
    /// Capture a typed world point, or a relative offset from the current
    /// drawing tool's last captured point.
    ///
    /// `relative` is resolved here, against the live capture, so the frontend
    /// never has to mirror capture state. With no captured point a relative
    /// input is refused by name instead of being treated as absolute.
    pub fn capture_tool_point(&self, x: f64, y: f64, z: f64, relative: bool) -> Result<(), String> {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return Err("tool.point_not_finite: a typed coordinate must be finite".to_string());
        }
        let mut controller = self.core.controller.borrow_mut();
        let point = if relative {
            let base = controller.last_draw_point().ok_or_else(|| {
                "tool.point_relative_without_base: a relative coordinate needs a previous point"
                    .to_string()
            })?;
            Point3 {
                x: base.x + x,
                y: base.y + y,
                z: base.z + z,
            }
        } else {
            Point3 { x, y, z }
        };
        controller
            .capture_tool_point_exact(point)
            .map(|_| ())
            .map_err(|error| cad_error_text(&error))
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

    /// Drop the most recent LINE vertex (the most recent segment).
    pub fn undo_tool_point(&self) -> Result<(), String> {
        let mut controller = self.core.controller.borrow_mut();
        controller
            .undo_draw_point()
            .map_err(|error| cad_error_text(&error))
    }
}
