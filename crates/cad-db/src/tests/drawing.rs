//! Drawing write transaction (docs/drawing-edit.md §1).

#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// Drawing write transaction (docs/drawing-edit.md §1)
// ---------------------------------------------------------------------------

mod construct_line;
mod drawing_insert_commits_in_order_and_bumps_revisi;
mod drawing_transform_bakes_image_placement_and_mask;
mod drawing_transform_insert_composes_onto_the_insta;
pub(crate) use drawing_insert_commits_in_order_and_bumps_revisi::{
    drawing_delete_missing_entity_is_rejected, drawing_double_modification_is_rejected,
    drawing_empty_transaction_is_a_noop, drawing_insert_commits_in_order_and_bumps_revision,
    drawing_invalid_change_rejects_the_whole_transaction,
    drawing_key_mismatch_and_object_mismatch_are_rejected,
    drawing_missing_layer_and_missing_space_are_rejected, drawing_rollback_leaves_no_state,
    drawing_transform_circle_requires_similarity,
    drawing_transform_emits_transform_and_geometry_and_bakes_the_move,
    drawing_transform_mirror_is_rejected_for_arcs_not_dropped,
    drawing_transform_unsupported_kind_is_rejected_and_stops_nothing,
    drawing_update_masks_distinguish_geometry_and_style,
};
pub(crate) use drawing_transform_bakes_image_placement_and_mask::drawing_transform_bakes_image_placement_and_mask_boundary;
pub(crate) use drawing_transform_insert_composes_onto_the_insta::{
    drawing_builder_initialises_allocator_from_block_members_too,
    drawing_delete_cleans_block_membership_and_render_attributes,
    drawing_delete_prunes_dynamic_visibility_lists,
    drawing_id_allocation_is_monotonic_and_never_reuses_a_deleted_id,
    drawing_insert_into_block_auto_registers_membership, drawing_reason_is_required,
    drawing_scene_identity_changes_on_every_write,
    drawing_transform_insert_composes_onto_the_instance,
    drawing_validate_geometry_covers_supported_kinds,
};
