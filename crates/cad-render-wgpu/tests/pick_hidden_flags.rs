//! Hidden entities are not pickable: the id pass must suppress every draw whose
//! whole-entity key carries `FLAG_HIDDEN`, exactly like the colour pass discards
//! such a fragment in-shader (`shaders/*.wgsl`).
//!
//! These tests create a real wgpu device (on the acceptance machine: the Vulkan
//! P620) and assert observable behaviour only: the id pass resolves whatever is
//! drawn *beneath* a hidden entity, the colour frame is byte-identical to a scene
//! where the hidden entity is absent, and the flags machinery (keys, pick table,
//! pulled-prefix reuse counters) is untouched. When no adapter — or no P620 — is
//! available they print an explicit skip that is **not** a pass.
//!
//! Run (serial):
//!
//! ```text
//! cargo test -p cad-render-wgpu --test pick_hidden_flags --locked -- --test-threads=1 --nocapture
//! ```

#![allow(unused_imports, unused_macros)]
use cad_domain::{
    DocumentId, EntityId, ImageAdjust, InstancePath, Point3, Revision, SelectionRef, SubElementId,
    TaskStamp, Transform3,
};
use cad_render_wgpu::headless::{create_headless_gpu, HeadlessGpu};
use cad_render_wgpu::{
    BackendPreference, Camera2d, RenderTarget, RenderTier, Renderer, FLAG_HIDDEN, FLAG_HOVERED,
    FLAG_SELECTED,
};
use cad_resources::{DecodedImage, DecodedImageCache, ResourceKey, ResourceLimits};
use cad_scene::{ImageBatch, RenderBatch, RenderTopology, SceneDelta};
use std::time::Duration;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

#[path = "pick_hidden_flags/pick_hidden_flags_disabling_selection_flags_makes_a_hidden_entit.rs"]
mod pick_hidden_flags_disabling_selection_flags_makes_a_hidden_entit;
#[path = "pick_hidden_flags/pick_hidden_flags_source.rs"]
mod pick_hidden_flags_source;
pub(crate) use pick_hidden_flags_disabling_selection_flags_makes_a_hidden_entit::{
    disabling_selection_flags_makes_a_hidden_entity_pickable_again,
    flag_updates_are_reflected_without_a_commit_and_without_re_uploads,
    hidden_entity_keeps_its_sub_element_overlay_pickable,
    hidden_entity_suppression_keeps_pulled_prefix_reuse_untouched, hidden_image_is_not_pickable,
    selected_and_hovered_entities_stay_pickable,
};
pub(crate) use pick_hidden_flags_source::{
    base_batch, camera_2d, entity_at, first_pickable_pixel, first_pickable_pixel_where, gpu,
    hidden_entity_is_not_pickable_and_the_colour_pass_discards_it,
    hidden_top_entity_reveals_the_entity_beneath_with_colour_parity, image_batch_at, init,
    init_accelerated, inked, line_band, quad, quad_with_sub_element, render, scene, solid_image,
    source,
};
