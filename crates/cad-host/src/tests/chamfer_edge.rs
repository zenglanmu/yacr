//! ADR-0036 P2.0 host contracts for `CHAMFEREDGE`.
//!
//! `CHAMFEREDGE`'s one pick is a **pixel** pick: the captured seed is the
//! `PickHit.point` the ordinary pick funnel resolved, and the target body is the
//! current selection. These tests drive the real `HostCore` request path (no UI,
//! no GPU) and pin that shape against a perspective view, where the historical
//! `world_point` route (`Viewport::screen_to_work_plane`) would hard-stamp a
//! fabricated `z` — or error outright.
//!
//! Synthetic contract over `HostCore`; not visual/GPU evidence.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::{AppMode, Camera, DrawToolKind, Projection};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, Completeness, DatabaseId, EntityId, InstancePath,
    LayerId, Mesh, ObjectId, Precision, Registration, Revision, SemanticGeometry, SpaceId,
    SubElementId,
};
use cad_kernel_adapter::{
    ModelerCapabilities, ModelerPrimitives, SolidModeler, SolidOutcome, SolidRequest, SolidResult,
    SolidUnsupportedReason,
};

mod a_click_on_another_body_is_refused_and_the_captu;
mod mesh_body;
pub(crate) use a_click_on_another_body_is_refused_and_the_captu::{
    a_carrier_without_a_modeler_refuses_at_tool_start_without_a_click,
    a_carrier_without_a_modeler_refuses_push_pull_on_a_profile_first,
    a_click_on_another_body_is_refused_and_the_capture_stays_armed,
    a_click_on_empty_space_is_pick_missed_and_changes_nothing,
    a_second_click_names_the_ready_state_without_running_another_pick,
    an_empty_selection_refuses_at_tool_start_even_with_a_modeler_slot_checked_first,
    closed_rect_profile, confirming_push_pull_on_a_profile_asks_the_kernel_for_the_extrusion,
    press_pull_captures_the_pixel_hit_point_and_refuses_another_body,
    press_pull_keeps_the_face_capture_for_a_body_selection,
    press_pull_start_refuses_a_carrier_without_a_modeler_by_name,
    press_pull_starts_on_a_mesh_face_without_a_solid_modeler,
    press_pull_starts_the_extrusion_on_a_closed_profile_selection, start_press_pull,
    the_chamfer_edge_kind_is_work_only_so_a_viewer_tool_start_is_refused, PROFILE,
};
pub(crate) use mesh_body::{
    box_body, captured_points, chamfer_edge_captures_the_pixel_hit_point_not_the_work_plane,
    click_logical, hovering_in_a_perspective_view_does_not_error_or_feed_a_z_plane_point,
    inject_fake_modeler, install_bodies, mesh_body, metrics_revision, p3, perspective_view,
    screen_of, select_body, start_chamfer_edge, FakeModeler, BODY_A, BODY_B, MESH_BODY,
};
