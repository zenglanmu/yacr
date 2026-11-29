//! `AREA OBJECT` contract tests: the exact area of one closed entity.
//!
//! The command is the **selection-based** form of AutoCAD's `AREA` → `Object`
//! (a declared divergence: no interactive pick prompt). Pinned here: the exact
//! values (circle, ellipse, flat and bulged closed polylines), the per-kind
//! `inputs`/`plane` convention, every named refusal (with zero state change) and
//! the fact that measuring opens **no** transaction, undo entry or revision bump.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};

mod entity;
mod measuring_needs_exactly_one_selected_addressable;
pub(crate) use entity::{
    a_circle_reports_pi_r_squared_with_no_inputs_and_no_plane,
    a_closed_bulged_polyline_reports_the_analytic_bulge_area,
    a_closed_rectangle_polyline_reports_its_exact_area, an_ellipse_honours_the_stored_ratio,
    app_with_objects, area_object, circle, entity, execute, measure_one, polyline, revision,
    select, undo_depth, BULGED_RECT, CIRCLE_R2, COLLINEAR_POLYLINE, CROSSED_POLYLINE, ELLIPSE_3X1,
    ELLIPTICAL_ARC, HUGE_CIRCLE, LINE, NON_PLANAR_POLYLINE, OPEN_POLYLINE, RECT_4X3, SPLINE,
    TINY_CIRCLE,
};
pub(crate) use measuring_needs_exactly_one_selected_addressable::{
    a_vendor_derived_closed_outline_reports_its_exact_area,
    a_vendor_derived_open_outline_is_refused_by_name,
    an_ellipse_ratio_above_one_is_measured_verbatim_and_not_swapped,
    an_ellipse_with_a_degenerate_ratio_or_axis_is_refused,
    area_object_is_work_only_like_the_other_measurements,
    measuring_needs_exactly_one_selected_addressable_entity, square,
    unsupported_and_degenerate_kinds_are_refused_by_name, vendor_app, VENDOR_ENTITY,
};
