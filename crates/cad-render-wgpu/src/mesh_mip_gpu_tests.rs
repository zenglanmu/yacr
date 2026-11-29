//! Native GPU contracts for mesh-texture **mip filtering**.
//!
//! The reported defect: every mesh material texture was uploaded with
//! `mip_level_count: 1` and sampled with a `Nearest`-mip sampler, so a 2048²
//! albedo on a ~750 px mesh aliased into directional striations (the CLI report
//! showed `mesh_textures.bytes == 83 886 080` = 5 × 2048² × 4, i.e. level 0 only).
//!
//! These contracts are the regression fence, in `gpu_or_skip` discipline:
//!
//! 1. aperiodic noise sampled at 64× minification lands on its footprint average
//!    **with** the CPU-generated chain, and measurably does not with
//!    `mip_level_count: 1` (both runs use the renderer's production sampler);
//! 2. the upload report counts every level, so `mesh_textures.bytes` grows by
//!    ~1/3 instead of staying at level 0.
//!
//! A software adapter's result is filtering/geometry evidence only — never a
//! performance or vendor claim.
//!
//! Run serially (these bind a real device):
//!
//! ```text
//! cargo test -p cad-render-wgpu --lib --locked -- --test-threads=1 mesh_mip_gpu_tests
//! ```
#![allow(unused_imports, unused_macros)]
use super::mesh_pbr_gpu_tests::{
    gpu_or_skip, init, pbr_quad, scalar, srgb_byte, unit_uvs, BASE_KEY,
};
use crate::headless::HeadlessGpu;
use crate::renderer_impl::{generate_mip_levels, mip_level_count, mipped_rgba8_bytes, MipRole};
use cad_resources::{DecodedImage, DecodedImageCache, ResourceKey, ResourceLimits};
use std::sync::Arc;

// --- mip filtering: a minified mesh texture must not alias -------------------
//
// The reported defect: every mesh material texture was uploaded with
// `mip_level_count: 1` and no mip filtering, so a 2048² albedo on a ~750 px mesh
// aliased into directional striations instead of showing its screws, decals and
// hazard stripes. These contracts sample a **minified** texture with the
// renderer's production sampler and require the mip path to land on the
// footprint average where the one-level texture cannot.

mod a_minified_mesh_texture_is_filtered_by_its_mip_c;
mod mip_texture_size;
pub(crate) use a_minified_mesh_texture_is_filtered_by_its_mip_c::{
    a_minified_mesh_texture_is_filtered_by_its_mip_chain,
    the_mesh_texture_upload_reports_every_mip_level,
};
pub(crate) use mip_texture_size::{
    checkerboard, mean_deviation, noise_pattern, sample_minified, write_level, MIP_TARGET_SIZE,
    MIP_TEXTURE_SIZE, TEXTURE_SAMPLE_WGSL,
};
