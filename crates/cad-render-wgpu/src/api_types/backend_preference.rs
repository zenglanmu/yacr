#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendPreference {
    Auto,
    WebGpu,
    WebGl2,
}
/// Adapter preference within the active backend, for native/headless use.
///
/// This is an explicit *preference*, never a guarantee: a machine without a
/// discrete (or integrated) adapter falls back to the default adapter order.
/// On hybrid machines (iGPU + discrete) the default `Auto` prefers the discrete
/// GPU, so `nvidia-smi` shows the process without any flag. Strings are stable
/// for CLI/UI/diagnostics: `auto`, `high`, `low`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GpuSelection {
    /// Prefer a discrete GPU (`device_type == discrete_gpu`); fall back to the
    /// first adapter of the highest-priority backend when none exists. This is
    /// the dual-GPU default: discrete-first.
    #[default]
    Auto,
    /// Same discrete-first preference as `Auto`, kept as an explicit spelling.
    HighPerformance,
    /// Prefer an integrated GPU (`device_type == integrated_gpu`); fall back to
    /// the first adapter of the highest-priority backend when none exists.
    LowPower,
}
impl GpuSelection {
    /// Stable lowercase name for CLI/UI/diagnostics.
    pub fn as_str(self) -> &'static str {
        match self {
            GpuSelection::Auto => "auto",
            GpuSelection::HighPerformance => "high",
            GpuSelection::LowPower => "low",
        }
    }
    /// Parse the stable CLI/UI name; unknown values are `None`.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "auto" => Some(GpuSelection::Auto),
            "high" => Some(GpuSelection::HighPerformance),
            "low" => Some(GpuSelection::LowPower),
            _ => None,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveBackend {
    WebGpu,
    WebGl2,
    Native,
}
impl ActiveBackend {
    /// Stable lowercase name for UI/CLI/diagnostics.
    pub fn as_str(self) -> &'static str {
        match self {
            ActiveBackend::WebGpu => "webgpu",
            ActiveBackend::WebGl2 => "webgl2",
            ActiveBackend::Native => "native",
        }
    }
}
/// Which draw organization the renderer is using for the converted opaque
/// classes.
///
/// Chosen **once per device** in [`Renderer::initialize_with_device`] from the
/// device's own backend/limits, never by requesting a feature from a
/// host-provided device. The live tier is reported by [`Renderer::render_tier`]
/// and on every [`FrameStats::tier`], so a downgrade is labelled rather than
/// silent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderTier {
    /// Per-run draws: the WebGL2-safe path. Opaque lines/meshes coalesce into
    /// instanced/merged runs bounded by the per-chunk stream count, each drawn
    /// with its own per-stream uniform.
    Universal,
    /// One draw per converted class per pass: primitives are pulled from
    /// read-only vertex-stage storage buffers (see `shaders/*_pulled.wgsl`).
    /// Requires storage buffers in the vertex stage (absent on WebGL2).
    Accelerated,
}
impl RenderTier {
    /// Stable lowercase name for UI/CLI/diagnostics.
    pub fn as_str(self) -> &'static str {
        match self {
            RenderTier::Universal => "universal",
            RenderTier::Accelerated => "accelerated",
        }
    }
}
/// Observable state of the accelerated whole-scene **pulled** organisation (the
/// one-draw-per-class vertex-pulling path).
///
/// It is a *decision* record, not a performance metric: it exists so a skipped
/// accelerated organisation is never reported as success (AGENTS.md iron rule
/// #2). Every variant other than [`PulledState::Active`] means the covered
/// classes are drawn by the universal per-run path instead — which produces the
/// same pixels, so an over-conservative skip costs speed, never correctness.
///
/// The state is decided in `Renderer::rebuild_pulled` (per commit) and is
/// surfaced on every [`FrameStats`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PulledState {
    /// Every resident converted class is built as pulled vertex-stage storage
    /// (whole-scene line segments and/or merged-mesh segments).
    Active,
    /// The rebuild was **skipped before allocating**: the exact bytes the pulled
    /// organisation needs do not fit the budget available to it. The available
    /// budget is the application ledger's limit minus the bytes already resident
    /// (net of the pulled copy being replaced), and never more than the device
    /// ceiling derived from its own limits (see `Renderer::pulled_budget_bytes`).
    /// `required_bytes > budget_bytes` is the refusal reason; the universal per-run
    /// path is used instead and pixels are unchanged.
    SkippedInsufficientVram {
        /// Exact bytes one rebuilt pulled organisation would allocate (line +
        /// mesh storage payloads and both chunk tables; see
        /// `pulled_payload_bytes`).
        required_bytes: u64,
        /// The **available** budget for the pulled copy (`limit - resident`), not
        /// the raw cap the requirement was compared against.
        budget_bytes: u64,
    },
    /// The rebuild was skipped because an out-of-memory error was **captured**
    /// from the device while allocating the pulled buffers (fragmentation the
    /// pre-flight estimate cannot see). Any partially built pulled state was
    /// discarded and the universal per-run path was rebuilt.
    SkippedOutOfMemory {
        /// The pre-flight requirement that was under budget (i.e. the estimate
        /// the capture disproved).
        required_bytes: u64,
        /// The budget the estimate was checked against.
        budget_bytes: u64,
        /// The captured wgpu error text (whitespace-normalized).
        message: String,
    },
    /// The rebuild was skipped because the device reported an error while a
    /// pulled resource was being allocated that is **not** provably an
    /// out-of-memory condition.
    ///
    /// This is not a catch-all for convenience: on wgpu 30.0.1 a `create_buffer`
    /// the driver cannot satisfy hands back an *invalid* handle, and the failure
    /// is reported as a **validation** error on the next use of that handle
    /// (`Buffer with '…' label is invalid`). Reporting that as
    /// [`PulledState::SkippedOutOfMemory`] would claim evidence of VRAM
    /// exhaustion the device never gave, so it is its own verdict. Any partially
    /// built pulled state was discarded and the universal per-run path was
    /// rebuilt; pixels are unchanged.
    SkippedAllocationFailed {
        /// The pre-flight requirement the failed attempt was trying to allocate
        /// (the pulled payload estimate), so a caller can compare it with the
        /// budget exactly as it would for the other skip verdicts.
        required_bytes: u64,
        /// The budget the estimate was checked against.
        budget_bytes: u64,
        /// The captured wgpu error text (whitespace-normalized), plus a note when
        /// the universal fallback itself could not be reallocated.
        message: String,
    },
    /// A class could not be built because it cannot be segmented below the
    /// device's storage-binding limit: a single resident stream/chunk (or the
    /// chunk table) is larger than one binding, and a run is never split across
    /// two buffers.
    SkippedUnsegmentable {
        /// Bytes of the largest single allocation the class would need.
        largest_class_bytes: u64,
        /// The storage-binding limit it must fit in.
        binding_limit_bytes: u64,
    },
    /// Nothing to pull: no converted line/mesh class is resident.
    SkippedNoConvertedGeometry,
    /// The pulled organisation does not apply to this renderer: the live tier is
    /// [`RenderTier::Universal`] (WebGL2 / no vertex-stage storage buffers), or
    /// the device and its derived pulled resources are absent.
    Unavailable,
}
impl PulledState {
    /// Stable machine code for CLI/UI/diagnostics.
    pub fn as_str(&self) -> &'static str {
        match self {
            PulledState::Active => "active",
            PulledState::SkippedInsufficientVram { .. } => "skipped-insufficient-vram",
            PulledState::SkippedOutOfMemory { .. } => "skipped-out-of-memory",
            PulledState::SkippedAllocationFailed { .. } => "skipped-allocation-failed",
            PulledState::SkippedUnsegmentable { .. } => "skipped-unsegmentable",
            PulledState::SkippedNoConvertedGeometry => "skipped-no-converted-geometry",
            PulledState::Unavailable => "unavailable",
        }
    }

    /// Whether this state permits the accelerated per-class draw organisation.
    ///
    /// A frame may legitimately report `accelerated == false` while the state is
    /// [`PulledState::Active`] (a paginated/over-budget page that did not accept
    /// every converted batch), but the converse is impossible: a skipped state
    /// must never be drawn through the pulled path.
    pub fn allows_accelerated(&self) -> bool {
        matches!(self, PulledState::Active)
    }
}
impl std::fmt::Display for PulledState {
    /// Single-line token for probe logs: `name` plus its numbers, no whitespace.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PulledState::Active => write!(f, "active"),
            PulledState::SkippedInsufficientVram {
                required_bytes,
                budget_bytes,
            } => write!(
                f,
                "skipped-insufficient-vram(required_bytes={required_bytes},budget_bytes={budget_bytes})"
            ),
            PulledState::SkippedOutOfMemory {
                required_bytes,
                budget_bytes,
                message,
            } => write!(
                f,
                "skipped-out-of-memory(required_bytes={required_bytes},budget_bytes={budget_bytes},message={})",
                message.split_whitespace().collect::<Vec<_>>().join("_")
            ),
            PulledState::SkippedAllocationFailed {
                required_bytes,
                budget_bytes,
                message,
            } => write!(
                f,
                "skipped-allocation-failed(required_bytes={required_bytes},budget_bytes={budget_bytes},message={})",
                message.split_whitespace().collect::<Vec<_>>().join("_")
            ),
            PulledState::SkippedUnsegmentable {
                largest_class_bytes,
                binding_limit_bytes,
            } => write!(
                f,
                "skipped-unsegmentable(largest_class_bytes={largest_class_bytes},binding_limit_bytes={binding_limit_bytes})"
            ),
            PulledState::SkippedNoConvertedGeometry => write!(f, "skipped-no-converted-geometry"),
            PulledState::Unavailable => write!(f, "unavailable"),
        }
    }
}
pub struct BackendCapabilities {
    pub actual: ActiveBackend,
    /// Stable API name obtained from the shared device's adapter information.
    pub api: &'static str,
    pub compute: bool,
    pub storage_buffers: bool,
    pub indirect_draw: bool,
    pub max_texture_dimension: u32,
}
pub struct RenderTarget {
    pub host_texture: u64,
    pub width: u32,
    pub height: u32,
    pub device_generation: u64,
    pub premultiplied_alpha: bool,
    pub srgb: bool,
    pub samples: u32,
    /// The colour the frame clears its colour attachment to, as linear channel
    /// values in the same space as every other renderer colour. The caller owns
    /// it (it is a display preference, not geometry); [`RenderTarget::new`]
    /// supplies [`CAD_CLEAR_COLOR`](crate::CAD_CLEAR_COLOR) — opaque black — so a
    /// caller that never sets it keeps the documented CAD background.
    pub clear_color: [f32; 4],
}
impl RenderTarget {
    pub fn new(width: u32, height: u32) -> Self {
        RenderTarget {
            host_texture: 0,
            width,
            height,
            device_generation: 0,
            premultiplied_alpha: true,
            srgb: true,
            samples: 1,
            // The documented default, in the plain channels this frame input
            // carries (the renderer's only clear when a caller supplies none).
            clear_color: [
                crate::CAD_CLEAR_COLOR.r as f32,
                crate::CAD_CLEAR_COLOR.g as f32,
                crate::CAD_CLEAR_COLOR.b as f32,
                crate::CAD_CLEAR_COLOR.a as f32,
            ],
        }
    }

