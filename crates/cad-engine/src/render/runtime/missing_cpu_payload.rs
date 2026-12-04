#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable internal token for "the CPU base payload was released after the GPU
/// commit, so this publication needs a forced full rebuild".
///
/// It never reaches a user: [`RenderSessionHandle::apply_ready_updates`] catches
/// it, rebuilds the base from the live inputs and retries once. The token exists
/// so the retry cannot be confused with a genuine invariant failure.
pub(crate) const MISSING_CPU_PAYLOAD: &str = "render.base_payload_released";
/// The physical size of the CAD render target for a logical (CSS) content size
/// and window scale factor, in device pixels.
///
/// This is the **single authority** for the CAD content size. The render session
/// allocates its texture at this size, and a native host must size its CAD child
/// surface with the same number (the host reaches this function through
/// `cad_ui_core::layout::physical_content_size`, which delegates here). The
/// presenter refuses to blit a texture whose size disagrees with the surface, so
/// an independently rounded *size* is a total present failure rather than a
/// cosmetic one; only the offset may be rounded separately.
///
/// Each axis is clamped to at least 1 px so a sub-pixel logical size still yields
/// a valid texture (callers validate that the inputs are finite and positive).
pub fn render_target_size(logical: [f64; 2], scale: f64) -> (u32, u32) {
    (
        (logical[0] * scale).round().max(1.0) as u32,
        (logical[1] * scale).round().max(1.0) as u32,
    )
}
/// Observation of one **actual** renderer invocation (`Renderer::render`/
/// `render_3d`). Produced only when the engine really invoked the renderer this
/// frame; a retained/reused frame or a gate `Ok(None)` never produces one, so a
/// host can never replay stale stats. Delivered at most once per render.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderStatsObservation {
    /// Monotonic engine render sequence (one per actual renderer invocation).
    pub render_seq: u64,
    /// Device epoch this frame rendered on.
    pub device_epoch: u64,
    /// View revision tagged on this frame.
    pub view_revision: u64,
    /// Scene revision committed at render time.
    pub applied_revision: Option<u64>,
    /// Base publication revision committed at render time.
    pub applied_base: Option<u64>,
    /// Upload bookkeeping counters at render time.
    pub uploads_started: u64,
    pub upload_revision_resets: u64,
    pub ready_none_clears: u64,
    /// CPU milliseconds of the renderer's CPU path (excludes the blocking poll).
    pub cpu_ms: f64,
    /// GPU milliseconds if the backend reported them; `None` is honest (no
    /// invented GPU timestamp). Present only under the measurement-only opt-in
    /// (ADR 0013 class 1); the product configuration always reports `None`.
    pub gpu_ms: Option<f64>,
    /// The measurement-state token for this frame
    /// (`enabled`/`disabled`/`unsupported(<FEATURE>)`), passed through from the
    /// renderer so the host can label the numbers. Report-only.
    pub gpu_time: cad_render_wgpu::gpu_time::GpuTimeState,
    pub plan_ms: f64,
    pub uniform_ms: f64,
    pub encode_ms: f64,
    pub submit_ms: f64,
    /// Blocking device-poll wait (excluded from `cpu_ms`).
    pub wait_ms: f64,
    pub draw_calls: u64,
    pub vertices: usize,
    pub triangles: usize,
    pub instanced_draws: u64,
    pub mesh_draws: u64,
    /// Opaque batches drawn as a legacy per-batch draw (the `legacy_opaque` term
    /// of `draw_calls`; diagnostics only).
    pub legacy_opaque_draws: u64,
    /// Coalesced SDF conic draws (the `arc_draws` term of `draw_calls`).
    pub arc_draws: u64,
    /// Transparent batches drawn (the `transparent_batches` term of `draw_calls`).
    pub transparent_batches: usize,
    /// Raster image quads drawn (the `image_batches` term of `draw_calls`).
    pub image_batches: usize,
    /// Chunks (instance streams + merged mesh chunks + SDF conic streams) tested
    /// by this frame's chunk-level view cull. `0` when the scene has no chunked
    /// geometry. Reporting only; `kept + culled == total`.
    pub cull_chunks_total: u64,
    /// Chunks kept (visible) by this frame's view cull.
    pub cull_chunks_kept: u64,
    /// Whether this frame's opaque pass used the accelerated per-class draw
    /// organization (see `cad_render_wgpu::FrameStats::accelerated`). Required to
    /// interpret `instanced_draws`/`mesh_draws`: on the accelerated tier they are
    /// per-pulled-segment draws, on the universal tier per-coalesced-run draws.
    pub accelerated: bool,
    /// Observable state of the accelerated pulled organisation at this frame
    /// (`cad_render_wgpu::PulledState`): `Active`, or the explicit reason the
    /// organisation was skipped (insufficient VRAM with its byte numbers,
    /// captured OOM, an unsegmentable class, nothing converted, unavailable).
    /// A skip is never reported as a success.
    pub pulled_state: cad_render_wgpu::PulledState,
    /// Resident instance streams (one per chunk) backing `instanced_draws`.
    /// Comparing this with `instanced_draws` yields draws-per-stream, which is what
    /// decides whether a chunk-level skip can remove whole draws.
    pub instance_streams: usize,
    /// Batches that contributed coalesced instanced runs this frame.
    pub instanced_batches: usize,
    /// Stable lowercase render tier (`"universal"`/`"accelerated"`).
    pub tier: &'static str,
    /// Whether part of the scene was held back by the frame budget.
    pub over_budget: bool,
    /// Adaptive page-budget scale this frame's plan used (1.0 when pacing is
    /// disabled or the renderer is not paging).
    pub budget_scale: f64,
    /// Adaptive page-budget target (`cpu_ms + wait_ms`) in milliseconds.
    pub budget_target_ms: f64,
    /// Cost EWMA (ms) the scale was based on, before this frame's own sample.
    pub budget_cost_ema_ms: f64,
    /// Active page-budget vertex limit this frame's plan used.
    pub budget_vertices: usize,
    /// Active page-budget triangle limit this frame's plan used.
    pub budget_triangles: usize,
    /// Pacing regime: `"active"`, `"disabled-no-completion-signal"` (no measured
    /// completion signal; static budget) or `"at-ceiling"` (non-progressive).
    pub pacing: &'static str,
    /// Progressive cursor / total (existing `frame_progress`), if progressive.
    pub progressive_cursor: Option<usize>,
    pub progressive_total: Option<usize>,
    /// Whether the progressive frame completed this render.
    pub progressive_complete: bool,
}
/// Stage timings of one bounded upload work unit (diagnostics only).
///
/// Produced only when `apply_ready_updates` actually staged or committed an
/// upload; a no-op/flags-only call produces none. Delivered at most once.
#[derive(Clone, Debug, PartialEq)]
pub struct UploadTimingObservation {
    /// Monotonic upload-timing sequence.
    pub seq: u64,
    /// Scene revision this upload belongs to.
    pub scene_revision: u64,
    /// Whether this upload replaces the base (vs an overlay-suffix re-upload).
    pub base_changed: bool,
    /// Whether the upload committed (false = chunked staging only this call).
    pub committed: bool,
    /// 0 = base group, 1 = overlay group, 2 = committed.
    pub group: usize,
    /// Batches staged (staging) or staged+committed (commit).
    pub batches: usize,
    /// `prepare_upload_batches` wall time in this call.
    pub prepare_us: u64,
    /// `PreparedUpload::append` wall time in this call.
    pub append_us: u64,
    /// `commit_upload` wall time in this call (0 when not committed).
    pub commit_us: u64,
    /// Whole `apply_ready_updates` work-unit wall time.
    pub total_us: u64,
    /// Renderer-side `commit_upload` substage timings, when it committed.
    pub commit: Option<cad_render_wgpu::CommitTiming>,
}
pub(crate) struct PendingUpload {
    pub(crate) scene: PreparedScene,
    pub(crate) group: usize,
    pub(crate) offset: usize,
    pub(crate) prepared: Option<cad_render_wgpu::PreparedUpload>,
    pub(crate) base_changed: bool,
    /// Admitted append: skip this many already-resident base batches, stage only
    /// the appended base suffix, and keep the resident prefix at commit.
    pub(crate) append: bool,
    /// Index of the first staged base batch inside the resident base stream.
    pub(crate) base_offset: usize,
}
/// Read-only snapshot of an in-flight chunked upload (diagnostics only).
///
/// `offset` is the number of batches already staged in the current group;
/// `group` 0 is the base prefix and group 1 the overlay suffix. A host samples
/// this over time to tell a monotonic (progressing) upload from a reset/stalled
/// one, without touching the renderer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadDiagnostics {
    /// Scene revision being uploaded.
    pub scene_revision: u64,
    /// 0 = base prefix, 1 = overlay suffix.
    pub group: usize,
    /// Batches staged so far in the current group.
    pub offset: usize,
    /// Whether this upload replaces the base (vs an overlay-suffix re-upload).
    pub base_changed: bool,
}
/// Read-only runtime bookkeeping for the waiting/upload diagnosis.
///
/// Pure projected state: reading it never advances an upload, a revision or the
/// view, and never forces engine work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeDiagnostics {
    /// `"detached"` / `"ready"` / `"lost"` / `"failed"`.
    pub lifecycle: &'static str,
    /// Scene revision the GPU last committed (`applied_revision`).
    pub applied_revision: Option<u64>,
    /// Base publication revision the GPU last committed.
    pub applied_base: Option<u64>,
    /// Resident base batch prefix length.
    pub resident_base_batches: usize,
    /// Whether a chunked upload is currently in flight.
    pub uploading: bool,
    /// The in-flight upload, if any.
    pub upload: Option<UploadDiagnostics>,
    /// Cumulative overlay-suffix commits.
    pub overlay_suffix_commits: u64,
    /// Cumulative in-place batch overwrites applied to the resident renderer
    /// (single-entity display updates that rewrote existing GPU buffers).
    pub batch_overwrites: u64,
    /// Cumulative publications whose in-place overwrites could not be applied and
    /// therefore re-staged the whole base (a named refusal, an unavailable
    /// resident scene, or an in-flight upload).
    pub batch_overwrite_fallbacks: u64,
    /// Cumulative pulled-prefix **reuses** (the accelerator retained the base
    /// pulled segments for a suffix commit), `0` when no renderer is attached.
    pub pulled_prefix_reuses: u64,
    /// Cumulative pulled-prefix **rebuilds** (a full pulled rebuild that
    /// (re)established a checkpoint), `0` when no renderer is attached.
    pub pulled_prefix_rebuilds: u64,
    /// Cumulative run-free suffix commits that **skipped** the pulled rebuild
    /// entirely (the retained pulled organisation was still valid), `0` when no
    /// renderer is attached.
    pub pulled_suffix_skips: u64,
    /// Cumulative commits that skipped the stream/mesh/arc GC scan because the
    /// commit was a run-free suffix, `0` when no renderer is attached.
    pub gc_skipped_commits: u64,
    /// Cumulative camera/attachment-only progressive restarts that reused the
    /// retained base order/page index, `0` when no renderer is attached.
    pub progressive_order_reuses: u64,
    /// Cumulative progressive restarts that rebuilt the base order/page index,
    /// `0` when no renderer is attached.
    pub progressive_order_rebuilds: u64,
    /// Cumulative base-only draw-order cache / batch-facts rebuilds, `0` when no
    /// renderer is attached. A run-free suffix commit keeps the base plan, so this
    /// does not move for it.
    pub draw_plan_rebuilds: u64,
    /// Whether navigation-time text hiding is active on the attached renderer
    /// (`false` when no renderer is attached).
    pub navigation_lod: bool,
    /// Progressive cursor / total read from the renderer's live plan, or `None`
    /// when it is not paging. A status reader sees the state between frames; it
    /// never consumes the actual-render observation.
    pub progressive_cursor: Option<usize>,
    pub progressive_total: Option<usize>,
    /// Whether the progressive walk has pages left **right now**.
    pub progressive_pending: bool,
    /// Whether the next render is still owed for an invalidated frame (input,
    /// camera or overlay change). Keeps a status `complete` from claiming a
    /// newer view while its first page is only queued.
    pub frame_dirty: bool,
    /// Cumulative frames the renderer actually produced (`frames_rendered`).
    pub frames_rendered: u64,
    /// Cumulative CPU base payload releases after a committed GPU upload.
    pub cpu_payload_releases: u64,
    /// Approximate CPU bytes released by those payload releases.
    pub cpu_payload_bytes_released: u64,
    /// Uploads started from scratch (no prior pending upload).
    pub uploads_started: u64,
    /// Pending uploads **reset** because the ready scene revision changed.
    pub upload_revision_resets: u64,
    /// Pending uploads **cleared** because `apply_ready_updates` saw no ready scene.
    pub ready_none_clears: u64,
    /// Most recent reset reason: `"revision_replace"` / `"ready_none"` / `None`.
    pub last_upload_reset: Option<&'static str>,
    /// Last real failure/diagnostic string (never a converted success).
    pub diagnostic: Option<String>,
    /// Sticky one-time warning for a skipped accelerated pulled copy
    /// (`gpu.pulled.insufficient-vram: required=… available=…`), `None` when the
    /// pulled organisation is active or not applicable. Never a replacement for
    /// [`Self::diagnostic`]: a real failure always wins.
    pub gpu_warning: Option<String>,
}
/// What `apply_ready_updates` should do with the pending upload for a ready scene.
///
/// Pure so the reset/clear counters are contract-tested without a GPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UploadDecision {
    /// No ready scene: clear any pending upload (`ready_none`).
    ClearPending,
    /// Start a fresh upload.
    Start,
    /// The pending upload is for a different scene revision: reset it.
    ResetRevision,
    /// The pending upload continues for the same revision.
    Continue,
}
/// How a base change is uploaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BaseUploadPlan {
    /// Replace the whole resident scene (conservative fallback).
    Full,
    /// Keep `keep_prefix` already-resident base batches and stage only the
    /// appended base suffix. The base revision still changes (it is not an
    /// overlay-only suffix commit).
    Append { keep_prefix: usize },
}
impl BaseUploadPlan {
    pub(crate) fn keep_prefix(self) -> usize {
        match self {
            Self::Full => 0,
            Self::Append { keep_prefix } => keep_prefix,
        }
    }
    pub(crate) fn is_append(self) -> bool {
        matches!(self, Self::Append { .. })
    }
}
/// Admit an append only against the **exact** resident CPU base.
///
/// Pure so every guard is contract-tested without a GPU. `None` means the
/// caller must fall back to a full replacement, which is always safe:
/// - the device must be ready and a different base revision is pending;
/// - the scene must carry a [`BaseAppend`];
/// - its `predecessor` must be the exact resident scene the GPU last committed
///   (retained, so pointer equality cannot alias a freed allocation);
/// - the resident base batch count must equal `keep_batches`, and at least one
///   new base batch must exist (an equal-length "append" would be classified by
///   the renderer as an overlay-only suffix, not a base change);
/// - the new base must contain the kept prefix.
pub(crate) fn admit_base_append(
    device_ready: bool,
    applied_base: Option<u64>,
    ready_base: u64,
    applied_base_scene: Option<&ResidentScene>,
    append: Option<&BaseAppend>,
    resident_base_batches: usize,
    new_base_batches: usize,
) -> Option<BaseUploadPlan> {
    if !device_ready || applied_base.is_none() || applied_base == Some(ready_base) {
        return None;
    }
    let append = append?;
    let applied_scene = applied_base_scene?;
    if !applied_scene.same_as(&append.predecessor) {
        return None;
    }
    if resident_base_batches != append.keep_batches || append.keep_batches >= new_base_batches {
        return None;
    }
    Some(BaseUploadPlan::Append {
        keep_prefix: append.keep_batches,
    })
}
/// How a publication's in-place batch overwrites are handled.
///
/// Pure so every branch is contract-tested without a GPU. The in-place path is
/// only available when the renderer already holds this exact base revision, no
/// upload is in flight, and the publication itself does not change the base —
/// otherwise the published CPU base must be re-staged in full (always correct;
/// it only costs the rebuild and renumbers pick keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OverwriteAdmission {
    /// The publication carries no overwrites.
    NotApplicable,
    /// Apply them to the resident renderer, then continue the normal path.
    Apply,
    /// Re-stage the whole base from the published CPU base. The CPU base already
    /// holds the moved geometry, so the new scene is drawn; the old geometry is
    /// never silently kept.
    FullRestage,
}
pub(crate) fn overwrite_admission(
    has_overwrites: bool,
    base_changed: bool,
    pending_upload: bool,
    applied_revision: Option<u64>,
) -> OverwriteAdmission {
    if !has_overwrites {
        return OverwriteAdmission::NotApplicable;
    }
    if base_changed || pending_upload || applied_revision.is_none() {
        OverwriteAdmission::FullRestage
    } else {
        OverwriteAdmission::Apply
    }
}
pub(crate) fn upload_decision(
    ready_present: bool,
    pending_revision: Option<u64>,
    ready_revision: u64,
) -> UploadDecision {
    if !ready_present {
        return UploadDecision::ClearPending;
    }
    match pending_revision {
        None => UploadDecision::Start,
        Some(revision) if revision == ready_revision => UploadDecision::Continue,
        Some(_) => UploadDecision::ResetRevision,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderLifecycle {
    Detached,
    Ready { device_epoch: u64 },
    Lost { reason: String },
    Failed { reason: String },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameBinding {
    pub device_epoch: u64,
    pub texture_revision: u64,
    pub size: (u32, u32),
}
