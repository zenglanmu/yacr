//! wgpu pipelines over CPU scene batches.
//!
//! Spec v2.0 §5.2, §8: the renderer does not own the window or the device. The
//! host provides a shared `Device`/`Queue`; CAD draws into a texture the host
//! composites. Camera navigation updates only small uniform buffers, never
//! the static vertex buffers.
//!
//! Two pipelines are provided: a `LineList` pipeline for polylines and a
//! `TriangleList` pipeline for mesh geometry with a depth buffer, back-face
//! culling and per-fragment shading (audit F14). The pure geometry decisions
//! live in [`geometry`] and are unit tested without a GPU.

pub use fog::FrameFog;
pub use wgpu;

pub mod geometry;

/// Named refusals for an in-place resident-batch overwrite (phase P4). See
/// [`Renderer::overwrite_batch`] and [`BatchOverwriteRefusal`].
mod fog;
mod overwrite;
pub use overwrite::BatchOverwriteRefusal;

/// Time-driven adaptive page-budget controller (pure; no wgpu types). See
/// [`pacing`] for the adaptation policy and the disabled-signal boundary.
pub mod pacing;

/// Device-resident GPU memory: accounting, the VRAM-relative application budget
/// and the explicit budget/out-of-memory refusal. See [`gpu_memory`] for the evidence rules.
pub mod gpu_memory;
pub use gpu_memory::{
    BudgetSource, GpuBudget, GpuBudgetConfig, GpuMemoryCategory, GpuMemoryRefusal,
    GpuMemoryRefusalOrigin, GpuMemoryReport, GpuMemorySource, VramHeap, VramProbe,
    DEFAULT_GPU_BUDGET_PERCENT, MEASURED_FIXTURE_GPU_BYTES,
};
use gpu_memory::{GpuCharge, GpuMemoryLedger, VramCache};

/// One-shot frame readback and PNG encoding, shared by the native headless
/// evidence path and the live carriers' explicit CAD-layer capture.
pub mod capture;

/// Native headless path: create a software device, render offscreen, read the
/// target back and encode PNG. Native only; the browser path gets its device
/// from the host canvas instead.
#[cfg(not(target_arch = "wasm32"))]
pub mod headless;

/// Measurement-only GPU frame timing (ADR 0013 class 1): the explicit opt-in
/// config, the pure feature-negotiation policy and the tick→ms conversion.
/// Never a runtime dependency; never a product default.
pub mod gpu_time;

/// Native-only surface probe presenter (Vulkan/DX12 per [`ProbeBackendPolicy`],
/// real GPU) for host bring-up. Deliberately **not** the production CAD
/// presenter: it draws only a grid, a moving colour block and corner markers,
/// performs no readback, and owns no event loop. See [`native_presenter`].
#[cfg(not(target_arch = "wasm32"))]
pub mod native_presenter;

#[cfg(not(target_arch = "wasm32"))]
pub use native_presenter::{
    NativeTextureKey, ProbeAdapterInfo, ProbeBackendPolicy, ProbeError, ProbeFrameStats,
    ProbePresentMode, ProbeStageTimings, SurfaceProbePresenter,
};

/// Native id-pass shader sources (see [`pick_at`](Renderer::pick_at)).
#[cfg(not(target_arch = "wasm32"))]
pub use pick::{pick_id_shader_sources, pick_shader_source};

/// Shared fullscreen-textured blit (surface presentation only): the WGSL source
/// and the pipeline builder used by both the native probe presenter and the wasm
/// canvas presenter, so the two presentation paths cannot drift apart.
pub(crate) mod blit;

/// Wasm-only WebGL2 canvas presenter (the browser sibling of
/// [`native_presenter`]): the host hands in a canvas, never a wgpu object.
///
/// Only [`CanvasPresenter`](canvas::CanvasPresenter) is
/// `#[cfg(target_arch = "wasm32")]` — it owns a `web_sys::HtmlCanvasElement` and a
/// WebGL2 surface. The framework-free policy around it
/// ([`CanvasError`](canvas::CanvasError),
/// [`SurfaceStatus`](canvas::SurfaceStatus) and the physical-size/format rules) is
/// compiled on every target so its unit tests run in the ordinary native
/// `cargo test` instead of being skipped with the browser-only code.
pub mod canvas;

/// Alias for hosts that think of this as a native surface presenter. The
/// canonical name stays [`SurfaceProbePresenter`] so existing callers compile.
#[cfg(not(target_arch = "wasm32"))]
pub use native_presenter::SurfaceProbePresenter as NativeSurfacePresenter;

use cad_diagnostics::codes;
use cad_diagnostics::{DiagnosticParameter, DiagnosticReason};
use cad_domain::*;
use cad_resources::{DecodedImage, DecodedImageCache, ResourceKey};
use cad_scene::{FrameBudget, ImageBatch, MaskBatch, RenderTopology, SceneDelta};
use geometry::OverBudget;
pub use geometry::{
    clamp_alpha, classify_alpha, plan_draw_order, AlphaClass, BatchOrderEntry, DrawOrderCache,
    DrawOrderPlan,
};
pub use geometry::{
    front_face_ccw, has_vertex_colors, normals_need_repair, repaired_colors, repaired_normals,
    winding_is_flipped,
};
pub use geometry::{Camera2d, Camera3d};
use std::collections::HashMap;
use std::sync::Arc;

