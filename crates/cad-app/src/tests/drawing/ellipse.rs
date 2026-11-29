//! ELLIPSE create-command contract tests (ADR 0015 decision A + D, P3a).
//!
//! The three picks are AutoCAD's **axis-endpoint method**: `p1`/`p2` are the two
//! endpoints of the first axis and `p3` gives the other half-axis distance. These
//! tests pin the decision-D rule that is not in dispute — the longer semi-axis is
//! stored as `major_axis` (so `ratio <= 1`) while the shape is identical — plus
//! the explicit refusals (non-finite, degenerate first axis, third pick on the
//! first axis, non-coplanar `+Z`, mismatched payload, missing active layer) that
//! change nothing, and one entity / one transaction / one undo step.

#![allow(unused_imports, unused_macros)]
use super::*;

mod ellipse_frame;
mod ellipse_rotation_about_the_major_axis_is_the_pro;
pub(crate) use ellipse_frame::{
    assert_close, create_ellipse_arc_mode_stores_the_requested_parameter_span,
    create_ellipse_inserts_one_entity_and_one_undo_step,
    create_ellipse_refuses_a_fourth_or_fifth_pick_instead_of_dropping_it,
    create_ellipse_refuses_an_incomplete_pick_list_and_a_wrong_payload,
    create_ellipse_refuses_degenerate_and_non_finite_picks_without_change, ellipse_frame,
    ellipse_frame_full, ellipse_keeps_the_first_axis_as_major_when_it_is_longer,
    ellipse_shorter_first_axis_swaps_axes_and_ratio_stays_le_one, execute_ellipse_geometry, length,
    semi_axes,
};
pub(crate) use ellipse_rotation_about_the_major_axis_is_the_pro::{
    create_ellipse_on_a_missing_layer_is_refused_by_the_shared_funnel,
    create_ellipse_refuses_an_unrepresentable_authored_frame_without_change,
    ellipse_rotation_about_the_major_axis_is_the_projection_rule,
};
