//! Extended `JOIN` modes: gaps, `Close`, ELLIPSE/POLYLINE/SPLINE sources and
//! MULTIPLE (including the mixed-type exact NURBS weld).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_geometry::NurbsCurve;

// --- source-object modes: GAPS, Close, ELLIPSE, POLYLINE, SPLINE -------------

// The source-object SPLINE (mixed LINE/ARC continuation) contract lives in its
// own file (code-size limit); it is a private helper module of these tests.
mod join_extended_multiple_mode_refuses_a_gap_in_a_mixed_weld;
mod join_extended_rational_ellipse_angle;
mod join_extended_two_arcs_with_a_gap_join_into_the_covering_arc;
#[path = "join_spline_source.rs"]
mod spline_source;
pub(crate) use join_extended_multiple_mode_refuses_a_gap_in_a_mixed_weld::{
    a_circle_is_a_named_closed_object_refusal,
    a_construction_line_type_key_is_refused_even_though_it_is_line_geometry,
    a_non_coplanar_polyline_source_is_an_unsupported_3d_boundary,
    multiple_mode_refuses_a_gap_in_a_mixed_weld,
};
pub(crate) use join_extended_rational_ellipse_angle::{
    multiple_mode_refuses_a_degenerate_ellipse_mix_by_name,
    multiple_mode_welds_a_line_and_a_spline_exactly,
    multiple_mode_welds_a_polyline_and_a_reversed_spline_exactly,
    multiple_mode_welds_an_arc_and_a_spline_into_a_rational_spline,
    multiple_mode_welds_an_ellipse_arc_and_a_line_exactly,
    multiple_mode_welds_an_ellipse_arc_and_an_arc_exactly,
    multiple_mode_welds_an_ellipse_first_selection_in_chain_order, rational_ellipse_angle,
};
pub(crate) use join_extended_two_arcs_with_a_gap_join_into_the_covering_arc::{
    a_spline_degree_mismatch_is_unsupported, arc_close_on_a_full_turn_makes_a_circle,
    arc_close_short_of_a_full_turn_is_refused, ellipse_close_on_a_full_turn_keeps_a_full_ellipse,
    elliptical_arcs_with_a_gap_join_into_one_elliptical_arc, evaluate_weld,
    multiple_mode_collinear_lines_make_one_line_across_the_gap,
    multiple_mode_welds_line_plus_arc_into_a_polyline,
    polyline_source_welds_a_touching_line_and_arc, spline_cps,
    spline_source_concatenates_contiguous_pieces_exactly,
    two_arcs_with_a_gap_join_into_the_covering_arc,
};
