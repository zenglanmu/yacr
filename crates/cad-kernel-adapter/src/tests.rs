//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;

mod an_arc_bounded_cap_tessellates_while_its_curved;
mod brep_cube_placement_is_applied;
mod stamp;
pub(crate) use an_arc_bounded_cap_tessellates_while_its_curved::{
    an_arc_bounded_cap_tessellates_while_its_curved_neighbour_is_named_missing,
    brep_nurbs_face_is_partial_and_names_solidcore_tess,
};
pub(crate) use brep_cube_placement_is_applied::{
    brep_all_unsupported_is_unsupported_not_empty_success,
    brep_budget_exceeded_is_reported_not_truncated, brep_cube_facets_carry_stable_face_sources,
    brep_cube_placement_is_applied, brep_cylinder_facets_carry_the_face_id,
    brep_partial_reports_missing_face_and_open_edge,
    brep_sphere_is_closed_and_monotone_in_tolerance, brep_tessellator_honours_cancellation,
    brep_tessellator_never_parses_raw_bytes, empty_brep_is_failed_not_success,
};
pub(crate) use stamp::{
    bad_tolerance_is_rejected, brep_cube_facets_wind_outward_with_matching_normals,
    brep_cube_is_a_closed_success, brep_request, budget_exceeded_is_reported_with_stable_code,
    cancellation_wins_before_validation, cube_brep, default_registration_claims_no_capability,
    degradation_reports_stable_codes, empty_payload_is_failed_not_success,
    entry_point_routes_through_the_seam, line_loop, missing_handle_is_reported, no_cancel,
    non_empty_sat_is_unsupported_not_empty_success, partial_outcome_exposes_mesh_and_degradation,
    plane_face, pt, request, stamp, unknown_exchange_is_unsupported_exchange,
    zero_budget_is_rejected,
};
