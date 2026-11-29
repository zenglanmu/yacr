//! Extended `PEDIT` options: FIT (open and closed), SPLINE (open and closed),
//! DECURVE, JOIN, conversion and UNDO.

#![allow(unused_imports, unused_macros)]
use super::*;

// --- FIT ---------------------------------------------------------------------

mod pedit_extended_decurve_clears_the_fit_bulges_and_keeps_the_fram;
mod pedit_extended_fit_writes_tangent_continuous_arcs_through_every;
mod pedit_extended_width_is_a_named_no_op_when_every_selection_alre;
pub(crate) use pedit_extended_decurve_clears_the_fit_bulges_and_keeps_the_fram::{
    decurve_clears_the_fit_bulges_and_keeps_the_frame,
    join_prepends_and_reverses_picks_at_either_end_of_the_base,
    join_refuses_a_gap_a_closed_base_and_a_closed_source,
    join_welds_touching_line_arc_and_polyline_into_the_base,
    ltype_gen_and_edit_vertex_are_named_refusals,
    the_peditaccept_answer_converts_a_line_then_applies_the_option,
    the_peditaccept_answer_converts_an_arc_and_keeps_its_bulge,
    undo_option_applies_the_document_undo_step_and_names_an_empty_history, wide_piece,
    width_refuses_bad_values_and_non_polyline_selections_without_writing,
    width_sets_every_selected_polyline_in_one_transaction_and_one_undo,
    width_zero_resets_a_wide_polyline_to_hairline,
};
pub(crate) use pedit_extended_fit_writes_tangent_continuous_arcs_through_every::{
    fit_refuses_a_closed_ring_whose_turns_cannot_close_and_a_half_turn_corner,
    fit_writes_a_closed_ring_for_an_odd_vertex_count, fit_writes_a_closed_tangent_continuous_ring,
    fit_writes_tangent_continuous_arcs_through_every_vertex, spline_refuses_out_of_range_precision,
    spline_stores_a_closed_polyline_as_a_repeated_closed_control_frame,
    spline_stores_the_vertices_as_a_clamped_control_frame,
};
pub(crate) use pedit_extended_width_is_a_named_no_op_when_every_selection_alre::{
    edit_vertex_width_refuses_a_per_segment_write_on_a_multi_segment_polyline,
    edit_vertex_width_writes_the_representable_single_segment_pair_and_refuses_taper,
    the_other_pedit_options_keep_the_uniform_width,
    width_is_a_named_no_op_when_every_selection_already_has_it,
};
