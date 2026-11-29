//! STRETCH contract tests for the two **curve** kinds (ADR 0016 decision E):
//! `SPLINE` (stored control points) and `ARC` (stored start/end point on the
//! unchanged circle).
//!
//! These pin the declared per-kind rules documented in
//! `crate::app_drawing::stretch` and `docs/compatibility.md`:
//!
//! * SPLINE: a partial crossing window moves **exactly** the control points
//!   inside the window by the drag delta, every other control point stays
//!   bit-identical, and `degree`/`knots`/`weights` are copied verbatim, so the
//!   committed entity still passes `cad_db::validate_geometry`. A fully enclosed
//!   spline moves whole **through `cad_db::transform_geometry`** (the same call
//!   MOVE makes — the app-side translation-only exception is gone); a window with
//!   no control point inside writes nothing.
//! * MOVE on a spline is now a real command: one transaction, one `ChangeSet`
//!   whose update carries `ChangeMask::TRANSFORM`, one undo entry that restores
//!   the stored definition bit-exactly.
//! * AFFINE INVARIANCE: the anti-bug test samples the NURBS itself before and
//!   after a **non-uniform** scale and checks every sample against the mapped
//!   sample, so "mapped control points" is pinned as "mapped curve" instead of
//!   being assumed.
//! * ARC: a partial crossing window moves **only the in-window endpoints** onto
//!   new in-plane angles while `center`/`radius`/`normal` stay bit-identical and
//!   the sweep is recomputed in the stored direction; the three refusals
//!   (`arc_no_direction`, `arc_degenerate_sweep`, `arc_unchanged`) write nothing
//!   and name their reason.
//!
//! Every case asserts the transaction/undo shape: one transaction for the whole
//! window, one `update_entity` per changed entity, one undo entry, and nothing
//! written when nothing moves.

#![allow(unused_imports, unused_macros)]
use super::*;

mod a_non_uniform_scale_maps_the_sampled_spline_curv;
mod build;
mod stretch_regression_line_polyline_and_circle_beha;
pub(crate) use a_non_uniform_scale_maps_the_sampled_spline_curv::{
    a_non_uniform_scale_maps_the_sampled_spline_curve_point_for_point,
    stretch_arc_crossing_with_no_endpoint_inside_changes_nothing_with_diagnostic,
    stretch_arc_keeps_a_clockwise_arc_clockwise,
    stretch_arc_moves_only_the_in_window_end_point_and_keeps_start_bit_identical,
    stretch_arc_moves_only_the_in_window_start_point_on_the_same_circle,
    stretch_arc_refuses_a_degenerate_recomputed_sweep_by_name,
    stretch_arc_refuses_an_endpoint_with_no_in_plane_direction_by_name,
    stretch_arc_with_a_purely_radial_drag_is_unchanged_by_name,
    stretch_spline_and_line_in_one_window_are_one_transaction_and_one_undo,
    stretch_spline_window_with_no_control_point_moves_nothing_and_writes_nothing,
    stretch_spline_with_an_unindexable_definition_is_refused_by_name,
};
pub(crate) use build::{
    arc_geometry, arc_of, build, circle_of, geometry_of, has_code, linear_of,
    move_spline_succeeds_with_one_transform_change_and_a_bit_exact_undo, polyline_of,
    spline_geometry, spline_of, stretch,
    stretch_spline_fully_enclosed_moves_every_control_point_whole,
    stretch_spline_fully_enclosed_with_an_unindexable_definition_refuses_the_command,
    stretch_spline_partial_moves_only_the_control_points_inside_the_window, undo_depth, window,
};
pub(crate) use stretch_regression_line_polyline_and_circle_beha::stretch_regression_line_polyline_and_circle_behaviour_is_unchanged;
