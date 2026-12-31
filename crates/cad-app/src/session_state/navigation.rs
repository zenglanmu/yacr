//! Continuous navigation runs and their one-step view-history rule.
//!
//! Pointer move events dispatch one `PAN`/`ORBIT` command each. The first
//! command of a run records the pre-change view; the rest merge into that same
//! step. A pointer release (`cancel_tool`), a switch between pan and orbit, an
//! explicit typed ViewCube `cad_orbit` `end` frame, or any other command closes
//! the run.
//!
//! A host that *does* know the gesture's boundary can bracket it explicitly
//! (`phase begin`…`phase end`, e.g. the frontend pinch samples): the bracket
//! owns one step whatever sub-command changes the view (pan, zoom, orbit), so a
//! pinch that both pans and zooms is one `VIEWBACK`/`VIEWFORWARD` segment, an
//! empty or unchanged gesture records nothing, and two consecutive bracketed
//! gestures are two segments even with no intervening command.
//! This module holds only the session markers and their operations;
//! [`SessionState`](super::SessionState) owns the fields and the command layer
//! decides when to call them.

use super::SessionState;

/// The continuous navigation kind currently recorded as one `ZOOM PREVIOUS`
/// step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavigationStepKind {
    Pan,
    Orbit,
    /// One bracketed pinch gesture (pan + zoom samples between `begin` and
    /// `end`).
    Pinch,
}

impl SessionState {
    /// Open (or continue) one continuous pan/orbit run.
    ///
    /// Returns `true` when this command is the **first** of its kind in the run
    /// (the caller records the pre-change view); `false` when an earlier command
    /// already recorded it. Switching pan ↔ orbit starts a new step.
    pub(crate) fn begin_navigation_step(&mut self, kind: NavigationStepKind) -> bool {
        let first = self.navigation_step != Some(kind);
        self.navigation_step = Some(kind);
        first
    }

    /// Close the continuous pan/orbit run (a discrete command or a gesture end).
    pub(crate) fn end_navigation_step(&mut self) {
        self.navigation_step = None;
    }

    /// Open an explicit continuous gesture (`phase begin`).
    ///
    /// A new begin always starts a fresh segment: any previous open run is
    /// dropped and the recorded marker is cleared, so the next real camera
    /// change records the view the gesture started from. An empty gesture
    /// records nothing, because nothing is pushed until a command really changes
    /// the view.
    pub(crate) fn begin_navigation_gesture(&mut self, kind: NavigationStepKind) {
        self.navigation_gesture = Some(kind);
        self.navigation_step = None;
    }

    /// Continue an explicit gesture (`phase update`). Opens it when no `begin`
    /// frame arrived, so one lost begin cannot silently stop recording.
    pub(crate) fn continue_navigation_gesture(&mut self, kind: NavigationStepKind) {
        if self.navigation_gesture.is_none() {
            self.navigation_gesture = Some(kind);
            // A bracket that opens on an `update` (a lost `begin`) starts a
            // fresh segment instead of merging into an unrelated legacy run.
            self.navigation_step = None;
        }
    }

    /// Whether an explicit gesture (`begin`…`end`) is open.
    pub(crate) fn navigation_gesture_open(&self) -> bool {
        self.navigation_gesture.is_some()
    }

    /// Close the explicit gesture and any open run (`phase end`, cancel).
    ///
    /// Keeps the view history the gesture already recorded: cancelling or
    /// ending a gesture never rolls the camera back and never drops a segment.
    pub(crate) fn end_navigation_gesture(&mut self) {
        self.navigation_gesture = None;
        self.navigation_step = None;
    }

    /// Close an explicit gesture bracket without touching a legacy pan/orbit run.
    ///
    /// Used when a new input gesture starts (a pointer press, a wheel notch): the
    /// bracket's already-recorded segment stays in the history and the new
    /// gesture can never merge into it, while the legacy `Pan`/`Orbit` run rule
    /// is left exactly as it was.
    pub(crate) fn close_navigation_gesture(&mut self) {
        if self.navigation_gesture.is_some() {
            self.navigation_gesture = None;
            self.navigation_step = None;
        }
    }

    /// Record-or-merge decision for one camera-changing navigation command.
    ///
    /// With an explicit gesture open, the first real change of the gesture
    /// records the pre-gesture view and every later change merges, whatever
    /// sub-command made it (pan, zoom, orbit). Without one, the legacy rule is
    /// unchanged: `Pan`/`Orbit` record on the first command of their run and
    /// merge same-kind continuations (a `Zoom` records every discrete step at
    /// its own call site).
    pub(crate) fn begin_navigation_change(&mut self, kind: NavigationStepKind) -> bool {
        match self.navigation_gesture {
            Some(gesture) => {
                if self.navigation_step.is_some() {
                    false
                } else {
                    self.navigation_step = Some(gesture);
                    true
                }
            }
            None => self.begin_navigation_step(kind),
        }
    }
}
