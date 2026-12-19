//! Derived vendor representation merged into the normal scene assembly.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::render_scene::build_scene_stats_with_vendor;
use crate::vendor::{
    VendorEntityPrimitives, VendorPrimitive, VendorRepresentationStore, VendorText,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

mod a_vendor_block_reference_expands_the_imported_bl;
mod baked_hidden_paper_entity_emits_no_batch;
mod block_fit_scaling;
mod db_with_vendor_entity;
pub(crate) use a_vendor_block_reference_expands_the_imported_bl::{
    a_real_block_containing_tch_entities_expands_them,
    a_vendor_block_reference_expands_the_imported_block,
    a_vendor_block_reference_with_an_unknown_handle_draws_nothing,
    a_vendor_entity_inside_a_block_is_expanded_under_its_insert,
    baked_hidden_model_entity_emits_no_batch, db_with_baked_hidden_model_entity, line,
};
pub(crate) use baked_hidden_paper_entity_emits_no_batch::{
    assemble_vendor_text, baked_hidden_paper_entity_emits_no_batch,
    tch_explicit_newline_still_splits_lines, tch_wrap_width_does_not_split_a_single_line,
    vendor_text_engine, vendor_text_y_span,
};
pub(crate) use db_with_vendor_entity::{
    a_real_tangent_handle_maps_to_its_source_entity,
    a_store_for_another_handle_contributes_nothing, db_with_symbol_block, db_with_vendor_entity,
    vendor_primitives_merge_under_the_source_entity_id,
    vendor_text_is_shaped_with_the_host_font_engine,
};
