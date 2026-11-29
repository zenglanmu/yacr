//! TRIM/EXTEND contract tests: the ELLIPSE targets, the POLYLINE targets and the
//! named target-kind refusals added in the 2026-11 completion batches.
//!
//! Split out of `trim_extend_curves.rs` so both test files stay inside the
//! code-size limit. The shared fixtures/assertions (`app_of`, `trim`, `extend`,
//! `snapshot`, ...) are reused from that module.

#![allow(unused_imports, unused_macros)]
use super::trim_extend_curves::{
    angle_near, app_of, extend, geometry_of, line, near, snapshot, trim, undo_depth,
};
use super::*;

mod pi;
mod trim_deletes_a_polyline_wholly_inside_a_closed_b;
pub(crate) use pi::{
    ellipse_target, expect_ellipse, expect_polyline,
    extend_an_elliptical_arc_target_to_the_nearest_line_ahead,
    extend_refuses_a_full_ellipse_target_because_it_has_no_ends, polyline, revision_of,
    solid_hatch, trim_a_closed_bulged_polyline_cut_twice_keeps_the_picked_window,
    trim_a_full_ellipse_target_keeps_the_picked_elliptical_arc,
    trim_an_elliptical_arc_target_at_one_cut_keeps_the_pick_side,
    trim_an_open_bulged_polyline_keeps_the_picked_arc_window_exactly,
    trim_an_open_bulged_polyline_keeps_the_window_the_pick_projects_into, PI, TAU,
};
pub(crate) use trim_deletes_a_polyline_wholly_inside_a_closed_b::{
    extend_refuses_a_hatch_target_by_name, extend_refuses_a_polyline_target_by_name,
    trim_deletes_a_polyline_wholly_inside_a_closed_boundary,
    trim_refuses_a_closed_polyline_with_a_single_cut,
    trim_refuses_a_nonplanar_bulged_polyline_by_name,
    trim_refuses_a_polyline_pick_outside_its_own_ends,
    trim_refuses_a_polyline_with_no_intersection, trim_refuses_an_opaque_target_by_name,
    trim_refuses_degenerate_polyline_geometry_by_name,
};
