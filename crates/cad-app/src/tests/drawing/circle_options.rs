//! `CIRCLE 2P` / `CIRCLE 3P` / `CIRCLE D` create-command contract tests.
//!
//! Each construction option builds exactly one `SemanticGeometry::Circle` on the
//! work-plane `+Z` normal, on the active layer in model space, through the shared
//! create funnel: one entity, one transaction and one undo step. These tests pin
//! the three constructions (midpoint/half-span for 2P, the shared
//! `arc_parameters` circumcircle for 3P, half the centre→pick distance for D),
//! the honest `drawing.circle2p` / `drawing.circle3p` / `drawing.circlediameter`
//! diagnostics, and every named refusal (nothing written, no revision bump, no
//! undo entry).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};

mod circle_options_refuse_viewer_mode_without_writin;
mod stored_circle;
pub(crate) use circle_options_refuse_viewer_mode_without_writin::{
    circle_options_refuse_viewer_mode_without_writing,
    create_arc_authored_start_center_end_matches_the_stored_arc_tuple,
    create_arc_authored_start_end_direction_keeps_a_negative_sweep,
    create_arc_refuses_a_fourth_pick_instead_of_dropping_it, stored_arc,
};
pub(crate) use stored_circle::{
    app_with_active_layer, assert_close, assert_one_transaction, assert_point_close,
    circle_2p_and_diameter_refuse_degenerate_and_non_finite_pairs,
    circle_2p_handles_a_non_round_diagonal_pair, circle_2p_is_on_the_active_layer_in_one_undo_step,
    circle_2p_uses_the_midpoint_and_half_the_diameter, circle_3p_handles_a_non_axis_triangle,
    circle_3p_is_the_arc_circumcircle, circle_3p_matches_the_stored_arc_circumcircle,
    circle_3p_refuses_collinear_and_coincident_points_without_writing,
    circle_diameter_keeps_a_non_axis_center_and_halves_the_span,
    circle_diameter_uses_half_the_center_distance, diagnostic_code, stored_circle,
};
