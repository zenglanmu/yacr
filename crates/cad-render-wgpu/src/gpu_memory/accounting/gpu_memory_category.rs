#![allow(unused_imports, unused_macros)]
use super::*;

/// Every device-resident class this renderer accounts for.
///
/// The categories are the *owner* classes, not wgpu usage flags: a batch's
/// positions, normals, colours and anti-aliased line quads are all
/// [`Vertex`](GpuMemoryCategory::Vertex) because they are all per-vertex data,
/// while its triangle indices are [`Index`](GpuMemoryCategory::Index).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GpuMemoryCategory {
    /// Per-vertex buffers: batch positions/normals/colours, anti-aliased line
    /// quads, merged mesh chunk vertices, image quad vertices and the shared unit
    /// quad.
    Vertex,
    /// Triangle/index buffers (batch, merged mesh chunk).
    Index,
    /// The per-frame uniform arena pages and the flags control uniform.
    Uniform,
    /// Per-run instanced line buffers and SDF conic instance streams (the
    /// universal tier's own copy of the converted geometry).
    Instance,
    /// Whole-scene reorganisation buffers: the accelerated tier's pulled storage
    /// segments and their per-chunk translation tables (the *second* copy of the
    /// converted geometry, on top of the per-run [`Instance`](GpuMemoryCategory::Instance)
    /// buffers).
    Stream,
    /// WIPEOUT mask geometry (a mask is a tessellated fill, not a texture).
    Mask,
    /// The offscreen colour target and the id (pick) target.
    ColorTarget,
    /// The depth targets of the colour and id passes.
    DepthTarget,
    /// One texture per resolved image [`ResourceKey`](cad_resources::ResourceKey).
    ImageTexture,
    /// **Reserved: always zero today.** This renderer's WIPEOUT masks are
    /// triangle geometry ([`Mask`](GpuMemoryCategory::Mask)), so no mask texture
    /// exists. The category is kept in the breakdown so a future mask sampling
    /// path cannot silently allocate outside the ledger.
    MaskTexture,
    /// Anything else with real device cost: the selection-flags table texture and
    /// the measurement-only timestamp resolve/readback buffers (ADR 0013 class 1).
    Other,
}
impl GpuMemoryCategory {
    /// Number of categories (the length of every category array).
    pub const COUNT: usize = 11;

    /// Every category, in index order.
    pub const ALL: [Self; Self::COUNT] = [
        Self::Vertex,
        Self::Index,
        Self::Uniform,
        Self::Instance,
        Self::Stream,
        Self::Mask,
        Self::ColorTarget,
        Self::DepthTarget,
        Self::ImageTexture,
        Self::MaskTexture,
        Self::Other,
    ];

