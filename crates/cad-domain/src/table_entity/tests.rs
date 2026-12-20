#![allow(unused_imports, unused_macros)]
use super::tests_support::*;
use super::*;
use crate::{TextAlignH, TextAlignV};

mod cell_format_display;
mod cell_format_state;
mod csv_writes_one_record_per_row_and_one_field_per;
mod display_is_one_rectangle_per_visible_cell_plus_t;
pub(crate) use csv_writes_one_record_per_row_and_one_field_per::{
    a_cell_alignment_moves_the_anchor_and_the_justification,
    a_cell_format_write_refuses_out_of_range_and_non_finite,
    a_cell_rotation_is_added_to_the_frame_rotation,
    a_cell_style_copy_moves_alignment_and_rotation_too,
    a_data_row_value_set_still_reaches_the_title_and_header_rows,
    a_row_value_set_equal_to_the_data_row_stays_linked, a_style_name_only_write_keeps_the_cells,
    a_title_row_style_edit_re_resolves_only_its_own_rows, a_transform_scales_every_row_value_set,
    an_alignment_code_round_trips_through_its_label,
    an_explicit_alignment_override_survives_a_style_edit, csv_of_an_empty_grid_is_empty,
    csv_puts_a_merged_anchors_text_in_its_first_field_and_empties_the_rest,
    csv_quotes_only_the_fields_that_need_it,
    csv_writes_one_record_per_row_and_one_field_per_column, drawn_text,
    the_default_cell_format_is_the_pre_formatting_display,
    the_three_row_value_sets_default_to_the_data_row,
};
pub(crate) use display_is_one_rectangle_per_visible_cell_plus_t::{
    a_cell_style_copy_moves_height_style_and_borders_but_not_text,
    a_cell_style_copy_needs_targets_and_in_grid_addresses,
    a_huge_merge_span_is_clamped_to_the_grid,
    a_merge_anchor_keeps_its_text_and_the_covered_cells_are_not_drawn,
    a_merge_outside_the_grid_or_onto_a_covered_cell_is_refused,
    a_style_edit_re_resolves_inheriting_cells_only,
    a_style_name_change_resolves_the_text_style_id_through_the_caller,
    a_transform_scales_the_style_lengths_with_the_grid,
    a_transform_that_tilts_the_plane_is_refused, an_invalid_style_snapshot_is_refused,
    display_is_one_rectangle_per_visible_cell_plus_text,
    from_import_normalises_the_frame_directions, merge_outside_the_grid_is_rejected,
    merging_two_cells_drops_the_shared_edge_and_survives_unmerge,
    non_uniform_scale_and_mirror_are_refused, overlapping_merges_are_rejected,
    rotated_table_cell_text_carries_the_frame_rotation,
    transformed_scales_sizes_and_rotates_the_frame, unmerging_a_single_cell_is_refused,
    with_cell_text_rebuilds_and_refuses_out_of_range,
    with_cell_texts_rebuilds_once_and_refuses_out_of_range,
};
