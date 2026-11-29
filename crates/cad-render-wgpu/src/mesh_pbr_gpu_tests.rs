//! Native GPU contracts for the PBR mesh channel (ADR-0039 D6).
//!
//! These tests bind a real headless device, upload a real PBR material (generated
//! tangent frame included) and sample the presented pixels. They auto-skip when
//! no adapter is available (`SKIP ... NOT a pass`), and a software adapter's
//! result is pixel/geometry evidence only — never a performance or vendor claim.
//!
//! What is contracted (ADR-0039 invariant 7): none of these may be replaced by
//! "the shader compiles".
//!
//! 1. A **normal map** changes the presented pixels versus the flat identity
//!    normal (and the tangent frame is actually generated: the counter stays 0).
//! 2. `metallic = 1` differs from `metallic = 0` under the same light.
//! 3. An **emissive** term is visible with the light facing away.
//! 4. An **occlusion** map darkens the surface (diffuse/ambient only).
//! 5. Degenerate UVs disable the normal-map channel instead of inventing a
//!    tangent, and the event is counted.
//!
//! ADR-0044 adds the procedural IBL contracts: an unlit metal is not black, the
//! roughness selects the environment lobe, occlusion scales the indirect term,
//! the IBL-off path is the legacy lighting byte for byte, the per-frame switch
//! reshades the next frame, and (ADR-0044 §6) the HDR environment's **filmic
//! curve runs on the IBL path only**.
//!
//! These bind a real device. The environment is now HDR (~2.2× the legacy sky
//! energy) and the IBL path applies `tonemap_aces(rgb * IBL_EXPOSURE)`, so an
//! expectation stated in the readback's units has to go through the same curve:
//! `srgb_byte(aces(linear * IBL_EXPOSURE))`.
//!
//! Run serially (these bind a real device):
//!
//! ```text
//! cargo test -p cad-render-wgpu --lib --locked -- --test-threads=1 mesh_pbr_gpu_tests
//! ```
#![allow(unused_imports, unused_macros)]
use crate::headless::{create_headless_gpu, HeadlessGpu};
use crate::{BackendPreference, Camera3d, RenderTarget, Renderer};
use cad_domain::{DocumentId, EntityId, InstancePath, Point3, SelectionRef};
use cad_resources::{DecodedImage, DecodedImageCache, ResourceKey, ResourceLimits};
use cad_scene::{RenderBatch, RenderPbr, RenderTopology};
use std::sync::Arc;
use std::time::Duration;

mod metal_is_not_black_with_ibl_on;
mod size;
pub(crate) use metal_is_not_black_with_ibl_on::{
    emissive_cache, emissive_only, ibl_occlusion_scales_the_indirect_term,
    ibl_off_matches_the_legacy_lighting, ibl_roughness_selects_the_specular_lobe,
    ibl_toggle_reshades_a_frame_that_reuses_the_retained_page,
    ibl_toggle_reshades_the_next_frame_after_the_progressive_walk_completed,
    metal_is_not_black_with_ibl_on, render_frame, tonemapping_is_ibl_only, upload_only,
};
pub(crate) use size::{
    a_normal_map_changes_pixels_versus_the_flat_identity_normal, aces,
    an_occlusion_map_darkens_the_surface, camera, centre_pixel,
    degenerate_uvs_disable_the_normal_map_instead_of_inventing_a_tangent, draw,
    emissive_is_visible_with_the_light_facing_away, gpu_or_skip, ibl_byte, init, luma,
    metallic_one_differs_from_metallic_zero_under_the_same_light, pbr_quad, scalar, source,
    srgb_byte, texture_cache, the_base_colour_map_tints_the_pbr_response,
    the_metallic_roughness_map_modulates_the_scalar_factors, unit_uvs, unlit_metal, AMBIENT,
    BASE_KEY, DARK_BASE_KEY, EMISSIVE_KEY, IBL_EXPOSURE, MR_KEY, NORMAL_KEY, OCCLUSION_KEY, SIZE,
};
