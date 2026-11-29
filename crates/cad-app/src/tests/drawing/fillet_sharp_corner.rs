//! FILLET `R = 0` **sharp corner** contracts for the non-spline planar pairs.
//!
//! `R = 0` has no arc: the picked pair is trimmed to the intersection nearest the
//! two picks, each object on the pick side, and nothing is inserted. Every planar
//! pair this build can intersect does this — LINE/LINE (its own file), LINE/CIRCLE,
//! LINE/ARC, LINE/ELLIPSE, LINE/SPLINE, CIRCLE/ARC, CIRCLE/ELLIPSE, ARC/ARC,
//! ARC/ELLIPSE, ELLIPSE/ELLIPSE and SPLINE pairs (see `fillet_spline.rs`) — with
//! one stated exception: a **CIRCLE** is a closed curve this command never cuts (a
//! single cut point leaves the whole circle), so CIRCLE ↔ CIRCLE has no corner to
//! write and is refused by name.
//!
//! The intersections come from the same machinery TRIM/EXTEND use:
//! `cad_geometry`'s geometry engine (analytic conic/conic and conic/segment
//! solutions) for LINE/CIRCLE/ARC pairs, and the numeric residual scan
//! (`corner_roots`) for pairs with an ellipse or spline.

#![allow(unused_imports, unused_macros)]
use super::*;

mod db_entity;
mod fillet_zero_radius_ellipse_ellipse_trims_both_pa;
pub(crate) use db_entity::{
    app_from, arc, arc_data, assert_angle_near, assert_close, assert_point_near, assert_refused,
    circle, curve_app, db_entity, ellipse, ellipse_span, fillet,
    fillet_zero_radius_arc_arc_trims_both_at_the_shared_crossing,
    fillet_zero_radius_circle_arc_trims_only_the_arc,
    fillet_zero_radius_line_arc_trims_both_objects,
    fillet_zero_radius_line_circle_extends_the_line_and_keeps_the_circle_whole,
    fillet_zero_radius_line_ellipse_trims_the_line_and_the_ellipse,
    fillet_zero_radius_line_elliptical_arc_trims_inside_the_stored_span, line, line_ends,
    on_circle, point_at, run_fillet, set_number, stored_geometry,
};
pub(crate) use fillet_zero_radius_ellipse_ellipse_trims_both_pa::{
    fillet_zero_radius_arc_ellipse_trims_both,
    fillet_zero_radius_circle_circle_cuts_both_into_pick_side_arcs,
    fillet_zero_radius_circle_ellipse_trims_the_ellipse_and_keeps_the_circle,
    fillet_zero_radius_ellipse_ellipse_trims_both_parametric_spans,
    fillet_zero_radius_refusals_are_named_and_write_nothing,
};
