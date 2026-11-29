//! Local pick-bounds computation, conservative culling, and cache reuse.

#![allow(unused_imports, unused_macros)]
use cad_domain::*;

use super::super::bounds::{
    cached_local_pick_bounds, local_pick_bounds, pick_world_bounds, PickBoundsCache,
};
use super::super::math::{is_finite_point, length3};
use super::super::*;
use super::common::*;

#[path = "../../../../cad-domain/tests/support/bulge_cases.rs"]
mod bulge_cases;

mod conservative_bounds_keep_tolerance_hits_and_fall;
mod local_pick_bounds_reference;
pub(crate) use conservative_bounds_keep_tolerance_hits_and_fall::{
    body_bounds_union_the_mesh_and_its_edges, bulge_pick_bounds_use_the_analytic_centre_side,
    conservative_bounds_account_for_transforms_and_mesh_vertices,
    conservative_bounds_keep_tolerance_hits_and_fall_back_for_bulged_polylines,
    hatch_cached_pick_bounds_are_reused_like_a_compound,
    hatch_cached_pick_bounds_match_the_precise_leaf_bound,
    hatch_local_pick_bounds_are_the_boundary_vertices,
    huge_mesh_preserves_barycentric_slack_outside_tolerance_bounds,
};
pub(crate) use local_pick_bounds_reference::{
    allocation_free_pick_bounds_match_the_vec_reference,
    bounded_and_unculled_pick_reports_are_identical,
    bounded_compound_cull_skips_children_and_shared_placements_reuse_local_bounds,
    cached_compound_picks_match_unculled_shared_nested_and_mixed_reports,
    cached_mixed_mesh_compound_preserves_face_identity_vs_unculled_pick,
    conservative_bounds_cull_far_curves_but_preserve_nested_unsupported_children,
    local_pick_bounds_reference,
};
