//! Contract tests for the typed tool-parameter channel (ADR 0016 decision A).
//!
//! Split out of `parameter.rs` to keep that module inside the code-size gate;
//! the module under test is the parent (`super`), and nothing here writes state:
//! every case exercises the pure value model (`ToolParameter`).

#![allow(unused_imports, unused_macros)]
use super::*;

mod assert_refusal_names_parameter;
mod line_dimensions_are_appended_after_every_existin;
mod the_hatch_pattern_index_is_a_one_based_closed_se;
pub(crate) use assert_refusal_names_parameter::{
    array_counts_accept_one_and_above_and_refuse_zero_fractional_and_negative,
    array_fill_angle_accepts_within_a_turn_including_the_full_circle_and_refuses_zero_and_beyond,
    array_spacing_accepts_any_finite_value_and_refuses_non_finite, assert_refusal_names_parameter,
    defaults_are_the_documented_values, every_member_has_a_unique_stable_key_and_round_trips,
    fillet_radius_and_chamfer_distances_accept_zero_and_positive_finite,
    flags_accept_booleans_and_refuse_numbers,
    hatch_angle_accepts_any_finite_value_and_refuses_non_finite,
    hatch_defaults_are_valid_and_documented, hatch_pattern_type_and_style_are_closed_sets,
    hatch_spacing_is_finite_and_strictly_positive,
    polygon_sides_accepts_the_integer_range_and_refuses_fractional_or_out_of_range,
    the_store_round_trips_a_validated_value_per_slot,
};
pub(crate) use line_dimensions_are_appended_after_every_existin::line_dimensions_are_appended_after_every_existing_member;
pub(crate) use the_hatch_pattern_index_is_a_one_based_closed_se::{
    dim_rotation_is_any_finite_degrees_value_and_never_wraps,
    hatch_gradient_angle_accepts_any_finite_degrees_value,
    hatch_gradient_colours_are_integer_aci_indices_in_range,
    hatch_gradient_defaults_are_valid_and_visually_distinct,
    hatch_gradient_kind_is_a_closed_set_of_linear_and_spherical,
    mtext_attachment_is_the_closed_integer_set_one_to_nine,
    polyline_width_is_a_finite_non_negative_number_appended_last,
    text_rotation_accepts_any_finite_degrees_value_and_never_wraps,
    text_rotation_and_mtext_attachment_are_appended_after_the_gradient_members,
    the_hatch_pattern_index_is_a_one_based_closed_set_of_the_implemented_table,
};
