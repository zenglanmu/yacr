#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};

use crate::{
    DisplayFragment, DisplayPrimitive, DisplayRepresentation, ImageVertex, ProviderRegistry,
    RepresentationContext,
};

// ---- paper build integration for the new clip paths --------------------

mod paper_build_clips_a_model_mesh_per_triangle_and;
mod paper_build_intersects_an_entity_clip_with_a_vie;
pub(crate) use paper_build_clips_a_model_mesh_per_triangle_and::{
    clipped_image_layout, paper_build_clips_a_model_image_quad_with_interpolated_uvs,
    paper_build_clips_a_model_mesh_per_triangle_and_stays_complete,
    paper_build_keeps_an_unclippable_mesh_partial_and_reported,
    paper_build_keeps_unshaped_text_partial_with_a_precise_reason, ClippedImageProvider,
    ImageProvider,
};
pub(crate) use paper_build_intersects_an_entity_clip_with_a_vie::{
    paper_build_intersects_an_entity_clip_with_a_viewport_cut,
    paper_build_keeps_a_non_convex_entity_clip_and_reports_it,
};
