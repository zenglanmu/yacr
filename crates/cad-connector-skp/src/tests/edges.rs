//! Contract tests for real SketchUp edges carried as display geometry
//! (ADR-0049). Every fixture is synthetic; no vendor product was involved.

#![allow(unused_imports, unused_macros)]
use super::*;

// ---- Real edges as body display data (ADR-0049) ---------------------------
//
// Every fixture here is synthetic (`skpwright::Model` built in memory, or the
// pinned writer's own bytes). None of it is vendor acceptance: the writer and
// reader are the same crate.

use cad_domain::{BodyKind, Mesh, Point3};

mod an_edge_only_written_model_imports_as_wire_bodie;
mod square;
mod unit_triangle;
pub(crate) use an_edge_only_written_model_imports_as_wire_bodie::{
    a_body_keeps_a_failed_faces_real_ring_records_without_a_wire_group,
    a_group_whose_boundary_records_are_all_hidden_falls_back_to_a_mesh_and_is_reported,
    a_mixed_face_and_wire_import_reports_both_carriers,
    an_edge_only_written_model_imports_as_wire_bodies, request_with_limits,
    the_edge_flag_note_also_covers_malformed_records,
    the_edge_flag_note_is_absent_for_plain_records_and_present_when_a_flag_occurred,
    the_edge_segment_budget_refuses_by_name_and_writes_nothing,
};
pub(crate) use square::{
    a_boundary_shared_by_two_material_groups_is_stored_by_both,
    a_curve_edge_is_stored_as_its_chord_and_counted,
    a_quad_with_its_four_ring_edges_becomes_a_body_with_four_edges,
    a_ring_segment_without_a_record_keeps_the_mesh_carrier_and_is_reported,
    a_wire_group_is_coloured_by_its_own_edge_material,
    a_written_quad_imports_as_a_display_body_with_its_four_edges,
    an_edge_record_on_a_failed_face_becomes_a_wire_group, mesh_edge,
    only_the_visible_standalone_edge_becomes_a_wire_body, painted_face, read, scene_model,
    segment_pairs, square, written_edges_only,
};
pub(crate) use unit_triangle::{
    a_triangle_only_skp_carrier_stays_unsupported_and_a_ceiling_cannot_force_it,
    the_release_ceiling_narrows_a_partial_measure_claim, unit_triangle,
};
