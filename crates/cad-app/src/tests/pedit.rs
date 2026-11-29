//! `PEDIT` (AutoCAD 2026) contract tests.
//!
//! Pins the selection rule (one directly addressable model-space LWPOLYLINE,
//! plus the touching JOIN picks), the exact writes for `CLOSE`/`OPEN`/`REVERSE`,
//! `JOIN`, `FIT`, `SPLINE`, `DECURVE` and `UNDO`, the `PEDITACCEPT` conversion
//! answer, the named no-ops (`pedit.already_closed` / `pedit.already_open` /
//! `pedit.already_fit` / `pedit.already_decurved`) and every named refusal:
//! none of them bumps the revision or records an undo entry. A real change is
//! exactly one transaction / one undo step.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{
    PeditEditCommand, PeditEditOption, PeditVertexAction, PeditVertexCommand,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_geometry::{arbitrary_axis, bulge_arc_geometry, clamped_uniform_knots, NurbsCurve};

mod edit_vertex_tangent_and_bare_width_are_named_cap;
#[path = "pedit_extended.rs"]
mod extended;
mod p3;
mod reverse_reuses_the_reverse_rule_on_an_open_bulge;
pub(crate) use edit_vertex_tangent_and_bare_width_are_named_cap::{
    edit_vertex_tangent_and_bare_width_are_named_capability_refusals, entity_count,
    join_tessellates_a_touching_spline_pick_and_reports_it, touching_spline,
};
pub(crate) use p3::{
    assert_invalid, assert_point_close, assert_unsupported, assert_wrote_nothing, build,
    chord_direction, close_flips_an_open_polyline_in_one_undo_and_preserves_everything_else,
    close_on_an_already_closed_polyline_is_a_named_noop,
    close_refuses_an_open_polyline_with_fewer_than_three_vertices, closed_bulged, ent, entity,
    geometry, line, open_bulged,
    open_flips_a_closed_polyline_in_one_undo_and_preserves_everything_else,
    open_on_an_already_open_polyline_is_a_named_noop, open_two_vertices, p3, pedit, pedit_edit,
    pedit_edit_with, ref_of, revision, rotate, segment_midpoints, select, straight_piece,
    undo_depth,
};
pub(crate) use reverse_reuses_the_reverse_rule_on_an_open_bulge::{
    a_foreign_payload_is_refused, bare_pedit_is_refused_with_the_implemented_option_list,
    edit_vertex_insert_splits_the_bulged_segment_without_changing_the_shape,
    edit_vertex_move_changes_one_vertex_and_keeps_the_bulges,
    edit_vertex_next_and_previous_are_read_only_reports,
    edit_vertex_refuses_out_of_range_and_off_curve_requests_by_name,
    edit_vertex_straighten_removes_the_interior_vertices,
    empty_or_multiple_selection_is_refused_and_writes_nothing,
    non_addressable_and_paper_space_refs_are_refused, non_polyline_geometry_is_refused_by_name,
    reverse_reuses_the_reverse_rule_on_an_open_bulged_polyline,
    reverse_supports_a_closed_bulged_polyline, vertex_action,
    viewer_mode_is_refused_before_anything_is_read_or_written,
};
