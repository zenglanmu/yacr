//! ARRAYRECT / ARRAYPOLAR edit-command contract tests (ADR 0016 decision D).
//!
//! Pins our declared geometry rules (spacing = the distance between base points,
//! growth in the sign's direction; polar placement with/without item rotation), the
//! ARRAYPOLAR fill/items step (first-to-last item, full turn divides by items), the
//! explicit refusal set, and the one-transaction/one-undo-step N-copies shape.

#![allow(unused_imports, unused_macros)]
use super::*;

mod array_rect_refuses_non_integer_or_below_one_coun;
mod set_number;
pub(crate) use array_rect_refuses_non_integer_or_below_one_coun::{
    array_polar_fill_angle_and_item_refusals_are_the_channel_contract,
    array_polar_fill_angle_spans_the_first_and_last_item,
    array_polar_negative_fill_angle_walks_the_other_way_with_the_same_step,
    array_polar_refuses_a_degenerate_centre,
    array_polar_refuses_an_empty_selection_and_an_untransformable_source,
    array_polar_single_item_produces_no_copies_with_an_explicit_diagnostic,
    array_polar_two_item_partial_fill_places_the_second_item_on_the_fill_angle,
    array_polar_with_item_rotation_rotates_each_copy_about_the_centre,
    array_polar_without_item_rotation_follows_the_declared_placement_rule,
    array_rect_refuses_non_integer_or_below_one_counts_at_the_channel, session_refuses,
};
pub(crate) use set_number::{
    all_lines, array_app, array_count_at_cap_is_accepted_and_cap_plus_one_is_refused,
    array_polar_payload, array_rect_multi_copy_array_is_one_transaction_and_one_undo_step,
    array_rect_negative_spacing_arrays_in_the_negative_direction, array_rect_payload,
    array_rect_refuses_an_empty_selection,
    array_rect_refuses_an_untransformable_source_and_writes_nothing,
    array_rect_rows_or_columns_of_one_produce_no_offset,
    array_rect_single_cell_produces_no_copies_with_an_explicit_diagnostic,
    array_rect_spacing_is_the_distance_between_base_points_and_grows_up_and_right, entity_count,
    line_and_opaque_app, line_at, lines_near, one_line_app, set_number, undo_depth,
};
