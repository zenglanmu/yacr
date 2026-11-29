//! BOUNDARY (AutoCAD 2026) contract tests.
//!
//! Pins the declared internal-point v1 plus the two `-BOUNDARY` options: one picked
//! point selects the **smallest visible closed boundary** containing it plus nested
//! islands, and every loop becomes one closed, non-associative `AcDbPolyline` on the
//! active layer. Only whole visible circle/full ellipse/closed polyline entities
//! participate; the current selection is deliberately not used. `BoundaryOptions`
//! narrows the search to a named **boundary set** and can switch **island
//! detection** off (which must be named, never silently dropped). On-edge/
//! no-boundary/ambiguous picks, invalid boundary sets and Viewer mode write nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{circle, entity_count, square, undo_depth};

use crate::command_id::boundary::{BoundaryInput, BoundaryOptions};
use crate::selection::model_ref;

mod boundary_app;
mod boundary_set_narrows_the_search_and_replaces_the;
pub(crate) use boundary_app::{
    a_circle_boundary_keeps_its_arc_bulges, assert_refused, assert_refused_with, boundary_app,
    boundary_refuses_wrong_payload_non_planar_seed_and_viewer,
    boundary_tool_captures_one_internal_point, created_geometry, diagnostic_message,
    island_detection_names_every_separate_loop_it_writes,
    island_detection_off_writes_only_the_outer_loop_and_names_the_skipped_islands,
    nested_boundaries_become_one_polyline_per_loop,
    on_edge_no_boundary_and_ambiguous_picks_write_nothing,
    one_internal_point_creates_one_closed_rectangle_polyline, run_boundary, run_boundary_with,
    two_inner_islands_create_three_polylines_in_one_undo_step,
};
pub(crate) use boundary_set_narrows_the_search_and_replaces_the::{
    an_invalid_boundary_set_is_a_named_refusal_that_writes_nothing,
    boundary_set_narrows_the_search_and_replaces_the_whole_drawing_default,
};
