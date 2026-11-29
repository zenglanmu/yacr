//! DIMBASELINE / DIMCONTINUE create-command contract tests (ADR 0017 decision C,
//! P5f — the 2026-10-21 un-gating).
//!
//! The numeric contracts pinned here:
//!
//! * **DIMBASELINE** row `i` (`i = 1..=N`, pick order) is
//!   `first = base.first`, `second = P_i`, `rotation = base.rotation`, and its
//!   dimension line sits at `base.location + n̂ · (i · DIMDLI)` where `n̂` is the
//!   base normal pointing **away from that row's measured geometry**;
//! * the stacking normal **flips** when the base dimension line is on the other
//!   side of the geometry;
//! * **DIMCONTINUE** chains `base.second → P_1 → … → P_N` on the base's own
//!   dimension line (`base.location`, no stacking), with the per-segment
//!   measurements equal to the projections along the base direction;
//! * `DIMDLI` (`DimensionStyleValues::dim_line_increment`) is the row spacing and
//!   is honoured from the style; it **never** changes a dimension's display;
//! * all N rows land in **one transaction / one undo step** on the active layer,
//!   and one undo removes every row;
//! * every refusal is named, opens no transaction and writes nothing;
//! * the created rows survive an export → re-import as real `DIMENSION` entities.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

mod base_id;
mod the_whole_batch_is_one_transaction_and_one_undo;
pub(crate) use base_id::{
    a_base_on_the_other_side_flips_the_stacking_normal, approx, chain_app, default_app,
    dimbaseline_stacks_one_dimension_per_point_away_from_the_geometry,
    dimcontinue_chains_segments_on_the_base_dimension_line, entity_count, linear_entity,
    linear_points, payload, rotation_of, standard_style, stored, synthesized,
    the_row_spacing_never_changes_a_dimensions_display,
    the_style_dline_increment_sets_the_row_spacing, undo_depth, ALIGNED_ID, BASE_ID, LINE_ID,
    ORDINATE_ID, RADIAL_ID,
};
pub(crate) use the_whole_batch_is_one_transaction_and_one_undo::{
    a_base_deleted_after_the_pick_is_refused_at_apply_time,
    a_missing_active_layer_and_viewer_mode_are_refused_by_name,
    an_undecidable_stacking_side_is_refused_instead_of_guessed,
    created_rows_round_trip_through_the_dxf_export, every_refusal_is_named_and_writes_nothing,
    linear_points_filtered, the_whole_batch_is_one_transaction_and_one_undo_step,
};
