//! `GRIPSTRETCH` command contract tests (`crate::app_drawing::grip`).
//!
//! Pins the write path the grip model's doc mandates: re-read the addressed
//! entity, re-validate the handle against the **current** geometry, and stage
//! exactly one `update_entity` in one transaction / one undo step. Every refusal
//! is named and happens **before** the transaction, so it changes no revision,
//! records no undo entry and writes no transaction — the reason a zero
//! displacement is an error rather than an empty `Ok`.
//!
//! No renderer marker, host arming or pointer routing is involved (none exists):
//! the payload is built directly here, exactly as a future gesture lane would.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::grips::{
    GripKind, REASON_NON_FINITE_TARGET, REASON_STALE_HANDLE, REASON_TARGET_MISSING,
    REASON_UNSUPPORTED_KIND, REASON_ZERO_DISPLACEMENT,
};

use super::grip_fixture::*;
use crate::tests::grips::assert_bits_eq;
use cad_domain::DimensionPoints;

mod dimension_definition_point_drag_re_synthesizes_i;
mod line_start_grip_drag_is_one_change_one_undo_step;
mod text_insertion_grip_drag_is_one_change_one_undo;
pub(crate) use dimension_definition_point_drag_re_synthesizes_i::{
    a_dimension_drag_onto_its_own_point_records_nothing,
    dimension_definition_point_drag_re_synthesizes_in_one_undo_step_and_undoes_exactly,
};
pub(crate) use line_start_grip_drag_is_one_change_one_undo_step::{
    a_quadrant_drag_that_would_zero_the_radius_is_refused_without_a_write,
    an_arc_endpoint_drag_that_collapses_the_arc_is_refused_before_any_write,
    arc_endpoint_grip_drag_is_one_change_one_undo_step_and_undoes_exactly,
    circle_quadrant_grip_drag_sets_the_radius_in_one_undo_step,
    line_end_grip_drag_leaves_the_start_endpoint_bit_identical,
    line_midpoint_grip_drag_translates_one_line_in_one_undo_step,
    line_start_grip_drag_is_one_change_one_undo_step_and_undoes_exactly,
    polyline_vertex_grip_drag_is_one_change_one_undo_step_and_undoes_exactly,
    spline_control_point_grip_drag_is_one_change_one_undo_step_and_undoes_exactly,
};
pub(crate) use text_insertion_grip_drag_is_one_change_one_undo::{
    a_bare_payload_is_refused_instead_of_fabricating_a_drag,
    a_geometry_without_a_grip_model_is_refused_as_an_unsupported_kind,
    a_non_finite_target_is_refused_before_any_write,
    a_non_model_space_target_reuses_the_addressability_refusal,
    ellipse_quadrant_grip_drag_is_one_change_one_undo_step_and_undoes_exactly,
    insert_insertion_grip_drag_is_one_change_one_undo_step_and_undoes_exactly,
    point_grip_drag_moves_the_position_in_one_undo_step,
    stale_or_deleted_handles_are_refused_and_write_nothing,
    text_insertion_grip_drag_is_one_change_one_undo_step_and_undoes_exactly,
    zero_displacement_is_refused_with_no_revision_change_and_no_undo_entry,
};