    /// Index of this category in a category array.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Stable lowercase token for messages and diagnostics (never a UI string).
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Index => "index",
            Self::Uniform => "uniform",
            Self::Instance => "instance",
            Self::Stream => "stream",
            Self::Mask => "mask",
            Self::ColorTarget => "color-target",
            Self::DepthTarget => "depth-target",
            Self::ImageTexture => "image-texture",
            Self::MaskTexture => "mask-texture",
            Self::Other => "other",
        }
    }

    /// Whether this category is a texture (as opposed to a buffer).
    pub const fn is_texture(self) -> bool {
        matches!(
            self,
            Self::ColorTarget | Self::DepthTarget | Self::ImageTexture | Self::MaskTexture
        )
    }
}
/// Which measurement the reported totals come from.
///
/// The distinction is the honesty contract of this module: `Accounted` is a
/// measured upper bound for *this renderer's* own resources, `AllocatorReport` is
/// the device allocator's own cross-check (whole `Device`, absent on backends
/// without sub-allocation), and `Estimate` means neither is live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuMemorySource {
    /// This crate's own per-resource counters: measured, exact for what the
    /// renderer created (a lower bound for a `Device` shared with the host).
    Accounted,
    /// wgpu's `Device::generate_allocator_report()`, used only when the counters
    /// are not live (no device attached).
    AllocatorReport,
    /// No measurement at all is available; the numbers are the last accounting
    /// (zero after a teardown) and must be read as an application estimate.
    Estimate,
}
/// Why the renderer refused an allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuMemoryRefusalOrigin {
    /// The renderer's own [`GpuBudget`] cap would be crossed. Nothing was
    /// allocated and the resident scene is untouched.
    ApplicationBudget,
    /// The **device** refused an allocation (wgpu reported
    /// `Error::OutOfMemory`). The requested resource does not exist.
    DeviceOutOfMemory,
}
/// One refused GPU allocation: the category, the accounting at the moment of the
/// refusal, the request, and the cap that decided it.
///
/// Carried by [`RenderError::GpuMemory`](crate::RenderError::GpuMemory) so a
/// caller can tell a budget/OOM refusal apart from a device loss
/// ([`RenderError::DeviceLost`](crate::RenderError::DeviceLost)) or a rejected
/// frame ([`RenderError::Frame`](crate::RenderError::Frame)) by *type*, not by
/// matching a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuMemoryRefusal {
    /// The class of the refused allocation.
    pub category: GpuMemoryCategory,
    /// Renderer-accounted device bytes at the moment of the refusal.
    pub used_bytes: u64,
    /// Bytes the refused request would have added.
    pub requested_bytes: u64,
    /// The configured application cap, when one is configured.
    pub cap_bytes: Option<u64>,
    /// The threshold the verdict was taken against (`cap × refuse_at`), when a
    /// cap is configured.
    pub limit_bytes: Option<u64>,
    /// Which rule refused the allocation.
    pub origin: GpuMemoryRefusalOrigin,
    /// The device's own message for a [`GpuMemoryRefusalOrigin::DeviceOutOfMemory`]
    /// refusal; `None` for an application-budget refusal.
    pub device_message: Option<String>,
    message: String,
}
impl GpuMemoryRefusal {
    /// An application-budget refusal.
    pub(crate) fn budget(
        category: GpuMemoryCategory,
        used_bytes: u64,
        requested_bytes: u64,
        budget: &GpuBudget,
        source: BudgetSource,
        limit_bytes: u64,
    ) -> Self {
        let message = format!(
            "gpu memory budget: a {requested_bytes}-byte {} allocation would take the renderer \
             from {used_bytes} to {} bytes, over the application cap {limit_bytes} bytes \
             (source {}; {percent_env}=<{min}..{max}> or {mib_env}=<MiB>, refuse_at {}); nothing \
             was allocated and the resident scene is unchanged",
            category.label(),
            used_bytes.saturating_add(requested_bytes),
            source.label(),
            budget.refuse_at,
            percent_env = super::super::budget::GPU_BUDGET_PERCENT_ENV,
            min = super::super::budget::MIN_GPU_BUDGET_PERCENT,
            max = super::super::budget::MAX_GPU_BUDGET_PERCENT,
            mib_env = super::super::budget::GPU_BUDGET_ENV,
        );
        Self {
            category,
            used_bytes,
            requested_bytes,
            cap_bytes: budget.cap_bytes,
            limit_bytes: Some(limit_bytes),
            origin: GpuMemoryRefusalOrigin::ApplicationBudget,
            device_message: None,
            message,
        }
    }

    /// A refusal caused by the device reporting out-of-memory.
    pub(crate) fn device_oom(
        category: GpuMemoryCategory,
        used_bytes: u64,
        requested_bytes: u64,
        budget: &GpuBudget,
        device_message: String,
    ) -> Self {
        let message = format!(
            "gpu memory: the device refused a {requested_bytes}-byte {} allocation (out of \
             memory: {device_message}); renderer-accounted bytes {used_bytes}, application cap \
             {:?}; the resource was not created and the resident scene is unchanged",
            category.label(),
            budget.cap_bytes,
        );
        Self {
            category,
            used_bytes,
            requested_bytes,
            cap_bytes: budget.cap_bytes,
            limit_bytes: budget.effective_limit_bytes(),
            origin: GpuMemoryRefusalOrigin::DeviceOutOfMemory,
            device_message: Some(device_message),
            message,
        }
    }

    /// The stable refusal sentence naming category, request, accounting and cap.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Whether the renderer's own budget (not the device) refused the request.
    pub fn is_budget_refusal(&self) -> bool {
        self.origin == GpuMemoryRefusalOrigin::ApplicationBudget
    }

