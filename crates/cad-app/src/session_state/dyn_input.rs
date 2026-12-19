//! The dynamic-input projection (`cad_status.dynamicInput`) as its own
//! `impl SessionState` block.
//!
//! The near-cursor value fields need three facts from the session and nothing
//! else: which fields the pending capture step accepts
//! ([`DrawTool::dyn_fields`]), the **relative base point** of the current point
//! entry, and the live offset from that base to the input cursor. The base is
//! [`SessionState::ortho_previous_point`] — the same authority the polar and
//! `ORTHO` constraints start from — so the field readout and the committed point
//! can never use two different origins.
//!
//! # Why the delta is not the constraint
//!
//! The constraint pipeline is *object snap → grid snap → directional constraint*.
//! The field readout belongs to the first two steps: a click would commit the
//! snapped point, so the readout is measured on the **input** cursor
//! ([`SessionState::polar_input_point`], the grid-snapped form the polar hint
//! already uses). The directional constraint (polar tracking / `ORTHO`) is
//! deliberately **not** applied: it is what the committed point *additionally*
//! obeys, and folding it in would make the readout disagree with the cursor the
//! user is actually moving.
//!
//! # Scope
//!
//! Drawing captures only. A measurement capture has the same base rule
//! ([`SessionState::ortho_previous_point`] covers it) but no typed-value field, so
//! it reports no block; an idle/selecting/panning session reports none either.

use super::*;
use crate::dyn_input::{DynDelta, DynInputHint};

impl SessionState {
    /// The dynamic-input projection for the pending capture step, or `None`.
    ///
    /// `None` means "the near-cursor fields have nothing to show": no drawing
    /// capture is active (idle, selecting, panning, measuring), so no field, base
    /// or delta is invented for it.
    ///
    /// A live capture always reports a block, even when it carries no editable
    /// field: a ready capture (`press Enter to confirm`) and an entity-pick step
    /// both report `fields: []`, which is exactly what lets the chrome decline to
    /// own keys there instead of guessing. `pickOnly` stays reserved for the
    /// entity-pick step — a ready capture is not a pick.
    pub fn dyn_input_hint(&self) -> Option<DynInputHint> {
        let tool = match &self.tool {
            ToolState::Drawing(capture) => &capture.tool,
            _ => return None,
        };
        let base = self.ortho_previous_point();
        Some(DynInputHint {
            fields: tool.dyn_fields(),
            base,
            delta: self.dyn_pointer_delta(base),
            pick_only: tool.requires_entity_pick(),
        })
    }

    /// The constraint-free live offset from `base` to the input cursor.
    ///
    /// `None` without a base point (the first entry has no relative readout),
    /// without a live cursor, or at zero distance: the direction of a zero-length
    /// offset is undefined, so an angle would have to be invented.
    pub(crate) fn dyn_pointer_delta(&self, base: Option<Point3>) -> Option<DynDelta> {
        let base = base?;
        // The input cursor is the same one the polar hint measures from: raw
        // cursor → PolarSnap bypass or grid snap. No directional constraint.
        let input = self.polar_input_point(self.tool_cursor_point()?);
        let dx = input.x - base.x;
        let dy = input.y - base.y;
        let distance = (dx * dx + dy * dy).sqrt();
        if !distance.is_finite() || distance <= 0.0 {
            return None;
        }
        let mut angle_degrees = dy.atan2(dx).to_degrees();
        if angle_degrees < 0.0 {
            angle_degrees += 360.0;
        }
        Some(DynDelta {
            distance,
            angle_degrees,
        })
    }

    /// The point a typed **direct distance** names: `distance` along the
    /// constrained preview direction from `base`.
    ///
    /// This is the "direct distance entry" the near-cursor fields offer: the user
    /// names a length and the *direction* stays whatever the live preview already
    /// is. The direction therefore comes from
    /// [`SessionState::constrained_point`] — grid snap **and** the active
    /// polar/`ORTHO` constraint — because the committed point must land on the same
    /// ray the rubber band shows; the length is then the typed one, exactly.
    ///
    /// `None` when there is no live cursor or when the constrained preview sits on
    /// the base point itself (a zero-length direction names no ray). Nothing is
    /// clamped: a non-finite or non-positive `distance` is the caller's refusal.
    pub(crate) fn dyn_distance_point(&self, base: Point3, distance: f64) -> Option<Point3> {
        if !distance.is_finite() || distance <= 0.0 {
            return None;
        }
        let preview = self.constrained_point(Some(base), self.tool_cursor_point()?);
        let dx = preview.x - base.x;
        let dy = preview.y - base.y;
        let dz = preview.z - base.z;
        let length = (dx * dx + dy * dy).sqrt();
        if !length.is_finite() || length <= 0.0 {
            return None;
        }
        let scale = distance / length;
        Some(Point3 {
            x: base.x + dx * scale,
            y: base.y + dy * scale,
            z: base.z + dz * scale,
        })
    }
}
