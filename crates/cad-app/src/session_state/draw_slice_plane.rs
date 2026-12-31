//! The `SLICE` cutting-plane option on the active capture (`draw.slice`).
//!
//! This is capture state, never document state: choosing `XY`/`YZ`/`ZX`/`Zaxis`/
//! `View` changes how many plane points the capture takes and how the confirmed
//! intent describes its plane. No transaction, no revision, no history.
//!
//! The option lives on the capture (not in the session `ToolParameter` store),
//! so it is dropped with the capture on cancel/confirm and never persists to
//! the next SLICE invocation. The typed keyword arrives on the existing
//! `cad_tool_option` lane; the Chrome never mirrors the choice.

use super::*;

use crate::draw_tool::SlicePlane;

impl SessionState {
    /// Choose one `SLICE` cutting-plane option on the live capture.
    ///
    /// Refusals are named and leave the capture untouched:
    /// `slice.option` (no SLICE capture is active, or a plane point was already
    /// captured) and `slice.option_unsupported` (`Object`/`Surface`, which this
    /// build recognises but does not implement).
    pub fn apply_slice_plane_option(&mut self, plane: SlicePlane) -> CadResult<()> {
        let kind = self.draw_kind();
        if kind != Some(DrawToolKind::Slice) {
            let active = kind.map_or_else(
                || "no drawing capture is active".to_string(),
                |kind| format!("'{}' is not a SLICE capture", kind.key()),
            );
            return Err(CadError::InvalidInput(format!(
                "slice.option: {active}; start SLICE before choosing a cutting-plane option"
            )));
        }
        let result = match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.set_slice_plane(plane),
            _ => Err(CadError::InvalidInput(
                "slice.option: no SLICE capture is active".into(),
            )),
        };
        if result.is_ok() {
            // The capture arity (and so `remaining`/readiness) changed: bump the
            // tool generation so the published preview and `cad_status.tool`
            // reflect the new step immediately.
            self.bump_tool_generation();
        }
        result
    }

    /// The live capture's non-default `SLICE` cutting-plane option, or `None`
    /// (no SLICE capture, the default `3points`, or any other tool).
    ///
    /// Only the supported plane options can be stored, so this is either the
    /// default or one of `xy`/`yz`/`zx`/`zaxis`/`view`.
    pub fn draw_slice_plane(&self) -> Option<SlicePlane> {
        match &self.tool {
            ToolState::Drawing(capture) if capture.tool.kind() == DrawToolKind::Slice => {
                let plane = capture.tool.slice_plane();
                (!plane.is_default() && plane.is_supported_capture()).then_some(plane)
            }
            _ => None,
        }
    }
}
