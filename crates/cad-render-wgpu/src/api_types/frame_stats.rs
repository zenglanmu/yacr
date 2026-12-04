#![allow(unused_imports, unused_macros)]
use super::*;

pub struct FrameStats {
    /// Wall-clock milliseconds of this frame's CPU path on the render thread:
    /// scene plan/cache lookup, per-batch uniform writes, command encoding and
    /// `queue.submit`. It deliberately **excludes** the blocking device poll, so
    /// it does not fold GPU execution time into a CPU number.
    pub cpu_ms: f64,
    /// Real GPU milliseconds, present **only** when the measurement-only opt-in
    /// (ADR 0013 class 1) was explicitly enabled *and* the device granted the
    /// timestamp feature set. `None` is honest: no estimate is ever substituted,
    /// and the product configuration (measurement off) always reports `None`.
    /// The value comes from a timestamp-query bracket around this frame's GPU
    /// work; it is a **measurement** (the readback perturbs the frame) and never
    /// a product-configuration number.
    pub gpu_ms: Option<f64>,
    /// The explicit measurement state token for this frame
    /// ([`gpu_time::GpuTimeState`]): `enabled`, `disabled` or
    /// `unsupported(<FEATURE>)`. Report-only; the renderer never depends on it.
    pub gpu_time: gpu_time::GpuTimeState,
    /// Draw submissions this frame, derived from the plan's batch/run accounting
    /// (non-converted opaque batches + coalesced instanced runs + coalesced
    /// merged-mesh runs + transparent batches + drawn images + the renderer-owned
    /// transient cursor draw) rather than by intercepting every
    /// `draw`/`draw_indexed` call. It is a batch-collapse metric: a converted
    /// batch is represented by the coalesced runs it joins, and each run
    /// contributes one entry however many member batches it covers.
    pub draw_calls: u64,
    /// Renderer-owned transient cursor draws this frame (`0` or `1`; see ADR
    /// 0028). It is **only** folded into [`FrameStats::draw_calls`]: it is not a
    /// committed scene batch, so it is excluded from the opaque/legacy/instanced/
    /// mesh/transparent/image counters and from `vertices`/`triangles`.
    pub transient_draws: u64,
    /// Opaque batches drawn as a legacy per-batch draw this frame, i.e.
    /// `opaque_batches - converted_batches`. This is the `legacy_opaque` term of
    /// [`FrameStats::draw_calls`]: every other term of that sum is an explicit
    /// field (`arc_draws`, `instanced_draws`, `mesh_draws`) or `transparent`.
    /// The identity
    /// `legacy_opaque_draws + arc_draws + instanced_draws + mesh_draws +
    /// transparent_batches + image_batches + transient_draws == draw_calls` holds
    /// by construction (see `renderer_impl.rs`, the `draw_calls` expression).
    /// Diagnostics only; no behaviour depends on it.
    pub legacy_opaque_draws: u64,
    /// Number of `Queue::write_buffer` calls issued for this frame's uniforms.
    ///
    /// Every accepted batch (and every drawn image) writes its uniform
    /// into a shared, dynamically-offset slot buffer, so a frame issues **one
    /// write per uniform page** touched (a page holds
    /// `max_uniform_buffer_binding_size / slot_size` slots) instead of one per
    /// batch. Diagnostics only: it exists so a frame's per-call submission cost
    /// is measurable and not guessed.
    pub uniform_writes: u64,
    pub uploaded_bytes: u64,
    /// Base-page vertices submitted this frame (post-budget). The transient
    /// overlay is composited outside the page budget and is **not** included;
    /// see [`FrameStats::draw_calls`] for the whole presented frame.
    pub vertices: usize,
    /// Base-page triangles submitted this frame (post-budget). The transient
    /// overlay is not included.
    pub triangles: usize,
    /// Present when part of the scene was held back because the frame budget
    /// was crossed. The caller must surface this; batches are never silently
    /// dropped.
    ///
    /// The literal meaning is unchanged by adaptive pacing: "this frame's plan
    /// crossed the *active* page budget" (the scaled budget while
    /// [`FrameStats::pacing`] is `active`, the static ceiling otherwise). A
    /// frame that only crossed the scaled budget to make progress carries the
    /// category `pacing-floor`; the diagnostic code stays
    /// `render.frame_over_budget`.
    pub over_budget: Option<OverBudgetReason>,
    /// Adaptive page-budget scale this frame's plan **used** (1.0 when pacing is
    /// disabled or the renderer is not paging). See [`pacing`].
    pub budget_scale: f64,
    /// Adaptive page-budget target for `cpu_ms + wait_ms`, in milliseconds.
    pub budget_target_ms: f64,
    /// Cost EWMA (milliseconds) the scale was based on, i.e. the value **before**
    /// this frame's own sample was folded in. `0.0` before the first observation.
    pub budget_cost_ema_ms: f64,
    /// Active page-budget vertex limit this frame's plan used.
    pub budget_vertices: usize,
    /// Active page-budget triangle limit this frame's plan used.
    pub budget_triangles: usize,
    /// Pacing regime for this frame: `"active"`,
    /// `"disabled-no-completion-signal"` (wasm non-blocking poll: no measured
    /// completion, static budget) or `"at-ceiling"` (non-progressive frame
    /// planned against the un-paced ceiling).
    pub pacing: &'static str,
    /// Opaque batches submitted this frame (base page + transient overlay).
    pub opaque_batches: usize,
    /// Transparent batches (`0 < alpha < 1`) submitted after the opaque pass
    /// (base page + transient overlay).
    pub transparent_batches: usize,
    /// Batches skipped because `alpha <= 0` (base page + transient overlay).
    /// Reported, never silently drawn.
    pub invisible_batches: usize,
    /// Raster image quads submitted this frame, after opaque geometry.
    ///
    /// Full draw-order interleaving with geometry batches is **not**
    /// implemented; images are drawn last, in ascending `draw_order` among
    /// themselves (see [`Renderer::upload_images`]).
    pub image_batches: usize,
    /// Wipeout masks submitted this frame by the final mask pass.
    ///
    /// The mask pass runs after images with `depth_compare: Always`, no depth
    /// write and the clear colour (ADR 0022 C1). Masks do not interleave with
    /// geometry draw order in this slice.
    pub mask_draws: u64,
    /// Wipeout mask **boundary frames** drawn this frame (`WIPEOUTFRAME` 1/2).
    ///
    /// A framed mask issues one extra draw after its fill, inside the same
    /// `depth_compare: Always` pass, with the resolved frame colour and the
    /// shared anti-aliased line quads. `0` when no mask carries a frame
    /// (`WIPEOUTFRAME 0`).
    pub mask_frames: u64,
    /// Chunks (instance streams + merged mesh chunks + SDF conic streams) tested
    /// by this frame's view cull. `0` when the scene has no chunked geometry.
    /// Reporting only; `kept + culled == total`.
    pub cull_chunks_total: u64,
    /// Chunks kept (visible) by this frame's view cull. A culled chunk's runs are
    /// neither drawn nor charged to the page budget (see `cull.rs`).
    pub cull_chunks_kept: u64,
    /// Lineweights that were carried but **not drawn** this frame.
    ///
    /// Wide lines are not portable across wgpu backends (and the browser
    /// WebGl2/WebGPU line width is always 1 px), so the renderer never claims a
    /// lineweight it did not rasterize. Every submitted batch with a non-zero
    /// lineweight is reported here, with the code
    /// `render.lineweight_not_drawn`, so the gap is explicit rather than silent
    /// (see `docs/entity-style.md`).
    pub lineweight_not_drawn: Vec<LineweightNotDrawn>,
    /// Set when at least one lineweight was not drawn; a single structured
    /// reason aggregating the count, for callers that surface one diagnostic.
    pub lineweight_reason: Option<DiagnosticReason>,
    /// CPU milliseconds of the frame-plan block: draw-order cache build/scan,
    /// transparent re-sort, the accepted/opaque/transparent split and the
    /// lineweight scan. Part of [`FrameStats::cpu_ms`].
    pub plan_ms: f64,
    /// CPU milliseconds of the uniform path: matrix build, slot write into the
    /// staging arena and `flush` (`Queue::write_buffer`, one per page). Part of
    /// [`FrameStats::cpu_ms`].
    pub uniform_ms: f64,
    /// CPU milliseconds of command encoding: `begin_render_pass` and every
    /// batch/image `set_*` + draw call. Part of [`FrameStats::cpu_ms`].
    pub encode_ms: f64,
    /// CPU milliseconds of `Queue::submit` (excluding the blocking poll). Part
    /// of [`FrameStats::cpu_ms`].
    pub submit_ms: f64,
    /// Wall-clock milliseconds of the blocking device poll that classifies the
    /// submission. Deliberately **excluded** from [`FrameStats::cpu_ms`]; it
    /// measures the wait on the GPU, not the render thread's CPU work.
    pub wait_ms: f64,
    /// `RenderPass::set_pipeline` calls actually issued this frame (post-dedup).
    pub set_pipeline_calls: u64,
    /// `RenderPass::set_bind_group` calls actually issued this frame (post-dedup).
    pub set_bind_group_calls: u64,
    /// `RenderPass::set_vertex_buffer` calls actually issued this frame
    /// (post-dedup).
    pub set_vertex_buffer_calls: u64,
    /// `RenderPass::set_index_buffer` calls actually issued this frame
    /// (post-dedup).
    pub set_index_buffer_calls: u64,
    /// Uniform arena slots used this frame (accepted base geometry batches +
    /// drawn images + transient overlay batches).
    pub uniform_slots: usize,
    /// Times the progressive frame cursor was reset this frame because the
    /// camera/attachment key changed (0 for a non-progressive renderer).
    pub progressive_restarts: u64,
    /// Instanced line draw calls issued this frame (coalesced runs). Each one
    /// expands many segments of one [`InstanceRun`]-carrying stream.
    pub instanced_draws: u64,
    /// Batches this frame drew through the instanced line path (the sum of all
    /// coalesced runs' member batches). `0` when nothing converted.
    pub instanced_batches: usize,
    /// Resident instanced line streams. Uploaded once per scene change; a pan or
    /// zoom never changes it.
    pub instance_streams: usize,
    /// Merged mesh draw calls issued this frame (coalesced runs). Each one draws
    /// the triangle range of many flat-merged mesh batches as a single draw.
    pub mesh_draws: u64,
    /// Batches this frame drew through the merged mesh path (the sum of all
    /// coalesced runs' member batches). `0` when nothing converted.
    pub merged_mesh_batches: usize,
    /// Resident merged mesh chunks. Uploaded once per scene change; a pan or zoom
    /// never changes it.
    pub mesh_chunks: usize,
    /// SDF conic draw calls issued this frame (coalesced runs).
    pub arc_draws: u64,
    /// Batches this frame drew through the SDF conic path.
    pub arc_batches: usize,
    /// Resident SDF conic streams. Uploaded once per scene change; a pan or zoom
    /// never changes it.
    pub arc_streams: usize,
    /// SDF conic instances resident this frame (summed across streams).
    pub arc_instances: u64,
    /// The draw tier this frame used (see [`RenderTier`]). Chosen once per
    /// device; an accelerated device reports [`RenderTier::Accelerated`] even on
    /// a frame that falls back to the universal per-run organization (for
    /// example a paginated/over-budget frame — see [`FrameStats::accelerated`]).
    pub tier: RenderTier,
    /// Whether this frame's opaque pass actually used the accelerated per-class
    /// draw organization. `false` on a [`RenderTier::Accelerated`] device when
    /// the frame could not (no converted geometry, or a page that did not accept
    /// every converted batch).
    pub accelerated: bool,
    /// Draw calls issued by the accelerated per-class path this frame (opaque
    /// line class + merged-mesh classes). `0` when the universal path was used.
    pub accelerated_draws: u64,
    /// Trailing unpaired vertices dropped from `Lines`/`MeshEdges` batches whose
    /// vertex count is odd. A `LineList` cannot pair them and both the legacy and
    /// the converted path drop the same trailing vertex; this counts the drop so
    /// it is reported rather than silent (see `docs/render-order.md`).
    pub line_odd_vertex_skips: u64,
    /// Resident render line segments the batches own this frame (stored edges
    /// plus derived mesh boundary/overlay lines), before the screen-space edge
    /// LOD. ADR-0114 P2.
    pub edge_segments_total: u64,
    /// Segments skipped by the screen-space edge LOD this frame.
    pub edge_segments_skipped: u64,
    /// Estimated screen length of the skipped segments, in pixels.
    pub edge_pixels_skipped: u64,
    /// Observable state of the accelerated pulled organisation at this frame
    /// (see [`PulledState`]). `Active` never appears while the pulled path was
    /// skipped: a skip is reported with its reason and byte numbers.
    pub pulled_state: PulledState,
}
/// One batch whose lineweight was carried but not rasterized.
#[derive(Debug, Clone, PartialEq)]
pub struct LineweightNotDrawn {
    /// The requested lineweight in millimetres.
    pub millimeters: f32,
}
/// A structured over-budget reason, mirroring [`geometry::OverBudget`] with a
/// stable diagnostic code attached.
#[derive(Debug, Clone)]
pub struct OverBudgetReason {
    pub report: OverBudget,
    pub reason: DiagnosticReason,
}
impl OverBudgetReason {
    pub fn diagnostic(&self) -> &DiagnosticReason {
        &self.reason
    }
}
/// One fragment-level result of [`Renderer::pick_at`].
///
/// The id pass writes one 32-bit **pick key** per fragment (see [`PickTable`]).
/// `entity_key` is that raw value; the remaining fields are its CPU-side
/// resolution, which preserves the full `u128` `EntityId` and reports — never
/// guesses — anything it cannot resolve exactly.
#[derive(Debug, Clone, PartialEq)]
pub struct PickHit {
    /// The raw key the id pass wrote for the picked fragment. `0` is the cleared
    /// background and never reaches a `PickHit`.
    pub entity_key: u32,
    /// The exact identity when the key names exactly one source. `None` when the
    /// hit is ambiguous or the batch carries no source (see `reason`).
    pub source: Option<SelectionRef>,
    /// Every entity that can own a fragment of this key, in the owning batch's
    /// order. One element for an exact hit; several when the batch concatenated
    /// sources whose geometry is indistinguishable after representation.
    pub candidates: Vec<SelectionRef>,
    /// A mesh-face sub-element when the id pass could resolve one.
    ///
    /// Always `None` in this slice: wgpu exposes no primitive index to the
    /// fragment stage, so a face cannot be derived from the id pass. Sub-element
    /// picking therefore stays on CPU refinement (`cad_spatial`), and this field
    /// is not faked to look precise.
    pub sub_element: Option<SubElementId>,
    /// Machine key describing how the key resolved (never translated prose).
    ///
    /// It is set for a non-exact resolution (`source == None`, e.g.
    /// `pick-multi-source-batch`) **and** for an exact hit the id pass cannot
    /// refine to a sub-element (`pick-sub-element-requires-cpu-refinement`), so
    /// a `Some(reason)` does **not** by itself mean the hit is ambiguous.
    /// [`PickHit::is_ambiguous`] is the real predicate for "more than one
    /// possible entity".
    pub reason: Option<&'static str>,
    /// `true` when one of this key's sources shares its low-32 `EntityId` with a
    /// different full identity elsewhere in the resident scene: the `u128`
    /// truncation collision that a 32-bit-only consumer could not see.
    pub key_collision: bool,
}
impl PickHit {
    /// Whether the key resolved to more than one possible entity.
    pub fn is_ambiguous(&self) -> bool {
        self.source.is_none()
    }
}
/// One detected `EntityId` truncation collision: two or more *distinct* full
/// identities whose low 32 bits agree.
#[derive(Debug, Clone, PartialEq)]
pub struct PickCollision {
    /// The shared low-32 value (`EntityId.0 as u32`).
    pub truncated_key: u32,
    /// The distinct identities that share it, in first-seen order.
    pub identities: Vec<SelectionRef>,
}
/// Result of [`Renderer::set_entity_flags`].
///
/// `matched` is the number of distinct pick keys the update wrote bits to.
/// `unmatched` names the requested refs that resolved to **no** resident
/// whole-entity pick key — for example an entity the base build excluded (a
/// hidden/frozen layer). The caller must surface these as a diagnostic rather
/// than treat the update as a silent success (iron rule #2: an unsupported
/// capability is modelled explicitly, never turned into an empty success).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntityFlagReport {
    /// Distinct pick keys that carry a flag after the update.
    pub matched: usize,
    /// Requested refs that matched no resident whole-entity key.
    pub unmatched: Vec<SelectionRef>,
}
/// The color-attachment format of the id target.
///
/// `R32Uint` is the primary choice: the WebGPU spec guarantees it as a render
/// attachment (`R32Uint.guaranteed_format_features`), and wgpu's GL backend
/// likewise advertises `COLOR_ATTACHMENT` for it, so one 32-bit integer channel
/// carries a whole key with no packing. `PackedRgba8` is the fallback for a
/// device whose adapter does not report `R32Uint` renderable: the key is split
/// into four `unorm8` channels, which every tier can render to. The active
/// choice is decided at init from the device and reported by
/// [`Renderer::id_target_format`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdTargetFormat {
    /// One `u32` channel (`TextureFormat::R32Uint`).
    R32Uint,
    /// Four `unorm8` channels (`TextureFormat::Rgba8Unorm`), low byte in `r`.
    PackedRgba8,
}
impl IdTargetFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            IdTargetFormat::R32Uint => "r32uint",
            IdTargetFormat::PackedRgba8 => "packed-rgba8",
        }
    }

    /// The wgpu texture format this choice renders into.
    pub fn texture_format(self) -> wgpu::TextureFormat {
        match self {
            IdTargetFormat::R32Uint => wgpu::TextureFormat::R32Uint,
            IdTargetFormat::PackedRgba8 => wgpu::TextureFormat::Rgba8Unorm,
        }
    }

    /// Bytes per texel in the readback buffer.
    pub fn bytes_per_texel(self) -> u32 {
        4
    }
}
/// A renderer failure that the caller can distinguish from a bad frame.
///
/// Audit F12: a device loss must not be confused with a per-frame validation
/// error, and the renderer must not silently recreate state while batches are
/// lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// The GPU device was lost (driver reset, `destroy`, backend failure). All
    /// derived GPU resources are gone; the host must supply a new device and the
    /// scene must be re-uploaded via [`Renderer::upload`].
    DeviceLost(String),
    /// A per-frame validation/back-end error that is *not* a device loss. The
    /// device and its batches are intact; the frame was rejected.
    Frame(String),
    /// The renderer was used before a device was initialized, or a required
    /// derived resource is missing. Not a device loss.
    NotInitialized(String),
    /// An allocation was refused **for memory**, and the refusal is explicit: the
    /// renderer's own application budget ([`GpuMemoryRefusalOrigin::ApplicationBudget`])
    /// or the device reporting out-of-memory
    /// ([`GpuMemoryRefusalOrigin::DeviceOutOfMemory`]).
    ///
    /// This is deliberately a separate variant, not [`RenderError::Frame`]: a
    /// budget refusal means the caller asked for more than the configured cap lets
    /// the renderer hold, and retrying the same upload cannot help; a device OOM
    /// means this device could not satisfy the request at all. In both cases the
    /// resident scene is intact and still renders, so the host must keep its
    /// pixels rather than tearing the device down (unlike
    /// [`RenderError::DeviceLost`]).
    GpuMemory(GpuMemoryRefusal),
}
impl RenderError {
    /// Whether the caller should tear down and rebuild GPU state.
    pub fn is_device_loss(&self) -> bool {
        matches!(self, RenderError::DeviceLost(_))
    }

    pub fn message(&self) -> &str {
        match self {
            RenderError::DeviceLost(m) | RenderError::Frame(m) | RenderError::NotInitialized(m) => {
                m
            }
            RenderError::GpuMemory(refusal) => refusal.message(),
        }
    }

    /// Whether this failure is an explicit GPU-memory refusal, and which kind.
    ///
    /// `None` for every other variant; the structured facts (category, used,
    /// requested, cap) live on the returned [`GpuMemoryRefusal`].
    pub fn gpu_memory_refusal(&self) -> Option<&GpuMemoryRefusal> {
        match self {
            RenderError::GpuMemory(refusal) => Some(refusal),
            RenderError::DeviceLost(_) | RenderError::Frame(_) | RenderError::NotInitialized(_) => {
                None
            }
        }
    }

    /// Whether the renderer's own application budget (not the device) refused the
    /// request. `false` for a device OOM and for every non-memory variant.
    pub fn is_gpu_budget_refusal(&self) -> bool {
        matches!(self, RenderError::GpuMemory(refusal) if refusal.is_budget_refusal())
    }
}
