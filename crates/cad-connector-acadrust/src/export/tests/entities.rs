//! Per-kind entity mapping and OCS round-trip (writer + our reader = internal consistency).

#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// 1. Per-kind mapping units (writer + our reader = internal consistency).
// ---------------------------------------------------------------------------

mod insert_explodes_block_members_with_the_placement;
mod line_maps_to_an_exact_dxf_line;
mod non_planar_polyline_width_is_reported_as_an_expo;
pub(crate) use insert_explodes_block_members_with_the_placement::{
    an_imported_planar_acis_solid_exports_as_a_rebuilt_3dsolid_payload,
    constant_width_polyline_writes_group_43_and_round_trips,
    dropped_image_reports_its_unexported_display_transfer,
    insert_explodes_block_members_with_the_placement_transform,
    tilted_circle_and_bulge_polyline_round_trip_through_ocs,
    unsupported_kinds_are_dropped_with_stable_codes,
};
pub(crate) use line_maps_to_an_exact_dxf_line::{
    a_construct_line_class_name_export_records_a_named_approximation_and_stays_a_line,
    a_single_line_acdbtext_stays_a_text_entity,
    an_acdbmtext_without_a_paragraph_mark_is_still_mtext,
    an_imported_mtext_type_key_wins_over_the_value_content, arc_and_ellipse_and_point_map_exactly,
    created_text_with_a_newline_still_exports_as_mtext, export_one_as, export_text_as,
    line_maps_to_an_exact_dxf_line, mesh_maps_to_a_polyface_mesh_and_reports_the_drop,
    negative_sweep_arc_round_trips_to_the_same_point_set,
    non_planar_polyline_maps_to_polyline3d_and_drops_bulges_explicitly,
    single_line_text_is_exact_and_newline_text_becomes_mtext,
    single_line_text_writes_the_width_factor_group_41,
    z_constant_polyline_keeps_bulges_as_an_exact_lwpolyline,
};
pub(crate) use non_planar_polyline_width_is_reported_as_an_expo::{
    closed_spline_writes_group_70_bit_1_and_reimports_closed, closed_test_spline,
    non_planar_polyline_width_is_reported_as_an_export_gap,
    open_spline_round_trips_unchanged_without_the_closed_bit,
};
