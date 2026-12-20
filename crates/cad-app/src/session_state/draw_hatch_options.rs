//! HATCH *Pick points* creation-time boundary options on the session state.
//!
//! `HATCHBOUNDARYSET` / `HATCHREMOVEBOUNDARIES` / `HATCHADDBOUNDARIES` consume
//! the session's **current real selection** and edit the active `HatchPick`
//! capture's [`HatchPickOptions`]. Nothing is written to the document: the
//! options ride the confirmed `HatchPoints` payload (and a dropped capture
//! drops them). The option simply appends/replaces refs; candidate and conflict
//! validation stays in the command pipeline against the real document/plane.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_id::hatch::{HatchPickOption, HatchPickOptions};

impl SessionState {
    /// Apply one creation-time boundary option from the current selection to
    /// the active `HatchPick` capture.
    ///
    /// Named refusals (`hatch.pick_not_active`, plus the capture's
    /// `hatch.set_empty` / `hatch.remove_empty` / `hatch.add_empty` for an
    /// empty selection) leave the session untouched.
    pub fn apply_hatch_pick_option(&mut self, option: HatchPickOption) -> CadResult<()> {
        let kind = self.draw_kind();
        if kind != Some(DrawToolKind::HatchPick) {
            let active = kind.map_or_else(
                || "no drawing capture is active".to_string(),
                |kind| format!("'{}' is not a HATCH pick-points capture", kind.key()),
            );
            return Err(CadError::InvalidInput(format!(
                "hatch.pick_not_active: {active}; start HATCH and pick internal points before \
                 changing the boundary options"
            )));
        }
        let refs = self.selection.refs().to_vec();
        match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.apply_hatch_pick_option(option, refs),
            _ => Err(CadError::InvalidInput(
                "hatch.pick_not_active: no drawing capture is active".into(),
            )),
        }
    }

    /// The active `HatchPick` capture's creation-time boundary options, or
    /// `None` for every other kind / no drawing capture.
    pub fn hatch_pick_options(&self) -> Option<&HatchPickOptions> {
        match &self.tool {
            ToolState::Drawing(capture) if capture.tool.kind() == DrawToolKind::HatchPick => {
                capture.tool.hatch_pick_options()
            }
            _ => None,
        }
    }
}
