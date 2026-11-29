//! `FILLET POLYLINE` / `CHAMFER POLYLINE` contracts: parity, all-junction rewrite,
//! closed/open polylines, arc removal, too-short skip, joins and named refusals.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::{
    plan_polyline_corners, polyline_corner_tolerance, two_line_fillet_plan, PolylineCornerSpec,
};
use cad_connector_acadrust::export::{
    export, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};
use cad_geometry::bulge_arc_geometry;

mod polyline_fillet_and_chamfer_refuse_a_bad_selecti;
mod polyline_fillet_closes_an_open_polyline_at_its_s;
mod polyline_geometry;
pub(crate) use polyline_fillet_and_chamfer_refuse_a_bad_selecti::{
    a_rounded_polyline_round_trips_through_the_dxf_export, assert_refused,
    polyline_fillet_and_chamfer_refuse_a_bad_selection,
};
pub(crate) use polyline_fillet_closes_an_open_polyline_at_its_s::{
    polyline_chamfer_angle_method_derives_the_outgoing_distance_per_vertex,
    polyline_fillet_and_chamfer_refuse_every_named_boundary,
    polyline_fillet_closes_an_open_polyline_at_its_start_and_end_segments,
    polyline_fillet_removes_a_single_intervening_arc_segment,
    polyline_fillet_skips_a_corner_that_does_not_fit_its_segment,
    polyline_trim_off_inserts_joining_entities_and_leaves_the_polyline,
    polyline_zero_radius_and_zero_distances_are_the_intersect_only_form,
};
pub(crate) use polyline_geometry::{
    assert_close, assert_points, l_polyline_app, polyline_app,
    polyline_chamfer_splits_a_on_the_incoming_and_b_on_the_outgoing_arm,
    polyline_fillet_corner_matches_the_two_line_plan,
    polyline_fillet_rounds_every_interior_corner_in_one_undo_step,
    polyline_fillet_supports_a_closed_polyline, polyline_geometry, select, set_number,
    stored_entity, stored_polyline, tol, undo_depth,
};
