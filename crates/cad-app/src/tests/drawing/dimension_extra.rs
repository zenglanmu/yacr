//! DIMROTATED create-command contract tests (AutoCAD 2026).
//!
//! The rotated linear dimension uses the **existing** `DimensionKind::Linear {
//! rotation }` subtype and the shared synthesis, so the numeric contracts are the
//! synthesis's own measurement formula: the projection of the origin separation
//! onto the dimension line's direction,
//! `|cos θ · Δx + sin θ · Δy|`. The angle arrives in the payload in radians (the
//! host converts the session `dimRotation` degrees exactly once).
//!
//! Pinned here:
//!
//! * `0` measures the X extent, `π/2` the Y extent and `30°` the 30° projection;
//! * one entity lands in one transaction / one undo step on the active layer;
//! * a non-finite angle, an off-plane triple, coincident origins and a
//!   zero-measurement direction are named refusals that change nothing;
//! * Viewer mode refuses the command before any write.

#![allow(unused_imports, unused_macros)]
use super::*;

mod dimrotated_object_form_measures_a_circle_along_t;
mod payload;
pub(crate) use dimrotated_object_form_measures_a_circle_along_t::{
    dimrotated_new_forms_refuse_by_name_without_writing,
    dimrotated_object_form_measures_a_circle_along_the_dimension_direction,
};
pub(crate) use payload::{
    approx, dimrotated_is_work_only_and_refused_in_viewer_mode,
    dimrotated_object_form_uses_the_selected_line_endpoints,
    dimrotated_points_form_stores_the_text_override_like_dimedit, linear_points, object_payload,
    one_transaction_one_undo_step_and_one_entity, payload, points_payload_with_text, ref_to,
    refusals_change_nothing_and_name_their_reason, rotation_of, stored,
    thirty_degrees_measures_the_projection_onto_the_rotated_direction, undo_depth,
    zero_degrees_measures_the_x_extent_and_pi_over_two_the_y_extent,
};
