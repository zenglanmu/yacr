//! `TEXTALIGN` contract tests for **all fifteen** alignment modes this build
//! models: `LEFT`/`RIGHT`/`CENTER` (horizontal), `TOP`/`MIDDLE`/`BOTTOM`
//! (vertical) and the nine combined AutoCAD 2026 modes (`TOPLEFT` … `BOTTOMRIGHT`),
//! plus `DISTRIBUTE [X|Y]` gap distribution, `SETSPACING <distance> [X|Y]`
//! fixed-gap spacing and the `CURRENTVERTICAL`/`CURRENTHORIZONTAL`
//! own-justification alignment.
//!
//! Every case pins the declared estimated extents (width = height × character
//! count, height = height, anchored by the stored alignment, rotation ignored),
//! the union-box reference frame, one transaction / one undo step and the named
//! refusals.
//!
//! AutoCAD's interactive base-object + second-point alignment vector is not
//! modelled: the union box is the deterministic non-interactive substitute.
//! `OBLIQUE` is not in the grammar at all.

#![allow(unused_imports, unused_macros)]
use super::*;

mod textalign_distribute_y_equalises_the_gaps_and_ke;
mod three_texts;
pub(crate) use textalign_distribute_y_equalises_the_gaps_and_ke::{
    textalign_current_options_use_each_texts_own_justification,
    textalign_distribute_refuses_two_targets_and_reports_already_even_as_unchanged,
    textalign_distribute_x_equalises_width_gaps_in_reading_order,
    textalign_distribute_y_equalises_the_gaps_and_keeps_the_ends_fixed,
    textalign_setspacing_places_extents_at_a_fixed_gap,
    textalign_setspacing_without_a_distance_and_negative_spacing_write_nothing,
};
pub(crate) use three_texts::{
    aligned, assert_position, four_distributed_texts, position_of,
    textalign_combined_modes_align_both_axes_to_the_union_box,
    textalign_is_one_transaction_and_one_undo_step_for_every_mode,
    textalign_left_right_and_center_align_the_one_common_horizontal_line,
    textalign_never_changes_text_height_rotation_or_justification,
    textalign_refuses_a_degenerate_height_and_a_non_text_target,
    textalign_reports_unchanged_without_a_transaction_when_the_edges_already_match,
    textalign_top_middle_and_bottom_align_the_one_common_vertical_line, three_texts,
};
