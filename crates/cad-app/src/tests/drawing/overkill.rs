//! `OVERKILL` (Delete Duplicate Objects) contract tests.
//!
//! Pins the documented model end to end against a real database: the tolerance
//! (0 = exact) and its effect on comparison, the modelled ignore toggles, the
//! collinear combines (partial overlap and end-to-end), arc-over-circle removal,
//! polyline segment optimisation / cross-object duplicate segments, the
//! `Do Not Break Polylines` switch, the named unmodelled-property refusals and the
//! one-transaction / one-undo rule.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor, EntityRenderAttributes, Layer,
};

mod overkill_optimizes_polyline_segments_and_duplica;
mod p3;
pub(crate) use overkill_optimizes_polyline_segments_and_duplica::{
    overkill_is_refused_in_viewer_mode,
    overkill_optimizes_polyline_segments_and_duplicate_standalone_segments,
    overkill_refuses_empty_selection_bad_tolerance_and_foreign_payloads,
    overkill_refuses_unmodelled_comparisons_and_reports_the_named_noops,
    overkill_reports_a_per_segment_bulge_layout_without_guessing,
};
pub(crate) use p3::{
    build, codes, ent, entity_count, geometry, line, overkill_combines_end_to_end_collinear_lines,
    overkill_combines_partially_overlapping_collinear_lines,
    overkill_deletes_an_arc_drawn_over_a_circle,
    overkill_deletes_duplicates_and_keeps_the_lowest_draw_order,
    overkill_ignore_layer_and_ignore_color_are_honoured,
    overkill_tolerance_zero_is_exact_and_a_positive_tolerance_compares, p3, payload, present,
    ref_of, revision, run, select, undo_depth,
};
