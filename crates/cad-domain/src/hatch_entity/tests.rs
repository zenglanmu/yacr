//! HATCH entity contract tests (ADR 0018 G.1): style dispatch by loop-set
//! filtering, the pattern/gradient regions per style, and the transform rules.

#![allow(unused_imports, unused_macros)]
use super::geometry::push_bulge_points;
use super::*;
use crate::hatch::GradientStop;

#[path = "../../../cad-domain/tests/support/bulge_cases.rs"]
mod bulge_cases;

mod pattern_composite_rotates_offset_and_scales_base;
mod rect;
mod transform_moves_source_edges_with_the_loops;
pub(crate) use pattern_composite_rotates_offset_and_scales_base::{
    creation, creation_rejects_self_intersecting_loop,
    creation_rejects_touching_and_duplicate_loops, first_boundary_point,
    gradient_rotation_applies_to_both_colour_modes, hatch_similarity,
    pattern_composite_rotates_offset_and_scales_base,
    pattern_families_are_the_similarity_transform_of_the_raw_rows, rotation_z,
    transform_refuses_non_uniform_and_mirror, transform_rotates_loops_and_pattern_direction,
    transform_rotates_the_gradient_ramp_with_the_geometry,
    transform_translates_loops_plane_seeds_and_rebuilds_display,
    transform_uniform_scale_scales_loops_and_pattern,
};
pub(crate) use rect::{
    baked_ramp_direction, build, display_area, gradient_angle_is_stored_in_radians_not_degrees,
    gradient_bake_region_per_style, gradient_fill, gradient_mesh, interior_pattern_fill,
    linear_two_color, mesh_area, pattern_and_gradient_styles_on_two_disjoint_outer_loops,
    pattern_fill, pattern_length, pattern_line_length_per_style, rect,
    solid_style_areas_on_three_concentric_loops, solid_style_areas_on_two_disjoint_outer_loops,
    text_island_loops_are_not_drawn_but_still_cut_the_fill, three_level, two_disjoint,
};
pub(crate) use transform_moves_source_edges_with_the_loops::{
    bulged_hatch_loop_samples_follow_the_bulge_sign_not_the_winding,
    hatch_fill_bulge_samples_match_the_analytic_arc,
    import_depth_probes_several_vertices_when_the_first_touches_a_boundary,
    transform_moves_source_edges_with_the_loops,
};
