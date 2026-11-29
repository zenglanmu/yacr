//! Synthetic SELECTALL contracts; not UI, GPU or vendor validation.
#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_app::{
    drawing_pick_items, AppMode, Application, Command, CommandId, CommandPayload, Document,
    SelectionSet, SessionState, ToolState,
};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, DynamicBlockState,
    DynamicBlockVisibility, Layer,
};
use cad_domain::*;

#[path = "select_all/select_all_doc.rs"]
mod select_all_doc;
#[path = "select_all/select_all_unresolved_dynamic_visibility_refuses_without_gu.rs"]
mod select_all_unresolved_dynamic_visibility_refuses_without_gu;
pub(crate) use select_all_doc::{
    builder, command, cyclic_insert_traversal_refuses_instead_of_publishing_partial_selection,
    database_hidden_ancestor_excludes_nested_insert_descendants, entity, fixture,
    hidden_ancestor_override_excludes_children_even_when_leaf_is_shown,
    hidden_children_are_excluded_and_leaf_override_can_show_them, instances, line,
    malformed_payload_preserves_prior_selection, missing_document_preserves_prior_selection,
    model_selection_preserves_exact_full_pick_refs_in_viewer_and_work_without_writes,
    nonmodel_spaces_are_unsupported_without_clearing_selection, refused,
    resolved_dynamic_visibility_excludes_hidden_members, stale_document_preserves_prior_selection,
    visible_opaque_geometry_refuses_but_hidden_opaque_is_not_pickable, CHILD, DOC, FIRST,
    INSERT_LAYER, LEAF_LAYER, SECOND,
};
pub(crate) use select_all_unresolved_dynamic_visibility_refuses_without_gu::{
    compound_with_opaque_or_unexpanded_insert_cannot_claim_complete_selection,
    depth_limited_insert_traversal_preserves_prior_selection,
    empty_model_is_an_explicit_successful_empty_selection, layer_zero_member,
    mismatched_open_document_identity_preserves_selection,
    missing_insert_definition_is_unsupported_not_an_empty_success,
    select_all_follows_the_insert_layer_of_a_layer_zero_block_member,
    unresolved_dynamic_visibility_refuses_without_guessing,
};
