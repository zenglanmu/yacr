//! `XCLIP` display clipping through the representation layer.
//!
//! The boundary is stored on the model `INSERT` in the referenced block's local
//! space; expansion maps it through the composed transform and cuts the expanded
//! geometry to the world region it spans. These tests pin the exact paths
//! (polylines, conics, meshes, images, nested intersections), the concave and
//! rotated-boundary cases that the axis-aligned rectangle used to refuse, the
//! byte-identical rectangle output, and the honest refusals (degenerate or
//! self-intersecting ring, inverted clip, text/mask) rather than a visual claim.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::layout::{clip_polyline_to_rect, WorldRectBoundary};

mod a_concave_polygon_boundary_cuts_the_notch_out_of;
mod assert_refused;
mod clip_rect;
pub(crate) use a_concave_polygon_boundary_cuts_the_notch_out_of::{
    a_concave_polygon_boundary_cuts_the_notch_out_of_a_line,
    a_concave_polygon_boundary_keeps_exactly_the_polygon_area_of_a_filled_mesh,
    a_conic_is_sliced_analytically_to_a_concave_polygon_boundary,
    a_nested_rectangle_inside_a_concave_parent_is_refined_into_a_rectangle,
    a_nested_rectangle_is_refined_against_a_concave_parent_boundary,
    an_axis_aligned_rectangle_keeps_exactly_the_pre_polygon_output,
    an_image_is_cut_to_a_concave_polygon_boundary, block_image_entity, cad_representation_old_rect,
    image_piece_area, text_and_mask_are_kept_and_reported,
    the_axis_aligned_boundary_equals_the_oracle_rectangle,
};
pub(crate) use assert_refused::{
    a_boundary_with_a_repeated_vertex_is_refused_and_drawn_unclipped,
    a_boundary_with_fewer_than_three_points_is_refused_and_drawn_unclipped,
    a_self_intersecting_boundary_is_refused_and_drawn_unclipped,
    a_zero_area_boundary_is_refused_and_drawn_unclipped,
    an_inverted_boundary_is_refused_and_drawn_unclipped,
    an_off_plane_boundary_is_refused_and_drawn_unclipped, assert_refused,
};
pub(crate) use clip_rect::{
    a_clip_on_the_inner_reference_alone_still_cuts, a_conic_is_sliced_analytically,
    a_crossing_line_is_clipped_into_the_inside_run, a_fully_outside_line_emits_nothing,
    a_mesh_triangle_is_clipped_exactly,
    a_rotated_insert_clips_to_the_quad_its_corners_span_not_its_envelope,
    a_sheared_insert_clips_to_the_parallelogram, an_off_clip_applies_nothing, block_db,
    circle_entity, clip_polygon, clip_rect, clipped_mesh_area,
    disjoint_nested_clips_omit_the_instance_exactly, expand, expand_with, l_shape, lines,
    mesh_area, nested_clip_db, nested_clip_db_with_line, nested_clips_intersect, rotation_z,
    square_mesh, triangle_mesh,
};
