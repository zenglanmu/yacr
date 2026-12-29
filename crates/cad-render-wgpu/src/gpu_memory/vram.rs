//! How much **device-local** memory the card advertises, when the backend can be
//! asked at all.
//!
//! # Why this is not a wgpu API
//!
//! wgpu 30.0.1 has no VRAM query: [`AdapterInfo`](wgpu::AdapterInfo) carries no
//! memory field, `Instance::generate_report()` reports no memory budget, and
//! [`Limits`](wgpu::Limits) are **per-resource** ceilings (`max_buffer_size`,
//! `max_texture_dimension_2d`), never totals. The one portable-ish route is the
//! backend's own physical-device description, reached through the HAL escape
//! hatch (`Adapter::as_hal` / `Device::as_hal`, `#[cfg(wgpu_core)]`):
//!
//! * `wgpu_hal::vulkan::Adapter::raw_physical_device()` and
//!   `wgpu_hal::vulkan::Device::raw_physical_device()` are public, and
//!   `InstanceShared::raw_instance()`/`entry()` expose the `ash` handles;
//! * wgpu-hal's own `MemoryProperties` type is private, so this module binds
//!   `ash` directly (pinned to the exact version wgpu-hal 30.0.1 resolves).
//!
//! # What the number means — and what it does not
//!
//! [`VramProbe::total_bytes`] is the **largest single heap flagged
//! `VK_MEMORY_HEAP_DEVICE_LOCAL_BIT`**. That is the closest portable VRAM proxy a
//! desktop backend exposes, and it is deliberately **not** the sum of the
//! device-local heaps:
//!
//! * a discrete card commonly exposes one large device-local heap *plus* a
//!   smaller host-visible device-local heap (a resizable-BAR/spill heap the driver
//!   reports with the same flag). Summing them **overestimates** the card: the
//!   reference Quadro P620 is a 4 GiB card whose device-local heaps summed to
//!   **more than 4 GiB** (see the validation record for the measured numbers), so a
//!   percentage of the sum overstates the usable budget — it is sized against
//!   memory the card does not have. The largest heap is the proxy;
//!   [`VramProbe::all_device_local_bytes`] keeps the sum only for transparency
//!   (`GpuMemoryReport::vram_all_heaps_bytes`), never for the cap.
//! * it is **not free memory** — current usage is not subtracted, because usage
//!   is process/allocator-dependent and a "free" number would be stale the moment
//!   it was read. This applies to both the proxy and the sum;
//! * it can include a small amount the driver reserves for itself, and it does
//!   not know about other clients of the same card;
//! * on an integrated GPU the "device-local" heap *is* system RAM shared with the
//!   CPU, so the number is an address-space budget, not a dedicated pool.
//!
//! Consequently the budget policy derived from it
//! ([`GpuBudgetConfig`](super::GpuBudgetConfig), default 90 %) is still an
//! **application** policy with deliberate headroom, never a claim that the
//! renderer may fill the card. The exact heap layout of the reference machine is
//! recorded in the validation record rather than hard-coded here.
//!
//! # Failure is `None`, never a panic
//!
//! Every path that cannot answer returns [`None`]: a non-Vulkan adapter, an
//! `as_hal` callback that returns `None` (GL/Metal/DX12/noop/webgpu), a heap list
//! with no device-local memory, or a loader that cannot resolve the entry point.
//! The budget policy then applies **no cap** (unless the host set explicit bytes)
//! and the report labels it `Unprobed`: there is no guessed fallback.

include!("device_local.rs");
