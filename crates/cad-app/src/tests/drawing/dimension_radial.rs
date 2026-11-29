//! DIMRADIUS / DIMDIAMETER / DIMCENTER create-command contract tests (ADR 0017
//! decision C, P5d).
//!
//! The radial pair starts with an **entity pick** of an arc/circle (their only
//! documented entry point) and then takes the dimension-line location; the
//! definition's group-10 slot is the centre for a radius and the **opposite chord
//! point** for a diameter. DIMCENTER produces **plain LINE geometry** — the
//! non-associative centre mark/centrelines — **not** a `DIMENSION` entity.
//!
//! The numeric contracts pinned here:
//!
//! * the definition points (group 15 on the circle, group 10 centre vs opposite
//!   chord point), the measurement (radius vs diameter) and the synthesized
//!   display children (the leader line + arrowhead(s) + text);
//! * the entity pick really selects the arc/circle, and a **fillet arc** (an
//!   `Arc`) counts;
//! * `DIMCEN > 0` a crossed centre mark, `< 0` centrelines past the circle, `= 0`
//!   **nothing** with a diagnostic and no undo entry;
//! * the produced DIMCENTER entities are ordinary geometry, **not** a `Dimension`;
//! * every refusal (non-arc/circle pick, off-plane entity, off-plane location, a
//!   location at the centre, non-finite location, mismatched payload, another
//!   document, a missing layer, Viewer mode) is explicit and changes nothing;
//! * one transaction / one undo step per command;
//! * a created radius and diameter dimension survive an export → re-import with
//!   the same kind and definition points.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

mod circle_id;
mod radial_and_center_refusals_are_explicit_and_chan;
pub(crate) use circle_id::{
    approx, dimcenter_entities_are_ordinary_geometry_not_a_dimension,
    dimcenter_negative_dimcen_draws_centrelines_past_the_circle,
    dimcenter_positive_dimcen_draws_the_crossed_marks,
    dimcenter_zero_dimcen_produces_nothing_with_a_diagnostic_and_no_undo,
    dimdiameter_uses_the_opposite_chord_point_and_measures_the_diameter, dimension,
    dimradius_definition_points_measurement_and_display, display_lines, distance, drawn_text,
    radial_app, radial_entity_pick_selects_an_arc_and_a_fillet_arc_counts, radial_payload,
    radial_points, ARC_ID, CIRCLE_ID, LINE_ID, OFF_PLANE_ID,
};
pub(crate) use radial_and_center_refusals_are_explicit_and_chan::{
    created_radial_dimensions_round_trip_through_the_dxf_export,
    radial_and_center_are_work_only_and_refused_in_viewer_mode,
    radial_and_center_on_a_missing_layer_are_refused_by_the_shared_funnel,
    radial_and_center_refusals_are_explicit_and_change_nothing,
    radial_dimension_is_on_the_active_layer_in_one_transaction_and_one_undo_step,
    radial_target_from_another_document_is_refused,
};
