//! HATCH creation contract tests (ADR 0018 decision D, P6b).
//!
//! Pins the pre-selection boundary shape (one loop per selected entity), the
//! numeric solid/pattern results, the style dispatch by **filled area**, the named
//! refusal surface (no transaction on any refusal), the one-transaction/one-undo
//! shape, and the first **export round trip of a created hatch**.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

// ---------------------------------------------------------------------------
// Fixtures and helpers
// ---------------------------------------------------------------------------

mod a_polyline_with_bulges_is_one_loop_with_its_bulg;
mod hatch_app;
pub(crate) use a_polyline_with_bulges_is_one_loop_with_its_bulg::{
    a_block_instance_or_sub_element_boundary_is_refused,
    a_clockwise_z_flat_polyline_keeps_the_plane_and_the_bulge_side,
    a_created_user_defined_hatch_exports_and_reimports_as_a_hatch,
    a_missing_active_layer_is_refused_without_a_transaction,
    a_polyline_with_bulges_is_one_loop_with_its_bulges_preserved,
    a_selection_that_is_not_coplanar_with_one_normal_is_refused,
    an_empty_selection_is_refused_by_name,
    an_out_of_range_parameter_is_refused_by_name_before_any_write,
    hatch_inserts_one_entity_in_one_transaction_and_one_undo_step,
    hatch_is_work_only_and_refused_in_viewer_mode,
    the_creation_path_boundary_defects_refuse_the_whole_command,
    unsupported_boundary_kinds_are_refused_by_name,
};
pub(crate) use hatch_app::{
    a_full_ellipse_is_one_sampled_loop_and_fills_its_area,
    a_rotated_user_defined_pattern_stays_perpendicular_to_its_angle,
    a_selected_circle_becomes_one_exact_arc_loop_and_a_solid_fill,
    a_three_level_nesting_separates_outer_from_normal,
    a_user_defined_pattern_synthesizes_the_expected_line_count_and_length, assert_refused, circle,
    entity_count, filled_area, hatch_app, hatch_payload,
    nested_boundaries_dispatch_the_style_by_filled_area, pattern_lines, run, set_flag, set_number,
    set_style, square, the_hatch, undo_depth, user_defined,
};
