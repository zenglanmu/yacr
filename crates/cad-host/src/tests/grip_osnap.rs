//! Object snap (OSNAP) on a grip drag.
//!
//! The rule is **not** re-implemented here and neither is it in the drag: the
//! host routes the drag target through the capture path's one resolver
//! (`cad_app`'s `HostController::resolve_snap`) and then through the capture
//! path's one constraint helper (`SessionState::constrained_point`). These
//! contracts pin the *wiring*: which candidates participate, which gate applies,
//! which aperture, the order of object snap / grid snap / ORTHO, the self-snap
//! question, and that the preview and the commit still read one stored target.
//!
//! Every snapped expectation is an **exact** world point compared with `==`: a
//! candidate point is stored geometry, so a fixture can name it literally. The
//! unsnapped expectations are the point the test itself resolves from the pixel
//! through the same `Viewport::screen_to_world` seam the host uses, and every
//! such test also guards the fixture (the raw point must differ from the
//! candidate, and the distance must be on the intended side of the aperture), so
//! no case can pass by accident.
//!
//! The document is blanked first: the demo drawing's geometry would contribute
//! its own candidates (and its 4000-unit extents would change the fitted
//! `world_per_px`, hence the aperture). These are synthetic contracts over
//! `HostCore` (no window, no GPU), not render/visual acceptance evidence.
#![allow(unused_imports, unused_macros)]
use super::*;

mod a_candidate_on_the_dragged_entity_itself_is_used;
mod revision_now;
pub(crate) use a_candidate_on_the_dragged_entity_itself_is_used::{
    a_candidate_on_the_dragged_entity_itself_is_used_like_the_capture_path,
    a_snapping_drag_still_does_not_navigate_and_still_swallows_the_click,
};
pub(crate) use revision_now::{
    a_candidate_at_another_elevation_contributes_only_its_plan_position,
    a_candidate_outside_the_aperture_falls_back_to_the_raw_target,
    an_osnap_candidate_replaces_the_raw_pointer_target, aperture, create_line_at, dist, drag_to,
    drawing_revision, grip_markers, object_snap_then_grid_then_ortho_is_the_documented_order,
    point, primary, release_at, revision_now, scene, selected_refs, switches,
    with_object_snap_off_the_drag_commits_the_raw_pointer_target, world_of, Scene,
};
