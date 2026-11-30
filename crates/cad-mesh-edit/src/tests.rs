//! Contract tests for the kernel-free mesh edit layer.

#![allow(unused_imports, unused_macros)]
use cad_domain::Revision;
use cad_domain::{CadError, Mesh, SubElementId};

use crate::*;

mod a_nested_island_is_filled_separately_from_the_fr;
mod erase;
mod loop_face;
mod p;
mod split;
pub(crate) use a_nested_island_is_filled_separately_from_the_fr::{
    a_closed_mesh_refuses_hole_filling_by_name, a_degenerate_hole_is_reported_and_left_open,
    a_nested_island_is_filled_separately_from_the_frame_annulus,
    a_non_planar_hole_is_filled_by_projection_and_reported,
    a_square_tube_caps_both_annulus_rims_without_covering_the_hole,
    a_zero_distance_press_pull_is_refused,
};
pub(crate) use p::{
    a_face_region_is_one_planar_disk_with_an_outward_normal,
    a_geometry_derived_edge_key_resolves_and_moves_both_endpoints,
    a_mesh_without_source_ids_refuses_a_face_region,
    a_picked_edge_key_is_stable_across_the_same_positions, an_open_mesh_refuses_a_face_move,
    an_unknown_edge_key_is_refused_by_name, boundary_loops_close_a_hole_loop, cube, error_text,
    filling_the_removed_top_hole_closes_the_cube, filling_two_separate_holes_closes_both_loops,
    moving_inward_keeps_a_closed_product,
    moving_the_top_face_outward_adds_solid_volume_and_stays_closed,
    nested_boundary_loops_fill_the_annulus_between_them, p, plate_with_island,
    plate_with_two_holes, press_pull_uses_the_region_normal, signed_volume,
    smoothing_a_closed_cube_stays_closed, square_tube,
    subdividing_a_closed_cube_keeps_it_closed_and_preserves_face_sources,
    welding_merges_stl_like_duplicate_vertices, with_top_hole,
};
