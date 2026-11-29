//! `INSERT` (block reference) insertion-point grip contract tests (`crate::grips`).
//!
//! A block reference is the first geometry in this model whose handle position is
//! **derived from a transform**: `SemanticGeometry::Insert { block, transform , attributes: Vec::new()}`
//! stores a 4x4 affine placement, and the handle is that placement's **insertion
//! point** — the image of the block-space origin under it (the importer folds the
//! block base point into the placement, so this is the stored `INSERT` insertion
//! point; see `cad-connector-acadrust`'s `insert_array_transform`/`block_placement`).
//! `Transform3::apply_point` has no homogeneous divide, so that image is exactly
//! the matrix's translation column.
//!
//! These tests pin the two claims that make the rule unambiguous:
//!
//! * the handle is the **transformed origin**, at the exact `f64` bits — for a
//!   translation-only placement and, crucially, for a rotated + non-uniformly
//!   scaled one (the second catches "the handle is the translation read as a
//!   point" and any confusion with a base point or a centroid);
//! * a drag is a **rigid move**: only the translation column changes, so the whole
//!   3x3 linear part (rotation, non-uniform scale, mirror), row 3 and `block` stay
//!   bit-identical, and the new insertion point is the target bit for bit. A drag
//!   therefore never rotates or scales a block reference.
//!
//! The anti-bug assertion is
//! [`a_rigid_drag_keeps_every_block_space_point_consistent`]: `new ∘ old⁻¹` must be
//! the pure translation `to - old_origin` for every sample point, which fails for
//! any rule that writes the target somewhere other than the origin's image.
//!
//! Block **members** (instance paths), block **attributes** and points **inside** a
//! block are **NOT IMPLEMENTED** and are not reachable from a `GripId` at all; this
//! module only describes the top-level model-space reference it is handed.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::grips::{assert_bits_eq, assert_reason, ent, grip_id, multi_leader, p3};
use crate::grips::{
    apply_grip, grip_hit, grip_hit_planar, grips_for_entity, Grip, GripId, GripKind,
    REASON_DEGENERATE_TRANSFORM, REASON_NON_FINITE_TARGET, REASON_STALE_HANDLE,
    REASON_UNSUPPORTED_KIND, REASON_ZERO_DISPLACEMENT,
};

mod a_non_finite_stored_placement_is_refused_by_name;
mod block;
pub(crate) use a_non_finite_stored_placement_is_refused_by_name::{
    a_grip_less_kind_still_reports_unsupported_kind, a_non_finite_insertion_point_is_never_a_hit,
    a_non_finite_stored_placement_is_refused_by_name,
    a_query_at_the_insertion_point_hits_the_insertion_grip,
    an_exact_tie_at_a_shared_point_goes_to_the_first_candidate, corrupt_placement,
    nan_translation_placement, the_insert_handle_is_the_same_grip_value_shape_as_every_other_kind,
    the_plan_view_rule_hits_an_insert_at_another_elevation,
};
pub(crate) use block::{
    a_rigid_drag_keeps_every_block_space_point_consistent,
    a_singular_but_finite_placement_is_still_translatable,
    an_insert_drag_onto_its_own_insertion_point_writes_nothing, assert_close, column_lengths,
    dragging_the_insertion_grip_moves_the_reference_rigidly, fixtures,
    handle_identity_is_checked_before_the_target_and_before_the_placement,
    insert_exposes_exactly_one_insertion_grip_at_the_transformed_origin, insert_parts,
    insert_refuses_a_non_finite_target, insert_refuses_every_kind_and_index_it_has_no_handle_for,
    linear_bits, rotated, rotated_transform, sub3,
    the_handle_is_the_origin_image_not_a_point_of_the_linear_part, transformed_origin,
    translated_at, BLOCK, PLAIN_AT, ROTATED_AT, ROTATION, SCALE,
};
