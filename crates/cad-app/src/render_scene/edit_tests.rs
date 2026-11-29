#![allow(unused_imports, unused_macros)]
use super::edit::dirty_entities;
use super::*;
use crate::{host::HostController, Command, CommandId, CommandPayload};
use cad_db::{
    BlockDefinition, ChangeMask, ChangeSet, DbEntity, DbObject, DrawingDatabaseBuilder, Layer,
    ObjectChange,
};
use cad_domain::{
    BlockId, DatabaseId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
    TransactionId, Transform3, ViewportId,
};
use cad_resources::ResourceKey;
use cad_scene::{ImageBatch, MaskBatch};

mod hidden_line_appends_zero_batches_and_resource_ch;
mod mask_block_database;
mod p;
pub(crate) use hidden_line_appends_zero_batches_and_resource_ch::{
    changed_images_layers_and_vendor_snapshot_identity_force_full_build,
    failed_full_build_does_not_poison_points_for_subsequent_valid_append,
    hidden_line_appends_zero_batches_and_resource_changes_fall_back,
    styled_dashed_line_uses_the_full_provider_and_compaction_path,
};
pub(crate) use mask_block_database::{
    declined_append_fixture, declined_append_rescans_point_markers_like_a_full_rebuild,
    issued_edit, mask_block_database, published_base_not_last_adopted_document_authorizes_append,
    receipt_requires_one_insert_and_the_published_revision_pair,
    sequential_appends_bind_each_immediate_predecessor, taken_append_skips_the_point_marker_rescan,
};
pub(crate) use p::{
    appendable_delta_requires_no_image_or_mask_draw_items, commit, insert_entity,
    line_append_matches_full_assembly_and_retains_predecessor_across_overlay,
    line_append_rejects_wrong_predecessor_and_font_changes, line_points,
    non_line_single_entity_inserts_take_the_append_path, p,
    point_insert_is_restricted_to_the_full_rebuild, prepare, prepare_fonts,
    receipt_declines_a_mask_insert, receipt_declines_an_image_insert, test_fonts, transition,
};
