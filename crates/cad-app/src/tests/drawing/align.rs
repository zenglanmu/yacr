//! ALIGN edit-command contract tests (ADR 0016 decision F).
//!
//! Pins the two-pair move+rotate transform, the `AlignScale` uniform-scale
//! behaviour (and the default-off difference), the explicit refusal set, and the
//! one-transaction/one-undo-step in-place shape.

#![allow(unused_imports, unused_macros)]
use super::*;

mod align_app;
mod align_three_pairs_is_a_rigid_rotation_and_transl;
pub(crate) use align_app::{
    align_app, align_is_one_transaction_one_undo_step_and_undo_restores_exactly,
    align_one_pair_identity_is_the_named_no_op, align_one_pair_is_a_pure_move, align_payload,
    align_refuses_non_finite_degenerate_and_empty_inputs_without_change,
    align_refuses_untransformable_geometry_and_writes_nothing,
    align_scale_true_applies_a_uniform_scale_about_the_first_source_point,
    align_scale_true_keeps_a_rectangle_a_rectangle_with_the_expected_side_ratio,
    align_two_pairs_move_and_rotate_without_scaling, assert_invalid_code, entity_count, line_of,
    near, polyline_of, select, set_align_scale, two_pairs, undo_depth,
};
pub(crate) use align_three_pairs_is_a_rigid_rotation_and_transl::{
    align_three_pairs_is_a_rigid_rotation_and_translation,
    align_three_pairs_never_scales_even_when_align_scale_is_true,
    align_three_pairs_refuses_a_mirror_order_triangle,
    align_three_pairs_refuses_non_coplanar_and_degenerate_triangles,
    viewer_mode_refuses_align_without_writing,
};
