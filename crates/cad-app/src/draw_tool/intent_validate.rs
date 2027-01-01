//! Intent precondition checks for [`DrawTool`].
//!
//! Split out of `draw_tool/mod.rs` so the public `intent` entry point stays a
//! short orchestrator. Every check here is the same named refusal the tool has
//! always produced; nothing is clamped or fabricated.

use super::*;

impl DrawTool {
    /// Refuse a capture that is not complete enough to describe a commit.
    pub(super) fn validate_intent(&self) -> CadResult<()> {
        let plan = self.capture_plan();
        if self.kind.requires_selection() && self.selection_count == 0 {
            return Err(CadError::InvalidInput(format!(
                "draw kind '{}' needs a non-empty selection",
                self.kind.key()
            )));
        }
        // A SLICE `Object`/`Surface` option captures one entity pick: before
        // that pick both the point count and the pick count are zero, and the
        // pick requirement is the meaningful refusal (the pick supplies the
        // point when it lands).
        let slice_pick = self.kind == DrawToolKind::Slice && self.slice_plane.takes_pick();
        if !slice_pick && self.points.len() < plan.points {
            return Err(CadError::InvalidInput(format!(
                "draw kind '{}' needs at least {} point(s), has {}",
                self.kind.key(),
                plan.points,
                self.points.len()
            )));
        }
        // A polygon/lasso STRETCH capture has no window until its ring is closed:
        // committing the displacement points of an undefined window would be a
        // fabricated edit, so it is refused by name.
        if self.window_mode.is_ring() && !self.ring_closed {
            return Err(CadError::InvalidInput(
                "stretch.window.ring_open: close the crossing window's vertex ring (Enter, or a \
                 click on its first vertex) before committing the stretch"
                    .into(),
            ));
        }
        if self.picks.len() < plan.picks {
            return Err(CadError::InvalidInput(format!(
                "draw kind '{}' needs {} resolved entity pick(s), has {}",
                self.kind.key(),
                plan.picks,
                self.picks.len()
            )));
        }
        if slice_pick && self.points.len() < plan.points {
            return Err(CadError::InvalidInput(format!(
                "draw kind '{}' needs at least {} point(s), has {}",
                self.kind.key(),
                plan.points,
                self.points.len()
            )));
        }
        // A text tool cannot produce an intent without its typed text: `Confirm`
        // must never complete it through the back door (ADR 0019 decision A.1).
        // The host refuses `Confirm` earlier with the prompt-specific reason; this
        // is the same rule at the single intent-construction point.
        if self.text_required_now() && self.text.is_none() {
            return Err(CadError::InvalidInput(format!(
                "tool.text_required: draw kind '{}' needs its text before it can be committed",
                self.kind.key()
            )));
        }
        Ok(())
    }
}
