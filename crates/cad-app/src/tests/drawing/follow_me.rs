//! `FOLLOWME` command contracts: profile/path partition, the swept mesh and
//! every named refusal.
//!
//! The command is kernel-free: it builds the mesh in the command layer, so these
//! tests check the produced triangles (closed, outward-facing, exact volume) and
//! the one-transaction insert directly, without a modeler.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer};

mod a_bulged_profile_or_path_is_refused_by_name;
mod profile;
pub(crate) use a_bulged_profile_or_path_is_refused_by_name::{
    a_bulged_profile_or_path_is_refused_by_name,
    a_closed_profile_with_a_line_path_is_not_ambiguous, a_non_planar_profile_is_refused_by_name,
    a_self_intersecting_profile_is_refused_by_name, an_open_polyline_plus_line_rows_is_ambiguous,
};
pub(crate) use profile::{
    a_circle_profile_sweeps_as_a_polygonal_ring, a_closed_path_is_refused_by_name,
    a_concave_profile_is_capped_by_ear_clipping,
    a_line_ring_is_the_profile_and_an_open_polyline_is_the_path,
    a_reversing_path_is_refused_by_name, a_right_angle_path_produces_a_mitred_closed_mesh,
    a_selection_without_a_path_is_refused_by_name,
    a_square_profile_sweeps_along_a_straight_path_into_one_mesh,
    an_empty_selection_is_refused_by_name, app_with, assert_closed_and_oriented, created_mesh,
    cross, dot, follow_me, line, p3, polyline, ref_of, refusal_text, revision, square,
    the_profile_and_the_path_stay_exactly_as_they_were,
    the_sweep_is_not_translated_by_the_session_elevation, two_closed_profiles_are_refused_by_name,
    two_line_chains_are_refused_because_the_roles_cannot_be_told_apart, undo_depth, volume, PATH,
    PROFILE, RING_A, RING_B, RING_C, RING_D,
};
