#![allow(unused_imports, unused_macros)]
use super::*;

mod create_arc_through_three_points_sets_the_circumc;
mod extend_chooses_the_nearest_of_several_crossings;
pub(crate) use create_arc_through_three_points_sets_the_circumc::{
    create_arc_is_one_undo_step, create_arc_refuses_collinear_points_without_change,
    create_arc_through_three_points_sets_the_circumcircle,
    extend_grows_the_start_end_when_the_pick_is_near_the_start,
    extend_line_reaches_the_nearest_boundary_beyond_the_pick_end,
    extend_refuses_a_pick_whose_projection_is_outside_the_arc_span,
    extend_refuses_a_target_already_touching_the_boundary,
    extend_refuses_an_unsupported_target_and_a_circle_target,
    extend_refuses_when_the_boundary_never_meets_the_target_line,
    extend_undo_restores_the_original_line_and_attributes,
};
pub(crate) use extend_chooses_the_nearest_of_several_crossings::{
    create_arc_accepts_a_geometry_arc_payload,
    create_arc_supports_a_positive_sweep_through_the_middle_point,
    extend_accepts_a_straight_lwpolyline_boundary, extend_chooses_the_nearest_of_several_crossings,
    extend_refuses_a_target_already_crossing_the_boundary,
    extend_refuses_an_unsupported_boundary_geometry,
};