    /// Whether the device itself reported out-of-memory.
    pub fn is_device_out_of_memory(&self) -> bool {
        self.origin == GpuMemoryRefusalOrigin::DeviceOutOfMemory
    }
}
impl std::fmt::Display for GpuMemoryRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for GpuMemoryRefusal {}
/// A snapshot of the renderer's device-resident GPU memory.
///
/// Read [`source`](GpuMemoryReport::source) before comparing numbers:
/// `Accounted` is this renderer's measured footprint. `vram_bytes` is the VRAM
/// **proxy** (the largest device-local heap) — advertised device-local memory,
/// not free memory — and [`vram_all_heaps_bytes`](GpuMemoryReport::vram_all_heaps_bytes)
/// is the transparency sum that would overestimate it (see
/// [`VramProbe`](super::super::VramProbe)); every other byte count is this renderer's own.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuMemoryReport {
    /// Bytes held by buffers (every non-texture category).
    pub buffer_bytes: u64,
    /// Bytes held by textures (colour/depth targets, image and flags tables).
    pub texture_bytes: u64,
    /// `buffer_bytes + texture_bytes`.
    pub total_bytes: u64,
    /// Highest `total_bytes` observed since the ledger was created, including a
    /// re-upload's transient (previous resident scene **plus** the staged one).
    pub peak_bytes: u64,
    /// `AllocatorReport::total_reserved_bytes`: memory the allocator reserved from
    /// the driver, including regions it has not handed out. `None` when the
    /// backend does not sub-allocate (for example GL).
    pub reserved_bytes: Option<u64>,
    /// `AllocatorReport::total_allocated_bytes`: live allocations of the whole
    /// `Device` (this renderer **and** its host). `None` as above.
    pub allocator_total_bytes: Option<u64>,
    /// The threshold the budget gate compares against (`cap × refuse_at`) in
    /// bytes. This is an **application** policy value, not the card's capacity.
    pub budget_bytes: Option<u64>,
    /// The configured application cap in bytes (`None` when the budget is
    /// explicitly disabled).
    pub cap_bytes: Option<u64>,
    /// Which rule produced [`cap_bytes`](GpuMemoryReport::cap_bytes): a share of
    /// probed VRAM, an explicit byte cap, or **no cap at all** (no probe answered;
    /// the renderer runs unbudgeted).
    ///
    /// Distinct from [`source`](GpuMemoryReport::source), which describes the
    /// **measured bytes**; this describes the **policy**.
    pub budget_source: BudgetSource,
    /// The probed **VRAM proxy** (largest device-local heap), in bytes.
    ///
    /// `None` when the backend cannot answer (non-Vulkan, a HAL callback that
    /// returns `None`, or no device-local heap). It is **advertised device-local
    /// memory, not free memory**: usage is not subtracted and an integrated GPU's
    /// heap is shared with the CPU.
    pub vram_bytes: Option<u64>,
    /// The sum of **every** device-local heap, for transparency.
    ///
    /// Deliberately not the cap basis: on the reference machine the additional
    /// host-visible device-local heap made this exceed the card's physical VRAM
    /// (see the validation record). Kept visible so the overestimate cannot hide.
    pub vram_all_heaps_bytes: Option<u64>,
    /// The percentage of [`vram_bytes`](GpuMemoryReport::vram_bytes) applied to
    /// the cap: `Some` only when
    /// [`budget_source`](GpuMemoryReport::budget_source) is
    /// [`BudgetSource::VramPercent`]; `None` for an explicit cap or the estimate
    /// fallback.
    pub budget_percent: Option<u8>,
    /// Which measurement the numbers above come from.
    pub source: GpuMemorySource,
    /// Per-category breakdown, indexed by [`GpuMemoryCategory::index`].
    pub category_bytes: [u64; GpuMemoryCategory::COUNT],
}
impl GpuMemoryReport {
    /// Bytes charged against one category.
    pub fn category(&self, category: GpuMemoryCategory) -> u64 {
        self.category_bytes[category.index()]
    }

    /// Budget headroom left, or `None` when no cap is configured. Saturating:
    /// a report taken after an over-budget transient never wraps.
    pub fn headroom_bytes(&self) -> Option<u64> {
        self.budget_bytes
            .map(|limit| limit.saturating_sub(self.total_bytes))
    }

    /// Whether the renderer is at or past its own budget threshold.
    pub fn over_budget(&self) -> bool {
        self.budget_bytes
            .is_some_and(|limit| self.total_bytes >= limit)
    }
}
/// Facts from wgpu's allocator report, kept free of wgpu types so the ledger and
/// the report stay constructible in a unit test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct AllocatorFacts {
    /// `AllocatorReport::total_allocated_bytes`.
    pub allocated_bytes: u64,
    /// `AllocatorReport::total_reserved_bytes`.
    pub reserved_bytes: u64,
}
/// The renderer's GPU memory ledger: live category counters, the peak, the budget
/// policy and the last refusal.
///
/// Shared through an [`Arc`] so every [`GpuCharge`] can release itself on drop.
/// All counters are relaxed atomics: they report bytes, they do not synchronise
/// anything.
#[derive(Debug)]
pub(crate) struct GpuMemoryLedger {
    pub(crate) categories: [AtomicU64; GpuMemoryCategory::COUNT],
    pub(crate) total_bytes: AtomicU64,
    pub(crate) peak_bytes: AtomicU64,
    /// Configured cap; `u64::MAX` encodes [`None`].
    pub(crate) cap_bytes: AtomicU64,
    /// `refuse_at` as `f32` bits.
    pub(crate) refuse_at_bits: AtomicU32,
    /// Which rule produced `cap_bytes` ([`BudgetSource::code`]).
    pub(crate) budget_source: AtomicU8,
    /// Applied VRAM percentage; `0` encodes [`None`] (percentages start at 10).
    pub(crate) budget_percent: AtomicU8,
    /// Probed VRAM numbers; `total_bytes`/`all_device_local_bytes` are `u64::MAX`
    /// when unknown.
    pub(crate) vram_bytes: AtomicU64,
    pub(crate) vram_all_heaps_bytes: AtomicU64,
    pub(crate) last_refusal: Mutex<Option<GpuMemoryRefusal>>,
}
