//! FILLET **SPLINE** contracts.
//!
//! A SPLINE is a real FILLET participant: the fillet ARC is the numeric tangent
//! family of the spline (`corner_spline`, the same engine as the ellipse form),
//! and the trim is an **exact** B-spline sub-curve (`cad_geometry::sub_curve`), so
//! the kept piece ends exactly at the tangent point — no refit, no polyline.
//! `R = 0` is the sharp corner: trim both to their nearest intersection, insert
//! nothing. A pair that cannot be filleted (no tangency, no intersection, a
//! non-planar spline, a pick on the tangent point) is a **named** refusal that
//! writes nothing and records no undo step.
//!
//! The test splines are quadratic B-splines with the clamped-uniform shorthand
//! (`knots: []`), i.e. quadratic Béziers:
//!
//! * `arch()` — `P(t) = (2t, 4t − 4t²)`: a concave-down arch with its apex at
//!   `(1, 1)` and a horizontal tangent there (curvature radius 0.5);
//! * `bowl()` — `P(t) = (2t, 4 − 4t + 4t²)`: a concave-up bowl with its lowest
//!   point at `(1, 3)`, so `arch()` and `bowl()` face each other across a gap of 2.

#![allow(unused_imports, unused_macros)]
use super::*;

mod db_entity;
mod fillet_spline_zero_radius_trims_to_the_sharp_cor;
pub(crate) use db_entity::{
    app_from, arc, arc_data, arch, assert_angle_near, assert_point_near, assert_refused,
    assert_unsupported, bowl, circle, curve_app, db_entity, fillet,
    fillet_spline_arc_trims_the_arc_at_its_tangent_point,
    fillet_spline_circle_keeps_the_circle_whole_and_trims_the_spline,
    fillet_spline_line_trims_the_spline_exactly_and_inserts_one_tangent_arc,
    fillet_two_splines_trims_both_exactly_and_inserts_the_tangent_arc, line, on_circle, point_at,
    quadratic, set_number, spline_data, stored_geometry,
};
pub(crate) use fillet_spline_zero_radius_trims_to_the_sharp_cor::{
    fillet_spline_circle_zero_radius_trims_only_the_spline_to_the_intersection,
    fillet_spline_ellipse_trims_both_profiled_curves,
    fillet_spline_ellipse_zero_radius_trims_both_to_the_intersection,
    fillet_spline_refusals_are_named_and_write_nothing,
    fillet_spline_trim_off_leaves_both_objects_untouched,
    fillet_spline_zero_radius_trims_to_the_sharp_corner,
    fillet_two_splines_zero_radius_trims_both_to_their_intersection,
};
