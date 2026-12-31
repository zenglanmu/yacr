//! DIMENSION round-trip and export-shape contract tests (ADR 0017 F.1).

#![allow(unused_imports, unused_macros)]
use super::*;

mod dimension_dimstyle_record_writes_the_snapshot_di;
mod fixture_bytes;
mod member_descriptor;
pub(crate) use dimension_dimstyle_record_writes_the_snapshot_di::{
    dimension_dimstyle_record_writes_the_snapshot_dimlunit_and_dimdsep,
    dimension_export_report_declares_the_style_fallbacks,
    uniform_scale_scales_the_exported_dimstyle_sizes,
};
pub(crate) use fixture_bytes::{
    aligned_definition, angular_definition, blockless_dimensions_round_trip_as_dimensions,
    dimension_content_block_matches_display, dimension_export_report_declares_its_shape,
    dimension_group_70, dimension_records, dimensions, fixture_bytes,
    jog_and_break_dimension_export_names_the_dropped_records,
    negative_z_normal_reports_the_group_210_drop,
    qcad_angular_dimensions_round_trip_with_radian_group_42, rounded_definition, style_values,
};
pub(crate) use member_descriptor::{
    angular_export_writes_group_42_in_radians_and_the_text_in_degrees,
    dimension_dimstyle_record_carries_the_snapshot_only_values, dimension_group_70_flags,
    dimension_group_codes_round_trip, display_descriptor,
    flange_dimension_display_is_the_synthesis_of_its_own_definition, member_descriptor,
    ordinate_export_group_42_matches_the_drawn_text,
    picture_branch_display_round_trips_member_for_member, read_block_members, vstr,
};
