//! Bulged (arc-segment) LWPOLYLINE `OFFSET` contract tests.
//!
//! The arc arm of OFFSET (`app_drawing::offset_polyline_bulge`): a bulged segment
//! is offset **exactly** — a concentric arc of `R ± d`, never a sampled or
//! polyline-approximated one — and the joins between consecutive offset segments
//! are the analytic line/line miter, the line/circle and the circle/circle
//! intersections, each taken at the point **nearest the source vertex**.
//!
//! The pins:
//!
//! * outward and inward offsets keep the arc's centre, change its radius by
//!   exactly the picked distance and keep its sweep (a tangential/untouched join is
//!   a pure trim, so the sweep is unchanged);
//! * a line/arc join is the exact analytic intersection (within 1e-12 of the closed
//!   form) and both pieces are trimmed to it;
//! * arc/arc joins work both tangent-continuously (one point) and at an angle (two
//!   candidates, the nearer one wins);
//! * a closed ring joins its wrap corner too and stays closed;
//! * a clockwise ring (negative sweeps, `+Z` bulge frame) produces the same
//!   geometry as its counter-clockwise twin — the signs are never mirrored;
//! * one transaction / one undo step, source untouched;
//! * every refusal is named and changes nothing (revision, undo depth, entity
//!   count);
//! * the offset result survives an export → re-import with its points and bulges.

#![allow(unused_imports, unused_macros)]
use super::offset::app_with_drawing;
use super::offset_polyline::{created_polyline, polyline_app, undo_depth};
use super::*;
use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};
use cad_geometry::bulge_arc_geometry;

mod offset_bulged_closed_ring_joins_the_wrap_corner;
mod z;
pub(crate) use offset_bulged_closed_ring_joins_the_wrap_corner::{
    offset_arc_that_would_vanish_is_refused_by_name,
    offset_bulged_clockwise_ring_matches_the_counter_clockwise_geometry,
    offset_bulged_closed_ring_joins_the_wrap_corner_and_stays_closed,
    offset_bulged_polyline_is_one_transaction_and_one_undo_step,
    offset_bulged_polyline_refuses_a_vertex_off_its_own_plane,
    offset_bulged_polyline_result_round_trips_through_the_dxf_export,
    offset_bulged_polyline_with_a_full_turn_bulge_is_refused_by_name,
    offset_bulged_polyline_with_collinear_chords_refuses_the_plane,
    offset_join_with_no_candidate_is_refused_by_name,
    offset_join_with_two_equally_near_candidates_is_refused_by_name,
};
pub(crate) use z::{
    arc_then_sharp_line, arc_then_tangent_line, assert_point, assert_refusal, assert_untouched,
    bulged_ring, bulged_ring_outward_pick, circle_circle, distance_of,
    offset_bulged_arc_and_tangent_line_inward_shrinks_the_radius,
    offset_bulged_arc_and_tangent_line_outward_keeps_centre_and_sweep,
    offset_bulged_arcs_meeting_at_an_angle_pick_the_nearer_join,
    offset_bulged_arcs_meeting_at_an_angle_shrink_when_offset_inward,
    offset_bulged_line_arc_join_is_the_analytic_intersection,
    offset_bulged_tangent_continuous_arcs_join_at_their_tangent_point, quarter_bulge, recovered,
    run, run_err, sixth_bulge, Offset, Z,
};
