//! Selection cycling interaction: the `Shift+Space` candidate step, plus the
//! overlap size the hover query records for the badge/status chip.
//!
//! The multi-candidate query itself lives in
//! [`cad_app::picking::pick_candidates_at_screen`] (task-97): it reports every
//! object within the pickbox, nearest first, and its `candidates[0]` is exactly
//! what the single-hit path reports. This module adds the behaviour the chrome
//! drives:
//!
//! * [`HostCore::cycle_selection`] — `Shift+Space`. It resolves the stack at the
//!   **live cursor** through the one multi-candidate pick, then selects the next
//!   candidate. `candidates[0]` is still what a click selects; a step only moves
//!   to a hit the pick really found. The UI can never inject an identity: it
//!   only sees the labels of the stack the pick already returned
//!   ([`HostCore::selection_cycling_candidate_refs`]).
//!
//! A step answers named, stable status sentences when it does nothing
//! (`selectioncycling.disabled`, `selectioncycling.no_cursor`,
//! `selectioncycling.not_selecting`, `selectioncycling.no_overlap`) rather than
//! fabricating a selection. A miss never selects: the only write is a real
//! candidate of a real stack.
//!
//! The step only describes the overlap under **one** pickbox. Moving the live
//! cursor outside that pickbox aperture, starting a capture, or turning the
//! variable off drops it, so the status projection never keeps reporting a
//! live index for a stack the cursor no longer picks.
//!
//! `Ctrl+W` is **not** an input here: the documented toggle (`1 -> -1 -> 1`,
//! `2 -> -2 -> 2`, `0 -> 1`) is the ordinary `SETVAR SELECTIONCYCLING <value>`
//! write, computed from the reported value by the chrome's one helper (the same
//! pattern the `F10` polar chip uses), so the host setter remains the single
//! validator and there is no second toggle implementation on the wire.
//!
//! The hover query records the stack size it saw while the variable is positive
//! ([`HostCore::record_hover_overlap`]), which is the real data behind the
//! badge and the status-bar readout.

use super::*;

impl HostCore {
    /// The live overlap stack as `(candidates, selected index)`.
    ///
    /// `candidates` is `0` when selection cycling is off or nothing overlaps, and
    /// `index` is `Some` only for a live `Shift+Space` step. The hover count is
    /// the **real** multi-candidate pick's answer at the live cursor; it is never
    /// re-derived here.
    pub fn selection_cycling_candidates(&self) -> (usize, Option<usize>) {
        let (candidates, index, _) = self.live_selection_cycle();
        (candidates, index)
    }

    /// The real candidate refs behind [`Self::selection_cycling_candidates`],
    /// in pick order, for the status projection's label rows.
    ///
    /// They are the very refs the multi-candidate pick returned: the live
    /// `Shift+Space` stack while a step is current, otherwise the hover stack.
    /// An off variable or an empty stack yields no refs, never an invented
    /// candidate.
    pub fn selection_cycling_candidate_refs(&self) -> Vec<cad_domain::SelectionRef> {
        self.live_selection_cycle().2
    }

    /// One read of the live stack: `(count, selected index, refs)`. Both public
    /// projections use this, so the count, index and label rows can never come
    /// from two different snapshots.
    fn live_selection_cycle(&self) -> (usize, Option<usize>, Vec<cad_domain::SelectionRef>) {
        let value = self.controller.borrow().session.selection_cycling();
        if value <= 0 {
            // Turning cycling off forgets the live step and the recorded
            // overlap, so switching it back on never resurrects an index or a
            // stack from the old setting.
            self.clear_selection_cycle();
            self.clear_hover_overlap();
            return (0, None, Vec::new());
        }
        if let Some(step) = self.selection_cycle.step.borrow().as_ref() {
            // A step taken under a different setting, drawing/viewport/override
            // identity is stale: only a step the current session owns may be
            // reported.
            if step.value == value && self.selection_cycle_step_is_current(step) {
                return (step.candidates, Some(step.index), step.stack.clone());
            }
        }
        match self.selection_cycle.hover.borrow().as_ref() {
            Some(overlap) => (overlap.candidates, None, overlap.stack.clone()),
            None => (0, None, Vec::new()),
        }
    }

    /// Forget the live cycling step (a click, `Esc`, a tool takeover, a toggle).
    pub(crate) fn clear_selection_cycle(&self) {
        self.selection_cycle.step.borrow_mut().take();
    }

    /// Drop the live cycling step when `point` lies outside the pickbox
    /// aperture of the point the step was taken at.
    ///
    /// A step is "the overlap under this pickbox"; once the live cursor leaves
    /// that pickbox the old index no longer names what the cursor is over, so
    /// the next step starts again from candidate 1 and the status/list stop
    /// reporting the stale index.
    pub(super) fn clear_selection_cycle_outside_aperture(&self, point: [f64; 2]) {
        let aperture = self.tolerance_policy().pickbox_logical_pixels;
        let stale = self
            .selection_cycle
            .step
            .borrow()
            .as_ref()
            .is_some_and(|step| !within_aperture(step.point, point, aperture));
        if stale {
            self.clear_selection_cycle();
        }
    }

    /// Whether the drawing, viewport, scene identity and layer-override
    /// fingerprint the step was resolved against are still the live ones.
    fn selection_cycle_step_is_current(&self, step: &SelectionCycleStep) -> bool {
        let c = self.controller.borrow();
        if c.document_id != step.document || c.viewport_id != step.viewport {
            return false;
        }
        let Some(drawing) = c.drawing() else {
            return false;
        };
        drawing.scene_identity() == step.scene
            && c.session.layer_overrides.fingerprint() == step.overrides
    }

