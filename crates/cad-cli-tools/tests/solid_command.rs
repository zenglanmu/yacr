//! ADR-0036 phase C1 integration contract: the seven primitive commands create
//! real exact bodies through the **real** `solidcore` modeler.
//!
//! **Evidence boundary**: this is a Linux x86-64 contract test. It links the
//! pinned `solidcore` revision through `cad-kernel-solidcore` and drives
//! `cad_app::Application` directly (no GPU, no window, no carrier). It is not a
//! product acceptance: Windows/macOS/Android/Web modeler wiring is
//! **NOT VERIFIED**, and nothing here says anything about rendering, pixels or
//! performance.
//!
//! The kernel is only reachable from this test target: `cad-cli-tools` itself
//! links no kernel (the seam is trait-only), and the modeler is injected exactly
//! the way `app-linux` injects it.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_app::host::{HostController, SolidBooleanPoll};
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, SelectionSet, ToolParameter, ToolValue,
};
use cad_domain::{
    Body3d, Completeness, DocumentId, EntityId, InstancePath, Point3, Precision, SelectionRef,
    SemanticGeometry,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

#[path = "solid_command/solid_command_chamfer_edge_cuts_one_real_box_edge_in_place.rs"]
mod solid_command_chamfer_edge_cuts_one_real_box_edge_in_place;
#[path = "solid_command/solid_command_convtomesh.rs"]
mod solid_command_convtomesh;
pub(crate) use solid_command_convtomesh::convtomesh_converts_a_real_solidcore_box_into_a_mesh_row_and_undoes;
#[path = "solid_command/solid_command_chamfer_edge_cuts_two_real_box_edges_in_one_transaction.rs"]
mod solid_command_chamfer_edge_cuts_two_real_box_edges_in_one_transaction;
#[path = "solid_command/solid_command_fillet_edge_rounds_one_real_box_edge_in_place.rs"]
mod solid_command_fillet_edge_rounds_one_real_box_edge_in_place;
#[path = "solid_command/solid_command_fillet_edge_rounds_two_real_box_edges_in_one_transaction.rs"]
mod solid_command_fillet_edge_rounds_two_real_box_edges_in_one_transaction;
#[path = "solid_command/solid_command_p.rs"]
mod solid_command_p;
#[path = "solid_command/solid_command_wait_boolean_done.rs"]
mod solid_command_wait_boolean_done;
pub(crate) use solid_command_chamfer_edge_cuts_one_real_box_edge_in_place::{
    a_real_curved_cylinder_chamfer_finds_no_pickable_edge,
    a_real_face_centre_seed_is_solid_edge_not_found_and_writes_nothing,
    chamfer_edge_cuts_one_real_box_edge_in_place,
};
pub(crate) use solid_command_chamfer_edge_cuts_two_real_box_edges_in_one_transaction::{
    a_failing_second_edge_writes_nothing_through_the_real_kernel,
    chamfer_edge_cuts_two_real_box_edges_in_one_transaction,
};
pub(crate) use solid_command_fillet_edge_rounds_one_real_box_edge_in_place::fillet_edge_rounds_one_real_box_edge_in_place;
pub(crate) use solid_command_fillet_edge_rounds_two_real_box_edges_in_one_transaction::{
    a_failing_second_round_writes_nothing_through_the_real_kernel,
    fillet_edge_rounds_two_real_box_edges_in_one_transaction,
};
pub(crate) use solid_command_p::{
    a_carrier_without_an_injected_modeler_refuses_the_primitives_by_name,
    a_large_sphere_is_tessellated_at_a_shape_relative_tolerance,
    a_none_payload_is_refused_before_any_kernel_work,
    a_wedge_is_the_same_body_whichever_base_corner_is_first,
    all_seven_primitives_create_a_displayable_body_with_the_expected_precision,
    an_absurdly_large_sphere_stays_bounded,
    box_then_cylinder_create_two_bodies_and_one_undo_removes_the_last, command,
    elev_does_not_move_an_explicitly_placed_solid, has_boundary_edges, modeler_controller,
    overlapping_boxes, p, planarity, primitive_points, run_body, select_bodies, solid_count,
    start_boolean,
};
pub(crate) use solid_command_wait_boolean_done::{
    a_modeler_box_survives_a_dxf_round_trip_as_an_exact_solid3d, chamfer_edge, chamfer_edge_seeds,
    face_count, fillet_edge, fillet_edge_seeds,
    massprop_measures_a_real_curved_cylinder_against_its_closed_form, massprop_object,
    massprop_reports_a_real_box_volume_area_and_requested_accuracy, massprop_volume, mesh_volume,
    revision_of, set_chamfer_distances, set_fillet_radius, solid_ids, stored_brep,
    subtract_commits_one_body_through_the_background_job,
    union_commits_one_body_through_the_background_job, wait_boolean_done,
};
