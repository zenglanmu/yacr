//! 3DALIGN edit-command contract tests (Round 62).
//!
//! Pins the rigid 3D point-frame transform (orthonormal rotation with
//! determinant +1, translation, no scaling/reflection), the multi-kind in-place
//! application (LINE/CIRCLE/ARC/INSERT/Body3d), the identity no-op, the
//! one-transaction/one-undo-step shape with Redo, and the named refusal set.

#![allow(unused_imports, unused_macros)]
use super::*;

mod fixture;
mod refusals_leave_the_document_unchanged;
mod rigid_3d_frame;

pub(crate) use fixture::{
    align3d_app, align3d_payload, arc_start_point, assert_invalid_code, basis_app, dests, expected,
    geometry, line_of, mirror_order_dests, near, select_ids, sources, stored, undo_depth,
};
pub(crate) use refusals_leave_the_document_unchanged::{
    align3d_block_member_edits_the_block_definition_with_the_align_diagnostic,
    align3d_paper_space_row_transforms_in_place_like_align,
    align3d_refuses_a_foreign_reference_without_write,
    align3d_refuses_a_non_congruent_pair_without_write,
    align3d_refuses_non_finite_and_degenerate_triangles_without_write,
    align3d_refuses_untransformable_geometry_and_writes_nothing,
    align3d_refuses_wrong_point_shapes_and_empty_selection_by_name,
    viewer_mode_refuses_3dalign_without_writing,
};
pub(crate) use rigid_3d_frame::{
    align3d_identity_point_pairs_are_a_named_no_op,
    align3d_maps_a_mirror_order_triangle_by_a_proper_3d_rotation,
    align3d_three_pairs_never_scales_even_when_align_scale_is_true,
    align3d_three_pairs_transform_line_circle_arc_insert_and_body_in_place,
    align3d_transform_is_orthonormal_with_determinant_one_and_maps_the_pairs,
};
