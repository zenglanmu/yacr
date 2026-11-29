//! DIMLINEAR/DIMALIGNED host-path contract test (ADR 0017 decision C, P5c).
//!
//! Split out of `tools.rs` to keep that module inside the code-size limit. The
//! command-level numeric contracts live in `crate::tests::drawing::dimension`;
//! this file pins the host wiring: begin the tool, capture the three picks, map
//! the intent onto the command payload, and confirm exactly one entity.

#![allow(unused_imports, unused_macros)]
use super::*;

mod dimlinear_capture_confirms_one_dimension_and_map;
mod dimordinate_capture_takes_the_feature_and_leader;
pub(crate) use dimlinear_capture_confirms_one_dimension_and_map::{
    circle_fixture, crossing_lines_fixture,
    dimangular_capture_picks_both_lines_then_the_arc_location,
    dimangular_three_point_capture_measures_the_angle_in_one_undo_step,
    dimlinear_capture_confirms_one_dimension_and_maps_the_exact_picks,
    dimradius_capture_picks_the_circle_then_takes_the_location, host_entity, undo_depth, z_up,
};
pub(crate) use dimordinate_capture_takes_the_feature_and_leader::{
    chain_base_fixture,
    dimbaseline_capture_picks_the_base_then_measures_points_and_commits_the_batch,
    dimcenter_capture_picks_the_circle_and_commits_plain_lines,
    dimordinate_capture_takes_the_feature_and_leader_points,
};
