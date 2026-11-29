#![allow(unused_imports, unused_macros)]
use cad_domain::Point3;

use super::math::finite;
use super::*;

mod a_half_arc_bounds_its_bulge;
mod p;
pub(crate) use a_half_arc_bounds_its_bulge::{
    a_half_arc_bounds_its_bulge, a_nurbs_face_is_refused_naming_solidcore_tess,
    an_arc_on_a_cylinder_side_face_is_refused_by_name, nurbs_face, nurbs_hull_net,
    the_nurbs_control_box_contains_sampled_points_of_the_surface,
};
pub(crate) use p::{
    apex_loop, arc_boundary_is_an_approximation_with_a_chordal_bound,
    arc_loop_samples_a_closed_ring_from_its_own_start, arc_samples_join_the_next_edge_exactly,
    arc_segments_are_monotone_in_tolerance, circle_loop, cone_face,
    cone_without_a_circle_is_unsupported_not_faked, full_cone_fans_base_to_apex_without_nan, p,
    planar_face_with_square_hole_keeps_the_hole_open, planar_square_triangulates_to_two_triangles,
    quarter_disc_face, quarter_disc_loop, reversed_planar_face_flips_the_normal, square_loop,
    torus_is_closed_with_a_chordal_bound, triangle_area,
    truncated_cone_stitches_two_rings_on_generators, unsupported_surface_is_an_error_not_a_mesh,
};
