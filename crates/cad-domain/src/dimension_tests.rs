//! Dimension unit tests (split out to keep `dimension.rs` under the file-size
//! limit).

#![allow(unused_imports, unused_macros)]
use crate::dimension::*;
use crate::dimension_synthesis::{add, length, scale, sub, synthesize};
use crate::*;

mod arc_jog;
mod assoc;
mod dimdsep_replaces_the_decimal_separator;
mod jog_break;
mod rotation_z;
mod style;
mod text_format;
pub(crate) use arc_jog::{
    arc_and_jogged_kinds_transform_with_rotation_and_uniform_scale,
    arc_length_full_turn_and_parameter_fallback_match_upstream_measurement,
    arc_length_measures_radius_times_theta_and_renders_the_arc,
    inconsistent_arc_and_jogged_definitions_are_refused,
    large_radial_measures_definition_to_chord_and_renders_jog_leader,
};
pub(crate) use assoc::{
    a_diameter_dimension_rebuilds_the_opposite_chord_point,
    a_jogged_dimension_follows_the_source_centre_and_radius_keeping_the_jog,
    a_non_associative_dimension_is_never_rebuilt_and_the_record_is_validated,
    a_radius_dimension_rebuilds_its_centre_and_radius_and_keeps_its_presentation,
    an_arc_length_dimension_follows_the_source_arc_angles_radius_and_centre,
    an_arc_length_dimension_keeps_its_offset_dimension_arc_radius_ratio,
    an_explicit_text_middle_follows_the_source_centre_and_the_sentinel_stays_zero,
    invalid_or_missing_sources_are_refused_by_reason,
    the_anchor_centre_derives_from_each_subtype_definition,
    the_association_survives_a_style_rebuild_and_a_transform,
};
pub(crate) use dimdsep_replaces_the_decimal_separator::{
    dimdsep_replaces_the_decimal_separator, dimlunit_other_than_decimal_is_a_declared_degradation,
    dimzin_bit_two_suppresses_the_leading_zero,
};
pub(crate) use jog_break::{
    a_break_gap_splits_the_line_and_overlaps_are_refused,
    a_jog_splits_the_dimension_line_and_keeps_measurement_and_text,
    associative_break_gaps_are_rebuilt_from_post_edit_sources,
    break_gaps_record_their_crossing_sources_and_merge_overlapping_intervals,
    break_sources_are_validated_bounded_and_survive_transforms,
    decorations_survive_a_style_rebuild_and_scale_with_the_transform,
    non_linear_and_picture_dimensions_refuse_decorations,
};
pub(crate) use rotation_z::{
    angular_synthesis_uses_the_definition_normal, arrow_count,
    dimcen_centers_a_diameter_mark_on_the_midpoint_not_the_chord_point,
    dimcen_draws_a_center_mark_or_center_lines_for_radial_dimensions,
    dimpost_wraps_the_measurement_with_a_prefix_or_suffix,
    dimrnd_rounds_the_displayed_distance_only,
    dimsd1_and_dimsd2_suppress_a_dimension_line_segment_and_arrow,
    dimse1_and_dimse2_suppress_extension_lines, dimtad_four_places_text_below_the_dimension_line,
    dimtad_one_places_text_above_the_dimension_line, dimtad_three_jis_places_text_above,
    dimtad_two_is_the_far_side_from_the_measured_points,
    dimtad_zero_centres_text_and_honours_dimtvp, line_count, linear_text_position,
    picture_branch_freezes_measurement_and_text_under_uniform_scale,
    rotation_delta_updates_kind_rotation_and_text_rotation, rotation_z,
};
pub(crate) use style::{
    aligned_definition, angular_lines_synthesis_uses_the_intersection_and_the_arc_sector,
    angular_synthesis_measures_the_arc,
    angular_synthesis_uses_the_arc_location_to_select_the_angle, approx,
    linear_synthesis_builds_extension_lines_dimension_line_and_arrows,
    measurement_text_applies_the_linear_factor, non_uniform_scale_is_refused,
    picture_branch_transformed_refuses_an_unplaceable_member, point,
    radial_synthesis_measures_the_leader, resolve_measurement_text_suppresses_trailing_zeros,
    style, synthesized_display_matches_synthesis_of_the_definition,
    text_h_align_rewrites_only_the_text_child_and_survives_transform,
    translation_moves_definition_and_display_together, uniform_scale_rescales_measurement_and_text,
    vertical_linear_synthesis_rotates_text,
};
