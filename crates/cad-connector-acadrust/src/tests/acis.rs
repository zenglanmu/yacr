//! ACIS neutral lift and kernel tessellation (F15 reachable subset).

#![allow(unused_imports, unused_macros)]
use super::*;
// ---- ACIS neutral lift and kernel tessellation (F15 reachable subset) ----

use cad_kernel_adapter::{
    BrepSurface, BrepTessellator, GeometryHandle, SolidExchange, SolidTessellator,
    TessellationBudget, TessellationOutcome, TessellationRequest, TessellationResult,
    TessellationTolerance,
};

mod imported_acis_body_carries_brep_face_sources_aft;
mod supported_acis_solid_becomes_an_exact_body_with;
mod tess_brep;
pub(crate) use imported_acis_body_carries_brep_face_sources_aft::imported_acis_body_carries_brep_face_sources_after_tessellation;
pub(crate) use supported_acis_solid_becomes_an_exact_body_with::{
    a_solid_without_exact_geometry_is_demoted_to_unknown,
    acis_entity_classes_map_to_the_body_kind_they_prove,
    curved_acis_body_keeps_its_exact_geometry_and_declares_the_approximation,
    importing_a_curved_acis_solid_keeps_the_body_and_reports_the_approximation,
    importing_two_acis_solids_keeps_each_exact_body_and_its_source_class,
    raw_unparseable_acis_stays_opaque_with_the_kernel_reason_and_no_mesh,
    supported_acis_solid_becomes_an_exact_body_with_a_tessellated_display,
};
pub(crate) use tess_brep::{
    acis_box_lifts_to_six_planar_faces_and_tessellates_closed, builder,
    cone_lifts_to_a_base_cap_and_a_lateral_face_that_tessellates_closed,
    cylinder_caps_and_side_tessellate_closed, empty_acis_data_stays_raw_and_empty,
    fixture_box_with_square_hole_tessellates_closed_with_holes, fixture_cone_is_a_closed_success,
    fixture_cube_parses_to_a_closed_six_face_solid, fixture_torus_is_a_closed_success,
    fixture_truncated_cone_is_a_closed_success, mesh_bounds, mesh_volume,
    non_solid_entities_have_no_acis_exchange, opaque_payload_retains_the_raw_acis_bytes,
    partial_reasons, region_body_and_surface_entities_share_the_acis_lift,
    sab_payload_lifts_through_the_binary_reader, solid3d_entity_round_trips_through_sat_text,
    sphere_lifts_to_one_loopless_face_and_tessellates, tess_brep,
    torus_lifts_to_one_loopless_face_and_tessellates_closed,
};
