//! `BREAK` edit-command contract tests.
//!
//! Pins the two-point break semantics for LINE/ARC/CIRCLE/SPLINE: the removed
//! span between the two projected picks, the kept complementary piece(s), the
//! source-retained/fresh-id transaction shape (one transaction / one undo step)
//! and every named refusal (nothing written, no revision bump, no undo entry).

#![allow(unused_imports, unused_macros)]
use super::explode::part;
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};

mod a_block_member_or_sub_element_target_is_not_addr;
mod an_elliptical_arc_target_keeps_the_two_complemen;
mod tau;
pub(crate) use a_block_member_or_sub_element_target_is_not_addr::{
    a_block_member_or_sub_element_target_is_not_addressable, a_missing_target_is_a_named_refusal,
    a_non_finite_break_point_is_a_named_refusal,
    a_non_planar_bulged_polyline_break_is_refused_by_name, viewer_mode_refuses_break,
};
pub(crate) use an_elliptical_arc_target_keeps_the_two_complemen::{
    an_elliptical_arc_pick_outside_its_sweep_is_refused_by_name,
    an_elliptical_arc_target_keeps_the_two_complementary_arcs,
    an_off_object_first_pick_is_still_refused,
    an_off_object_second_pick_is_projected_onto_the_curve,
    break_f_first_point_override_uses_the_payload_first_point,
    closed_polyline_break_becomes_one_open_polyline_starting_at_the_second_pick,
    open_polyline_break_keeps_the_two_complementary_chains,
    polyline_break_splits_a_bulged_segment_and_keeps_both_bulges,
    spline_break_leaves_two_splines_or_a_named_refusal_that_writes_nothing,
    whole_curve_is_a_named_refusal_that_writes_nothing,
    zero_span_is_a_named_refusal_that_writes_nothing,
};
pub(crate) use tau::{
    app_with, arc_break_leaves_two_arcs_with_complementary_sweeps, arc_entity, arc_geometry,
    assert_invalid, assert_unchanged, assert_unsupported, break_at,
    break_at_an_endpoint_keeps_exactly_one_piece, build,
    circle_break_turns_the_source_into_one_arc_complement, circle_entity, circle_geometry,
    ellipse_break_turns_the_full_ellipse_into_one_elliptical_arc_complement, entity, entity_count,
    line_break_retains_the_source_as_the_first_piece_and_inserts_the_second, line_entity,
    line_geometry, model_geometry, near, refusal_message, spline_entity, undo_depth,
    viewer_app_with, TAU,
};
