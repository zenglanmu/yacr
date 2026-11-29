//! PLINE create-command contract tests (the phase-P3 open-ended draw template).
//!
//! Split out of `create_trim.rs` to keep both files under the 1000-line code
//! limit. The tests pin the honest subset: one open straight-segment polyline
//! per capture, one transaction and one undo step, and explicit refusals
//! (fewer than two points, all-identical points, non-finite points, a
//! mismatched programmatic payload, a missing active layer) that change nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

mod create_polyline_inserts_one_open_polyline_and_on;
mod create_polyline_refuses_unrepresentable_authored;
pub(crate) use create_polyline_inserts_one_open_polyline_and_on::{
    create_polyline_arc_segment_mode_stores_the_bulges,
    create_polyline_close_option_stores_a_closed_ring,
    create_polyline_inserts_one_open_polyline_and_one_undo_step,
    create_polyline_normalises_documented_bulge_and_ring_encodings,
    create_polyline_on_a_missing_layer_is_refused_by_the_shared_funnel,
    create_polyline_refuses_a_non_finite_point_without_change,
    create_polyline_refuses_degenerate_captures_without_change,
    create_polyline_rejects_a_wrong_geometry_payload,
    create_polyline_two_points_carry_one_bulge_each_and_stay_open, execute_polyline_geometry,
    stored_polyline, AuthoredPolylineCase,
};
pub(crate) use create_polyline_refuses_unrepresentable_authored::{
    create_polyline_programmatic_payload_carries_its_uniform_width,
    create_polyline_reads_the_polyline_width_tool_parameter,
    create_polyline_refuses_unrepresentable_authored_polylines_without_change,
    create_polyline_straight_geometry_payload_still_authors_the_click_shape,
};
