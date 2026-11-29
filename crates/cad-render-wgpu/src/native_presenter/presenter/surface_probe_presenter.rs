#![allow(unused_imports, unused_macros)]
use super::*;

/// A native, Vulkan-only surface probe.
///
/// Construct one per window, call [`SurfaceProbePresenter::frame`] once per host
/// tick, and drop it to release the surface. Rebuilding is just constructing a
/// new instance (possibly with a new window handle).
pub struct SurfaceProbePresenter {
    /// Kept alive for the lifetime of the presenter so the backend instance
    /// owning the surface never drops early.
    pub(super) _instance: wgpu::Instance,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) adapter: ProbeAdapterInfo,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    pub(super) config: wgpu::SurfaceConfiguration,
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) uniform: wgpu::Buffer,
    pub(super) max_dimension: u32,
    pub(crate) size: (u32, u32),
    pub(super) preferred_names: Vec<String>,
    /// The backend policy this presenter was constructed with.
    pub(crate) backend_policy: ProbeBackendPolicy,
    /// MSAA counts the adapter supports for the renderer's colour/depth formats.
    pub(crate) supported_msaa_samples: Vec<u32>,
    /// Requested present-mode policy (the concrete mode lives in `config`).
    pub(crate) present_mode_request: ProbePresentMode,
    /// Wall-clock microseconds of the most recent `Surface::configure`.
    pub(super) last_configure_us: u64,
    pub(crate) frame_index: u64,
    pub(crate) stopped: bool,
    /// Lazily built fullscreen textured pipeline (surface format bound).
    pub(crate) texture_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) texture_layout: Option<wgpu::BindGroupLayout>,
    pub(crate) texture_sampler: Option<wgpu::Sampler>,
    /// Cached bind group for the last presented texture, keyed by the full key.
    pub(crate) texture_bind: Option<(NativeTextureKey, wgpu::Texture, wgpu::BindGroup)>,
    /// The limits this device was created with (see
    /// [`crate::headless::negotiated_device_limits`]), including the degraded
    /// fallback verdict.
    pub(crate) device_limits: crate::headless::DeviceLimitsReport,
    /// Measurement-only feature negotiation (ADR 0013 class 1): what the opt-in
    /// requested, what the device granted, and the explicit state.
    pub(crate) gpu_time: crate::gpu_time::GpuTimeReport,
    /// Consecutive native-texture/surface size disagreements. A transient (a
    /// mid-resize tick or a one-pixel DOM rounding) waits; a persistent one is
    /// the explicit size-guard error.
    pub(crate) size_mismatch: SizeMismatchWait,
    /// How the surface is bound to the OS compositor (HWND vs DirectComposition).
    pub(crate) surface_kind: ProbeSurfaceKind,
    /// Increments on every `Surface::configure` (construction, `resize`, and the
    /// internal `Outdated` retry). A DirectComposition host must `Commit()` after
    /// a (re)configure, because hal re-issues `IDCompositionVisual::SetContent`
    /// only there; hosts compare this counter to what they last committed.
    ///
    /// A `Cell` because the `Outdated` retry lives in `acquire_frame(&self)`.
    pub(crate) configure_generation: std::cell::Cell<u64>,
}
