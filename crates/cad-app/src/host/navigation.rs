#![allow(unused_imports, unused_macros)]
use super::*;

impl HostController {
    /// Close the continuous pan/orbit navigation run.
    ///
    /// `pan`/`orbit` commands open a run on their first delta and merge the rest
    /// into one `ZOOM PREVIOUS` step; another command already closes it in
    /// [`Application::execute`]. A typed ViewCube orbit has an explicit terminal
    /// frame (`cad_orbit` `phase: "end"`), and a bracketed pinch ends with
    /// `probe_input` kind `pinch`, `phase: "end"`; both call this host funnel,
    /// which clears the session markers only — never the camera or the view
    /// history the gesture already recorded.
    ///
    /// Idempotent: ending a run that is not open is a no-op.
    pub fn end_navigation_gesture(&mut self) {
        self.session.end_navigation_gesture();
    }

    /// Open one explicit pinch gesture (`phase: "begin"`).
    ///
    /// Starts a fresh `VIEWBACK`/`VIEWFORWARD` segment: any previous open run is
    /// closed and the recorded marker is cleared, so the first real camera change
    /// of this gesture records the pre-gesture view. A begin with no camera
    /// change records nothing until the gesture ends.
    pub fn begin_pinch_gesture(&mut self) {
        self.session
            .begin_navigation_gesture(crate::session_state::NavigationStepKind::Pinch);
    }

    /// Continue a bracketed pinch (`phase: "update"`), opening the gesture when
    /// no `begin` frame arrived (a lost begin must not silently stop recording).
    pub fn continue_pinch_gesture(&mut self) {
        self.session
            .continue_navigation_gesture(crate::session_state::NavigationStepKind::Pinch);
    }

    /// Whether an explicit navigation gesture (`begin`…`end`) is open.
    ///
    /// The host reads this while applying a pinch's zoom half: inside an open
    /// gesture the zoom merges into the gesture's one history step, while a
    /// legacy stateless pinch or a wheel notch keeps discarding its own step.
    pub fn navigation_gesture_is_open(&self) -> bool {
        self.session.navigation_gesture_open()
    }

    /// Close only an explicit gesture bracket (a new pointer press or wheel
    /// notch starts its own gesture), keeping the legacy pan/orbit run rule
    /// untouched.
    pub fn close_navigation_gesture(&mut self) {
        self.session.close_navigation_gesture();
    }
}