/// The CAD render-target clear color: **pure black, fully opaque**.
///
/// This is the actual clear of the CAD render target (not a DOM/CSS overlay) and
/// is the default for every space (model and paper): a host that needs a
/// different background supplies it per frame through
/// [`RenderTarget::clear_color`](api_types::RenderTarget), and the renderer never
/// reads a configuration of its own.
pub(crate) const CAD_CLEAR_COLOR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// Where a render call's error scope reported a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScopeOutcome {
    Clean,
    FrameError,
    /// Only native backends classify a poll timeout as loss; on wasm the
    /// non-blocking poll never produces it, but the outcome type is shared.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    DeviceLost,
}

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The CAD renderer. Owns only derived GPU resources.
pub struct Renderer {
    pub preference: BackendPreference,
    pub recovery_limit: u32,
    /// Per-frame vertex/triangle budget, enforced before submission.
    ///
    /// This is the **un-paced ceiling**. Adaptive pacing scales a copy of it per
    /// frame (see [`pacing`]); every consumer that deliberately ignores pacing
    /// (picking) reads this field directly.
    pub frame_budget: FrameBudget,
    gpu: GpuResources,
    pipelines: GeometryResources,
    targets: FrameTargets,
    scene: SceneState,
    arena: UniformState,
    state: RuntimeState,
}

impl Default for Renderer {
    fn default() -> Self {
        Renderer::new(BackendPreference::Auto)
    }
}

/// Chunk-level view culling (backlog §P1): pure predicate over the retained
/// per-chunk world AABBs. Kept separate from the planners so it is unit-testable
/// without a GPU.
mod cull;
mod edge_lod;
mod gpu_batch;
mod mesh_lod;
mod pbr_texture;
/// Native id-pass + readback (`Renderer::pick_at`). The browser tiers keep CPU
/// picking (`cad_spatial`); a blocking GPU→CPU readback is not available there.
#[cfg(not(target_arch = "wasm32"))]
mod pick;
mod plan;
mod renderer_impl;
mod texture_residency;
mod texture_source;
pub use texture_residency::RenderResidencyStats;
pub use texture_source::TextureSourceMap;
mod shadow;
pub(crate) use cull::{class_visible, ChunkCull, WorldAabb};
pub(crate) use shadow::{ShadowFrame, ShadowPlan};
mod mask_coverage;
pub(crate) use gpu_batch::{GpuBatch, GpuMeshLod, GpuMeshLodLevel};
pub(crate) use mask_coverage::MaskCoverage;
pub(crate) use pbr_texture::{PbrIdentities, PbrTextureSet};
pub(crate) use plan::*;

// Private accelerated-tier GPU contracts for the pulled-prefix fast path. Test
// only (it reads private renderer state and needs a real device); native only,
// like `headless`.
/// Native GPU contract for the cast-shadow pass: a lit ground plane darkens
/// under an elevated occluder when the document sun casts, on both the merged
/// chunk and per-batch shadow pipelines.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod cast_shadow_gpu_tests;
/// Native GPU contracts for the in-place **SDF conic** overwrite (P4 follow-up).
/// Test only: shares `overwrite_gpu_tests`' device/commit/pixel helpers.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod conic_overwrite_gpu_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod cursor_transient_gpu_tests;
/// Native GPU contracts for mesh-texture mip filtering: a minified checkerboard
/// must sample its footprint average with the uploaded chain, not alias.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod mesh_mip_gpu_tests;
/// Native GPU contracts for the PBR channel (ADR-0039 D6): normal map, metallic,
/// emissive and occlusion each provably change the presented pixels.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod mesh_pbr_gpu_tests;
/// Native GPU contracts for the textured-mesh channel (ADR-0038 D9): a real
/// texture is sampled, and an unresolved key draws untextured + is reported.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod mesh_textured_gpu_tests;
/// Native GPU contracts for the mesh material sampler wrap: glTF's default is
/// REPEAT, so a V ∈ [1, 2] quad must reach the texture instead of clamping to
/// its last row (ADR-0044 §7).
#[cfg(all(test, not(target_arch = "wasm32")))]
mod mesh_wrap_gpu_tests;
/// Native GPU contracts for the in-place resident-batch overwrite (P4). Test
/// only: it reads private renderer state and needs a real device.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod overwrite_gpu_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod pulled_budget_gpu_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod pulled_prefix_gpu_tests;
#[cfg(test)]
mod tests;

mod api_types;
mod gpu_image;
mod gpu_mask;
mod gpu_types;
mod renderer_fields;
mod renderer_state;
mod renderer_state_fields;
mod uniform_arena;

pub use api_types::*;
pub(crate) use gpu_image::*;
pub(crate) use gpu_mask::GpuMask;
pub(crate) use gpu_types::*;
use renderer_fields::*;
pub use renderer_state::*;
use renderer_state_fields::*;
pub(crate) use uniform_arena::*;
/// The MSAA sample counts this adapter supports for the renderer's colour and
/// depth attachments.
///
/// The renderer's base colour format is `Rgba8UnormSrgb`; `Depth32Float` is its
/// depth format. A count is reported only when **both** formats support it and
/// the colour format can resolve. `1` is always present. A `wgpu::Device` cannot
/// answer this question, so the host reads it from its adapter at presenter
/// construction and hands it to [`Renderer::set_supported_msaa_samples`].
pub fn supported_msaa_samples(adapter: &wgpu::Adapter) -> Vec<u32> {
    let colour = adapter.get_texture_format_features(wgpu::TextureFormat::Rgba8UnormSrgb);
    let depth = adapter.get_texture_format_features(wgpu::TextureFormat::Depth32Float);
    [1, 2, 4]
        .into_iter()
        .filter(|&count| {
            if count == 1 {
                return true;
            }
            colour.flags.sample_count_supported(count)
                && depth.flags.sample_count_supported(count)
                && colour
                    .flags
                    .contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
        })
        .collect()
}
