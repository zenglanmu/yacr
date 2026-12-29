//! Database-derived scene assembly, independent of the UI/GPU lifecycle.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use crate::layers::LayerOverrideSet;
use crate::render_scene::DisplaySettings;
use crate::vendor::{
    VendorPrimitive, VendorRepresentationStore, BLOCK_FIT_ANCHOR_BOTTOM_CENTER,
    BLOCK_FIT_ANCHOR_CENTER_XY, BLOCK_FIT_EXTENT_EPSILON, BLOCK_FIT_FLAG_MIRROR_X,
    BLOCK_FIT_FLAG_MIRROR_Y, BLOCK_FIT_FLAG_Y_FOLLOW_X, BLOCK_FIT_TARGET_EPSILON,
};
use cad_db::DrawingDatabase;
use cad_db::LinetypePattern;
use cad_domain::{
    CadResult, Completeness, EntityId, GeometrySource, InstancePath, Point3, Precision,
    SelectionRef, TaskStamp, TextAlignH, TextAlignV, TolerancePolicy,
};
use cad_representation::layout::enumerate_layouts;
use cad_representation::{
    ConicSegment, DisplayFragment, DisplayPrimitive, FontEngine, LayoutDescriptor,
    ProviderRegistry, RepresentationContext, SpaceSelection, DEFAULT_LINEWEIGHT_MM,
};
use cad_resources::pointcloud::DecodedPointCloudCache;
use cad_resources::DecodedImageCache;
use cad_scene::{
    clip_delta, ClipPlane, RenderBatch, RenderTopology, SceneBudget, SceneCache, SceneDelta,
};

mod append_vendor_fragments;
mod build_scene;
mod line_merge_extent_ok;
mod plan_cut;
mod plan_poche;
pub(crate) use append_vendor_fragments::{
    append_block_vendor_fragments, append_vendor_fragments, same_render_style, text_align,
    BlockVendorContext, InstancePlacement,
};
pub(crate) use build_scene::{
    build_model_entity_scene, build_scene_stats_with_vendor_indexed,
    build_scene_with_space_and_images_and_vendor_indexed, model_entity_representation,
};
pub use build_scene::{
    build_scene, build_scene_stats, build_scene_stats_with_vendor, build_scene_with_fonts,
    build_scene_with_overrides, build_scene_with_space, build_scene_with_space_and_images,
    build_scene_with_space_and_images_and_vendor, model_scene_merge_stats,
    scene_annotation_scale_for_space, SceneAssemblyStats,
};
pub use line_merge_extent_ok::layout_descriptors;
pub(crate) use line_merge_extent_ok::{
    line_merge_extent_ok, section_clip, tally_adjacent_merge_candidates,
};
pub use plan_cut::MAX_PLAN_CUT;
pub(crate) use plan_cut::{
    append_cut_batches, collect_cut_segments, plan_cut_clip, plan_symbol_batch,
};
pub(crate) use plan_poche::poche_batches;