    /// Supply this frame's clear colour (builder form).
    pub fn with_clear_color(mut self, clear_color: [f32; 4]) -> Self {
        self.clear_color = clear_color;
        self
    }

    /// Request this frame's MSAA sample count (builder form).
    ///
    /// The count is a *request*: the renderer clamps it to what the device
    /// supports and reports the effective count. [`RenderTarget::new`] supplies
    /// `1` (no MSAA), so a caller that never sets it keeps the single-sampled
    /// path.
    pub fn with_samples(mut self, samples: u32) -> Self {
        self.samples = samples;
        self
    }

    /// The sanitised clear colour this frame will use.
    ///
    /// A caller-supplied channel is clamped into `0..=1` (a non-finite channel
    /// becomes `0`) so a bad caller can never poison the clear or the wipeout
    /// mask tint that shares this value. [`RenderTarget::new`] already supplies
    /// the documented default, so a caller that never sets it gets opaque black.
    pub(crate) fn clear_color(&self) -> [f32; 4] {
        self.clear_color.map(|value| {
            if value.is_finite() {
                value.clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
    }
}
/// Whether this frame's canvas clear colour counts as a **light background**.
///
/// The input is the frame's clear colour in **linear** RGBA, the space
/// [`RenderTarget::clear_color`] already sanitises and the same value the colour
/// attachment clears to (a host passes
/// `ViewBackground::resolve(...).to_linear_rgba()` here). This is a *display*
/// decision only: it never changes a stored entity colour, the display
/// representation or the scene cache — the frame's `light.a` uniform word
/// carries the answer to the shaders, which flip only near-white ink.
///
/// The rule, documented exactly: Rec. 709 luminance
/// `0.2126 * r + 0.7152 * g + 0.0722 * b` over the **linear** RGB channels, and
/// the background is light when that luminance is **greater than 0.5**. Every
/// channel must be finite; a NaN or infinite channel yields `false` (never a
/// light background), matching [`RenderTarget::clear_color`]'s refusal to let a
/// bad caller poison the clear. Alpha is ignored.
///
/// Consequences: black `[0, 0, 0, 1]` → `false`; white `[1, 1, 1, 1]` → `true`;
/// linear mid-grey `[0.5, 0.5, 0.5, 1]` → `false` (its luminance is exactly
/// `0.5`, and the comparison is strict), so only a background brighter than
/// mid-grey counts as light.
pub fn background_is_light(clear_color: [f32; 4]) -> bool {
    let [r, g, b, _a] = clear_color;
    if !(r.is_finite() && g.is_finite() && b.is_finite()) {
        return false;
    }
    let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    luminance > 0.5
}
/// Microsecond timings of the last [`Renderer::commit_upload`] call (diagnostics
/// only). Purely observational: it changes no commit semantics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommitTiming {
    /// Re-basing prepared runs onto the existing streams (append/reindex).
    pub rebase_us: u64,
    /// Appending the prepared streams/batches into the resident sets.
    pub append_us: u64,
    /// Garbage-collecting the resident instance/arc/mesh streams.
    pub gc_us: u64,
    /// Rebuilding the pulled vertex-stage storage buffers.
    pub pulled_us: u64,
    /// Rebuilding the pick table.
    pub pick_us: u64,
    /// Rebuilding the lineweight cache.
    pub lineweight_us: u64,
    /// Total `commit_upload` wall time.
    pub total_us: u64,
    /// Cumulative base-only draw-plan/facts rebuilds at this commit. A run-free
    /// suffix commit keeps the plan, so this does not move for it.
    pub draw_plan_rebuilds: u64,
    /// Cumulative commits that skipped the stream/mesh/arc GC (run-free suffix).
    pub gc_skipped_commits: u64,
    /// Cumulative run-free suffix commits that skipped the pulled rebuild.
    pub pulled_suffix_skips: u64,
}