    /// Record the overlap stack size the hover query resolved at `point`.
    ///
    /// Only called while `SELECTIONCYCLING` is positive: the badge data is not
    /// collected at all when the feature is off, so a disabled session costs no
    /// extra pick.
    pub(super) fn record_hover_overlap(
        &self,
        point: [f64; 2],
        stack: Vec<cad_domain::SelectionRef>,
    ) {
        let candidates = stack.len();
        *self.selection_cycle.hover.borrow_mut() = Some(HoverOverlap {
            point,
            candidates,
            stack,
        });
    }

    /// Drop the recorded hover overlap (hover cleared, or the variable turned
    /// off).
    pub(super) fn clear_hover_overlap(&self) {
        self.selection_cycle.hover.borrow_mut().take();
    }

    /// `Shift+Space`: select the next candidate of the overlap stack under the
    /// live cursor.
    ///
    /// * the variable must be positive, else `selectioncycling.disabled`;
    /// * the host must have a validated live cursor, else `selectioncycling.no_cursor`;
    /// * the stack must hold at least two distinct candidates, else
    ///   `selectioncycling.no_overlap` (a single object is today's click
    ///   behaviour, not a cycle).
    ///
    /// A step at the same point, against the same drawing/viewport/override
    /// identity and inside the pickbox aperture advances `index` (wrapping); a
    /// first step starts at index `1`, because index `0` is what the click and
    /// the hover already select.
    pub(super) fn cycle_selection(&self) -> CadResult<()> {
        let value = self.controller.borrow().session.selection_cycling();
        if value <= 0 {
            self.clear_selection_cycle();
            return self.set_external_status(format!(
                "selectioncycling.disabled: SELECTIONCYCLING is {value} (selection cycling is \
                 off); press Ctrl+W or set it to 1 to cycle overlapping objects"
            ));
        }
        let Some(point) = self.cursor_logical.get() else {
            self.clear_selection_cycle();
            return self.set_external_status(
                "selectioncycling.no_cursor: there is no cursor on the drawing surface, so there \
                 is no pickbox to cycle; move the pointer over the overlapping objects first"
                    .to_string(),
            );
        };
        // Cycling is a selection gesture: a point/entity capture owns the click,
        // so Shift+Space must not replace the tool's selection with an unrelated
        // candidate. The chrome gates the key too; this is the host-side rule.
        let selecting = {
            let c = self.controller.borrow();
            c.session.selection_waiting()
                || matches!(
                    &c.session.tool,
                    cad_app::ToolState::Idle | cad_app::ToolState::Selecting
                )
        };
        if !selecting {
            self.clear_selection_cycle();
            return self.set_external_status(
                "selectioncycling.not_selecting: an active capture owns the pointer, so there is \
                 no selection to cycle; finish or cancel the command first"
                    .to_string(),
            );
        }
        self.metrics()?;
        let policy = self.tolerance_policy();
        let (picked, identity) = {
            let c = self.controller.borrow();
            let viewport = c
                .application
                .workspace
                .viewports
                .get(&c.viewport_id)
                .ok_or(CadError::Cancelled)?;
            let drawing = c.drawing().ok_or(CadError::Cancelled)?;
            let identity = (
                c.document_id,
                c.viewport_id,
                drawing.scene_identity(),
                c.session.layer_overrides.fingerprint(),
            );
            let candidates = cad_app::picking::pick_candidates_at_screen(
                &drawing,
                c.document_id,
                &viewport.camera,
                point,
                viewport.logical_size,
                &policy,
                cad_app::BackFacePolicy::Cull,
                &c.session.layer_overrides,
                &c.session.hidden_entities,
                c.application.vendor_representations.as_deref(),
            )?;
            (candidates.candidates, identity)
        };
        let count = picked.len();
        if count < 2 {
            self.clear_selection_cycle();
            return self.set_external_status(format!(
                "selectioncycling.no_overlap: SELECTIONCYCLING is {value} but the pickbox holds \
                 {count} object(s); cycling needs at least two overlapping objects under one \
                 pickbox"
            ));
        }
        let aperture = policy.pickbox_logical_pixels;
        let next = {
            let step = self.selection_cycle.step.borrow();
            match step.as_ref() {
                Some(step)
                    if step.document == identity.0
                        && step.viewport == identity.1
                        && step.scene == identity.2
                        && step.overrides == identity.3
                        && step.value == value
                        && step.candidates == count
                        && within_aperture(step.point, point, aperture) =>
                {
                    (step.index + 1) % count
                }
                _ => 1,
            }
        };
        let target = picked[next].source.clone();
        let stack: Vec<cad_domain::SelectionRef> =
            picked.iter().map(|hit| hit.source.clone()).collect();
        *self.selection_cycle.step.borrow_mut() = Some(SelectionCycleStep {
            document: identity.0,
            viewport: identity.1,
            scene: identity.2,
            overrides: identity.3,
            point,
            value,
            candidates: count,
            index: next,
            stack,
        });
        // The one selection funnel: the ordinary `SELECT` command, exactly like a
        // click. Nothing here invents a selection or opens a transaction.
        self.immediate_command(CommandId::Select, CommandPayload::Selection(vec![target]))
    }
}

/// Whether `point` is inside the pickbox aperture around `origin` (logical px).
fn within_aperture(origin: [f64; 2], point: [f64; 2], aperture: f64) -> bool {
    let dx = point[0] - origin[0];
    let dy = point[1] - origin[1];
    dx * dx + dy * dy <= aperture * aperture
}
