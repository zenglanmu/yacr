//! `MEASUREGEOM` contract tests plus the shared inquiry-test fixtures.
//!
//! The `MASSPROP` contracts live in the sibling [`super::measure_massprop`]
//! module (the split keeps both files inside the code-size limit); this module
//! keeps the fixture database every one of those tests selects from and the
//! `MEASUREGEOM RADIUS`/`VOLUME` reports.
//!
//! Pinned here: the radius family of a circle and an arc, the empty/multiple/
//! wrong-kind refusals, the fact that both commands are read-only (no
//! transaction, revision bump or undo entry) and the explicit `VOLUME`
//! not-implemented refusal.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};

mod circle_r2;
mod measuregeom_radius_reports_circle_and_arc_famili;
pub(crate) use circle_r2::{
    app_with_objects, assert_no_write, circle, circle_loop, diagnostic_text, entity, execute,
    hatch_entity, polyline, revision, sampled_loop, select, spline, ARC, BULGED_RECT, CIRCLE_HIGH,
    CIRCLE_R2, CIRCLE_R5, ELLIPSE_3X1, HATCH_CIRCLE, HATCH_ISLAND, HATCH_SAMPLED,
    NON_PLANAR_POLYLINE, OPEN_POLYLINE, RECT_3X4, ROTATED_RECT, SPLINE_OPEN, SPLINE_SQUARE,
    TINY_CIRCLE,
};
pub(crate) use measuregeom_radius_reports_circle_and_arc_famili::{
    measuregeom_radius_completes_the_arc_family,
    measuregeom_radius_is_viewer_legal_and_writes_nothing,
    measuregeom_radius_refuses_empty_multiple_and_wrong_kinds,
    measuregeom_radius_reports_circle_and_arc_families,
    measuregeom_volume_without_a_body_and_bare_options_are_named_refusals,
};
