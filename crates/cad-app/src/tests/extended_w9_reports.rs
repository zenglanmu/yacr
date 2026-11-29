//! Wave 9 report/refusal contracts: `UNITS`, `DIM`, the `TXTEXP` explosion and
//! the stable named refusals around them.
//!
//! `UNITS` reports the live document settings and writes the representable subset
//! (declared unit + linear precision + length/angle formats); `DIM` and
//! `SPACETRANS` are read-only reports; `TXTEXP` is a real 2D edit (font outlines
//! to polylines, one transaction / one undo step); the rest are stable named
//! refusals. A refusal never writes the drawing, bumps the revision or records
//! history, so every non-writing class stays Viewer-legal.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_extended_w9_reports::text_explode::install_outline_fonts;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_representation::FontEngine;

mod revision;
mod wave9_reports_and_refusals_are_viewer_legal;
pub(crate) use revision::{
    declared_units, dim_lists_the_implemented_dimension_selectors_without_creating_one, execute,
    revision, units_refuses_empty_out_of_range_and_viewer_writes,
    units_reports_the_live_document_header_without_writing, units_settings,
    units_settings_round_trip_through_document_json,
    units_writes_length_and_angle_settings_in_one_header_revision,
    units_writes_the_declared_unit_and_precision_in_one_header_revision,
    wave9_report_refusals_answer_with_their_exact_stable_reason, REFUSALS,
};
pub(crate) use wave9_reports_and_refusals_are_viewer_legal::{
    app_with, entities, outline_fonts, select, shx_font_available,
    spacetrans_converts_a_model_distance_to_paper_for_the_active_viewport,
    spacetrans_refuses_model_space_and_an_unresolvable_viewport, text_entity,
    txtexp_explodes_text_into_closed_outline_polylines_in_one_undo_step, txtexp_is_work_only,
    txtexp_keeps_shx_pen_strokes_as_open_polylines, txtexp_refusals_are_named_and_write_nothing,
    txtexp_reports_the_unwrapped_mtext_rule, undo_depth,
    wave9_reports_and_refusals_are_viewer_legal,
};
