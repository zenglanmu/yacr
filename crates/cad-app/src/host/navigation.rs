#![allow(unused_imports, unused_macros)]
use super::*;

impl HostController {
    /// Close the continuous pan/orbit navigation run.
    ///
    /// `pan`/`orbit` commands open a run on their first delta and merge the rest
    /// into one `ZOOM PREVIOUS` step; another command already closes it in
    /// [`Application::execute`]. A typed ViewCube orbit now has an explicit
    /// terminal frame too (`cad_orbit` `phase: "end"`), and this is the host
    /// funnel it calls: it clears the session marker only, never the camera or
    /// the view history.
    ///
    /// Idempotent: ending a run that is not open is a no-op.
    pub fn end_navigation_gesture(&mut self) {
        self.session.end_navigation_step();
    }
}
