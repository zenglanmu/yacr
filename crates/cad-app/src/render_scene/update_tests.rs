//! P4 single-entity display update (in-place batch overwrite).
//!
//! Deterministic and GPU-free: these tests inspect the commit classification, the
//! resident CPU base and the per-entity index. The GPU write itself is contracted
//! in `cad-render-wgpu` (`renderer_impl::overwrite_gpu_tests`) and the engine's
//! apply/fallback admission in `cad-engine` (`render::runtime::tests`).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::layers::LayerOverrideSet;
use crate::render_scene::edit::dirty_entities;
use cad_db::{
    ChangeMask, ChangeSet, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder,
    EntityColor, EntityLineType, EntityRenderAttributes, EntityTransparency, Layer,
    LinetypePattern, ObjectChange,
};
use cad_domain::{
    DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, TransactionId, Transform3,
};
use cad_representation::SpaceSelection;
use cad_scene::RenderTopology;
use std::sync::Arc;

mod a_circle_transform_update_keeps_the_resident_con;
mod a_style_linetype_change_that_changes_the_footpri;
mod p;
pub(crate) use a_circle_transform_update_keeps_the_resident_con::a_circle_transform_update_keeps_the_resident_conic_base;
pub(crate) use a_style_linetype_change_that_changes_the_footpri::{
    a_style_linetype_change_that_changes_the_footprint_falls_back_to_a_full_rebuild,
    an_update_that_does_not_fit_falls_back_to_a_full_rebuild,
    classification_keeps_a_mixed_update_and_insert_on_the_full_rebuild, database_with_circle,
    transform_update_keeps_the_resident_base_and_moves_the_batch_in_place,
};
pub(crate) use p::{
    a_style_colour_update_keeps_the_resident_base_and_recolours_the_batch,
    classification_admits_a_geometry_update_and_keeps_the_resident_base,
    classification_admits_one_transform_update,
    classification_keeps_a_metadata_only_update_on_the_full_rebuild,
    classification_keeps_a_multi_entity_geometry_update_on_the_full_rebuild,
    classification_keeps_a_references_update_on_the_full_rebuild, database_builder, database_with,
    move_entity, p, prepare,
};
