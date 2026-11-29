//! Display-closure contract tests: TABLE borders/background and non-proxy Extended entities.

#![allow(unused_imports, unused_macros)]
use super::*;
use acadrust::entities::{
    ArcAlignedTextData, ExtendedEntity, ExtendedEntityData, GeoPositionMarkerData, PointCloudData,
    RemoteTextData, SectionObjectData,
};
use std::sync::Arc;

mod a_non_z_table_reports_world_xy_text;
mod arch_entity;
mod make_request;
pub(crate) use a_non_z_table_reports_world_xy_text::{
    a_non_z_table_reports_world_xy_text, convert_routes_non_proxy_extended_to_its_semantics,
    extended, extended_arc_aligned_text_is_partial_with_exact_reason,
    extended_geo_position_marker_draws_radius_circle_partial,
    extended_point_cloud_degenerate_extents_reports_no_box,
    extended_point_cloud_extents_box_is_partial,
    extended_remote_text_maps_to_text_complete_when_flags_zero,
    extended_remote_text_off_plane_normal_is_partial, extended_remote_text_reports_unhandled_flags,
    extended_section_object_draws_polylines_partial,
};
pub(crate) use arch_entity::{
    aec_diagonal_wall_footprint_stays_perpendicular,
    aec_straight_wall_footprint_is_an_oriented_rectangle,
    aec_wall_footprint_rejects_non_positive_width, arch_entity,
    extended_aec_arch_draws_each_proxy_profile_as_a_polyline_partial,
    extended_aec_arch_without_profiles_is_opaque_and_named, shoelace_area, wall,
};
pub(crate) use make_request::{
    a_huge_merge_span_is_clamped_before_iteration,
    a_zero_size_row_or_column_imports_and_stays_writable,
    an_all_borders_hidden_table_still_displays_its_text, collect_lines, has_horizontal_spanning_y,
    has_parallel_at_y, lines, make_request, one_cell_table, partial_reasons,
    table_base_style_is_used_when_the_cell_and_row_are_absent,
    table_cell_style_height_and_name_are_read_from_the_cell_style,
    table_cell_style_hides_invisible_edge_and_doubles_bottom,
    table_merged_interior_edge_is_suppressed, table_row_style_is_used_when_the_cell_has_none,
    table_semantics_is_a_first_class_table_variant_with_text_and_borders,
    table_style_object_is_resolved_from_objects_by_handle,
    table_styled_reason_enumerates_unhonoured_border_fields,
};
