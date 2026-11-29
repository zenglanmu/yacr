//! TRIM with a **SPLINE target**: the result must be an exact B-spline.
//!
//! A SPLINE target is cut at its intersections with the boundary and replaced in
//! place by the **exact sub-curve** of itself on the kept parameter span
//! (`cad_geometry::sub_curve`: Boehm knot insertion on the homogeneous control
//! points, both ends clamped). The two precisions are separate and both are
//! asserted here:
//!
//! * the **cut parameter** comes from the engine's sampled fallback (a SPLINE has
//!   no analytic intersection arm), so a new end lies within the documented
//!   `extent × 1e-4` chord of the true crossing — asserted with the `2e-3` margin
//!   (`SAMPLE_TOL`) the SPLINE-boundary tests already use for the 10-unit shapes;
//! * the **curve itself** is exact, so a rational quarter circle stays exactly a
//!   quarter circle (radius to `1e-12` at 201 parameters), which is the property
//!   that catches a mistake in the homogeneous surgery.
//!
//! Everything else is the existing TRIM contract: the kept piece is the one
//! containing the projected pick (never a side assumption), the entity keeps its
//! id/layer/space, no second entity appears, and the whole command is one undo
//! step that restores the source bit-exactly.

#![allow(unused_imports, unused_macros)]
use super::*;

mod sample_tol;
mod trim_spline_target_expands_the_stored_shorthands;
pub(crate) use sample_tol::{
    app_of, distance, expect_spline, extend, geometry_of, line, near, notes, quadratic_spline,
    quarter_circle_spline, shorthand_spline, snapshot, trim,
    trim_rational_spline_target_stays_an_exact_circle_arc,
    trim_spline_target_by_a_line_keeps_an_exact_clamped_spline_of_the_same_degree,
    trim_spline_target_keeps_the_complementary_span_when_the_far_side_is_picked, undo_depth,
    SAMPLE_TOL,
};
pub(crate) use trim_spline_target_expands_the_stored_shorthands::{
    extend_spline_target_grows_along_its_own_end_tangent,
    no_spline_trim_fixture_produces_a_polyline,
    trim_spline_target_between_two_cuts_truncates_both_ends,
    trim_spline_target_expands_the_stored_shorthands_and_keeps_the_interior_knot,
    trim_spline_target_survives_a_second_trim_and_stays_a_spline,
    trim_spline_target_without_a_cut_is_refused_without_change,
};
