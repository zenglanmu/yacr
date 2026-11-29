//! FILLET **curve↔curve** contracts (CIRCLE/ARC pairs, ADR 0016 FILLET).
//!
//! Circle↔circle, circle↔arc and arc↔arc share the offset-circle construction:
//! the fillet centre is an intersection of the two offset circles (external
//! `r + R` / internal `|r − R|`), the tangent point on each curve is the curve
//! point on the centre line, and one ARC of radius `R` joins them along the
//! **minor arc**: its signed sweep is the short way round (`|sweep| ≤ π`, with the
//! sign following the solution arrangement), not a forced counter-clockwise sweep.
//! Exact candidate-score ties keep the first candidate in loop order, and the
//! inserted arc's `start`/`start + sweep` are exactly the two tangent points. A
//! CIRCLE is never trimmed; ARC participants are trimmed at their tangent point on
//! the pick side. Every refused construction is named and changes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

mod db_entity;
mod fillet_curve_refusals_are_named_and_write_nothin;
mod fillet_two_ellipses_trims_both_parametric_spans;
pub(crate) use db_entity::{
    angle_of, app_from, arc, arc_data, assert_angle_near, assert_point_near, assert_refused,
    circle, curve_app, db_entity, fillet, fillet_arc_arc_trims_both_arcs_and_inserts_one_arc,
    fillet_circle_arc_trims_the_arc_at_its_tangent_point_and_keeps_the_circle,
    fillet_circle_circle_inserts_one_tangent_arc_and_keeps_both_circles_whole, on_circle, point_at,
    set_number, stored_geometry,
};
pub(crate) use fillet_curve_refusals_are_named_and_write_nothin::{
    assert_unsupported, ellipse, ellipse_data, ellipse_point,
    fillet_circle_circle_internal_offsets_insert_one_tangent_arc,
    fillet_curve_refusals_are_named_and_write_nothing,
    fillet_curve_refuses_a_non_positive_z_normal_by_name,
    fillet_curve_trim_off_still_refuses_a_tangent_outside_the_picked_arc,
    fillet_ellipse_circle_keeps_the_circle_whole_and_trims_the_ellipse,
    fillet_ellipse_line_trims_both_and_inserts_the_tangent_arc,
};
pub(crate) use fillet_two_ellipses_trims_both_parametric_spans::{
    fillet_ellipse_line_trim_off_leaves_both_objects_untouched,
    fillet_ellipse_refusals_are_named_and_write_nothing,
    fillet_two_ellipses_trims_both_parametric_spans,
};
