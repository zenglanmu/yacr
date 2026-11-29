//! `REVERSE` (AutoCAD 2026) contract tests.
//!
//! Pins the selection-based reversal of LINE / LWPOLYLINE / SPLINE: the exact
//! geometry (including the arc midpoint of every bulged segment and the
//! `new(t) == old(1 − t)` spline invariant), one transaction / one undo step,
//! and every refusal (empty selection, payload, non-addressable, unsupported
//! geometry, Viewer mode) changing no revision and recording no undo entry.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_geometry::{arbitrary_axis, bulge_arc_geometry, NurbsCurve};

mod breakatpoint_splits_an_open_bulged_polyline_on_a;
mod build_rectangle_with_color;
mod p3;
pub(crate) use breakatpoint_splits_an_open_bulged_polyline_on_a::{
    breakatpoint_is_refused_in_viewer_mode,
    breakatpoint_refuses_a_point_outside_an_open_span_and_non_addressable_refs,
    breakatpoint_splits_an_open_bulged_polyline_on_a_segment,
};
pub(crate) use build_rectangle_with_color::{
    break_at_point, breakatpoint_splits_a_line_at_a_projected_off_object_point,
    breakatpoint_splits_an_arc_into_two_arcs_with_the_original_sweep, build_rectangle_with_color,
    erase_undo_restores_an_imported_zero_length_line, oops_is_refused_in_viewer_mode,
    oops_refuses_a_payload_and_never_stores_a_foreign_document_snapshot,
    oops_restores_the_last_erased_rectangle_with_a_new_id_and_one_undo_step,
    oops_restores_the_set_a_block_command_re_homed, oops_without_an_erase_is_a_named_no_op,
};
pub(crate) use p3::{
    assert_point_close, build, closed_bulged, closed_rectangle, ent, entity_count, geometry, line,
    open_bulged, p3, ref_of, reverse, reverse_is_refused_in_viewer_mode,
    reverse_keeps_every_bulged_segment_midpoint_open_and_closed,
    reverse_refuses_an_unsupported_geometry_and_writes_nothing,
    reverse_refuses_empty_selection_and_payloads_without_writing,
    reverse_refuses_non_addressable_refs_without_writing,
    reverse_spline_satisfies_new_t_equals_old_one_minus_t,
    reverse_swaps_a_line_and_undo_restores_it, revision, segment_midpoints, spline, undo_depth,
};
