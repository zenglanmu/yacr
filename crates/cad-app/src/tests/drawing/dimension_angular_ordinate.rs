//! DIMANGULAR / DIMORDINATE create-command contract tests (ADR 0017 decision C,
//! P5e).
//!
//! The numeric contracts pinned here:
//!
//! * the two-line angular form measures the angle whose sector contains the
//!   dimension-arc location (two different locations on the same two lines select
//!   45 vs 135 degrees), and its definition points are groups 13/14 (line 1),
//!   15/10 (line 2) and group 16 (arc location);
//! * the three-point angular form (the interactive three-point capture, and the
//!   command payload) measures the sector the location selects, including the
//!   reflex angle, with the vertex/side points in groups 15/13/14;
//! * the ordinate measurement is the feature's world-origin-relative X or Y
//!   **magnitude**, the auto axis follows "a greater Y difference measures X",
//!   the unstated equal case is Y (our declared choice), and a forced axis wins;
//! * each refusal by name (non-line pick, parallel/collinear lines, coincident
//!   points, off-plane input, zero-length leader, missing layer, Viewer mode) and
//!   one transaction / one undo step;
//! * a created angular (both forms) and ordinate dimension survives an export →
//!   re-import with the same kind and definition points.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

mod angular_and_ordinate_refusals_are_explicit_and_c;
mod line1_id;
pub(crate) use angular_and_ordinate_refusals_are_explicit_and_c::{
    angular_and_ordinate_are_work_only_and_refused_in_viewer_mode,
    angular_and_ordinate_land_on_the_active_layer_in_one_transaction_and_one_undo,
    angular_and_ordinate_on_a_missing_layer_are_refused_by_the_shared_funnel,
    angular_and_ordinate_refusals_are_explicit_and_change_nothing,
    angular_line_pick_from_another_document_is_refused,
    created_angular_and_ordinate_dimensions_round_trip_through_the_dxf_export,
};
pub(crate) use line1_id::{
    angular_app, angular_line_points, angular_three_point_points, approx,
    dimangular_three_point_form_measures_the_selected_sector_including_reflex,
    dimangular_two_line_measures_the_sector_containing_the_location_pick,
    dimordinate_measures_the_datum_relative_magnitude_and_the_auto_axis, drawn_text,
    ordinate_payload, ordinate_points, stored_dimension, three_point_payload, two_line_payload,
    ARC_ID, LINE1_ID, LINE2_ID, OFF_PLANE_ID, PARALLEL_ID,
};
