#![allow(unused_imports, unused_macros)]
use super::*;

mod a_proxy_cache_snap_target_and_candidate_claim_ap;
mod aperture_token_widens_the_snap_pick_aperture;
mod osnap_mode_filters_snap_candidates;
mod snap_candidates_near_finds_endpoint_and_midpoint;
pub(crate) use a_proxy_cache_snap_target_and_candidate_claim_ap::{
    a_mixed_direct_and_kernel_mesh_snap_reports_the_least_authoritative_source,
    a_pick_list_that_is_not_parallel_to_the_points_is_refused,
    a_proxy_cache_snap_target_and_candidate_claim_approximate_precision,
    a_raw_pick_beside_an_analytic_snap_reports_user_points,
    non_body_snap_targets_keep_their_pick_geometry_source,
};
pub(crate) use aperture_token_widens_the_snap_pick_aperture::{
    a_measurement_from_body_snaps_records_mesh_provenance_and_weakest_precision,
    a_measurement_with_no_snapped_point_stays_a_user_point_measurement,
    a_proxy_cache_snap_reports_proxy_cache_provenance,
    a_pure_analytic_snap_reports_analytic_provenance, an_acis_body_is_not_an_edge_snap_target,
    aperture_token_widens_the_snap_pick_aperture, drawing_with, edge_body, input_snap,
    measure_command, one_snapped_and_one_raw_pick_keeps_the_snap_claim_at_its_measured_strength,
    straight_edge,
};
#[cfg(feature = "formats-skp")]
pub(crate) use aperture_token_widens_the_snap_pick_aperture::{
    a_triangle_only_skp_mesh_is_not_an_edge_snap_target,
    skp_body_and_wire_carriers_expose_endpoint_and_midpoint_snaps,
};
pub(crate) use osnap_mode_filters_snap_candidates::{
    clearing_every_modelled_bit_returns_no_candidates_or_hints,
    default_osm_mode_4133_keeps_endpoint_and_filters_midpoint,
    hints_follow_the_current_mode_without_a_second_resolution,
    snap_enabled_master_off_overrides_enabled_mode_bits,
    turning_on_the_midpoint_bit_makes_midpoint_resolve_and_hint,
    unmodelled_bits_are_stored_preserved_and_never_filter_or_crash,
};
pub(crate) use snap_candidates_near_finds_endpoint_and_midpoint::{
    cached_snap_matches_the_uncached_reference_on_probe_points,
    controller_snap_hints_are_empty_without_a_live_cursor,
    controller_snap_hints_follow_the_measurement_cursor, controller_with_single_line,
    draw_tool_cursor_yields_snap_hints_and_the_flag_clears_them,
    hint_overlay_reuses_the_move_query_and_agrees_with_the_committed_point,
    resolve_snap_finds_the_demo_line_endpoint_and_is_empty_far_away,
    resolve_snap_is_disabled_with_the_session_flag_and_rejects_non_finite_points,
    resolve_snap_needs_a_viewport_and_a_candidate_only,
    snap_candidates_near_finds_endpoint_and_midpoint_of_the_demo_line,
    snap_candidates_near_only_offers_model_space_targets,
    snap_candidates_near_rejects_a_bad_cursor_or_tolerance,
    snap_candidates_near_returns_nothing_far_from_geometry,
    snap_hint_kind_reports_the_best_candidate_or_none_without_rescanning,
    snap_targets_are_built_once_per_scene_and_rebuilt_after_a_change,
    tool_cursor_and_capture_store_the_snapped_point,
};
