#![allow(unused_imports, unused_macros)]
use super::*;

// --- ADR-0012 §10 S4: indexed vs exhaustive pick differential ---------

mod geometry_exactly_at_the_tolerance_boundary_agree;
mod xor_shift;
pub(crate) use geometry_exactly_at_the_tolerance_boundary_agree::{
    candidates_exactly_on_a_chunk_boundary_agree,
    geometry_exactly_at_the_tolerance_boundary_agrees,
    the_cached_indexed_pick_matches_the_exhaustive_reference,
    the_fallback_scan_is_used_and_correct_without_an_index,
    the_index_examines_fewer_items_on_a_large_scene,
};
pub(crate) use xor_shift::{
    indexed_and_exhaustive_picks_agree_over_random_scenes,
    indexed_pick_agrees_at_the_predicate_tolerance_floor,
    indexed_pick_agrees_on_a_ray_that_hits_nothing, nondegenerate_ray, rand_geometry, rand_mesh,
    rand_point, rand_polyline, rand_spline, random_scene, XorShift,
};
