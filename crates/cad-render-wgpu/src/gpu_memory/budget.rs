//! The application GPU memory budget: named constants, the environment override
//! and the pure verdict arithmetic.
//!
//! Everything here is plain arithmetic over `u64`/`f32`, so the refusal boundary
//! and the environment parsing are unit-tested on the host (`cargo test -p
//! cad-render-wgpu`), exactly like the wasm heap budget
//! (`apps/app-web/src/budget.rs`) is.
//!
//! # The cap is a percentage of the card's advertised memory — and absent when
//! # VRAM cannot be probed
//!
//! wgpu 30.0.1 exposes **no** portable VRAM field: `AdapterInfo` has no memory
//! entry, `Instance::generate_report()` reports no budget, and
//! [`Limits`](wgpu::Limits) only carries per-resource ceilings (`max_buffer_size`,
//! `max_texture_dimension_2d`). The closest number a desktop backend will give is
//! its **device-local physical memory heaps**, which this crate reads through the
//! Vulkan HAL escape hatch ([`super::vram`]) — Vulkan only: GL/Metal/DX12/the web
//! backend expose no such query and therefore run **unbudgeted**. The cap uses the
//! **largest single device-local heap** as the VRAM proxy — **not** the sum of the
//! heaps, which a host-visible device-local heap inflated past the card's physical
//! capacity on the reference machine (see the validation record). Both are
//! *advertised device-local memory*, **not free memory** (usage is not subtracted,
//! other clients are unknown, and on an integrated GPU it is shared system RAM).
//!
//! [`GpuBudgetConfig`] is therefore the policy, resolved in this order:
//!
//! 1. [`GpuBudgetConfig::explicit_bytes`] — a host/CLI choice
//!    (`--gpu-budget-mb` / `YACR_GPU_BUDGET_MB`; `0` = explicitly uncapped);
//! 2. `percent_of_vram` (default [`DEFAULT_GPU_BUDGET_PERCENT`] = 90 %) of the
//!    probed proxy (`YACR_GPU_BUDGET_PERCENT`);
//! 3. **no cap at all** ([`BudgetSource::Unprobed`]) when neither an explicit cap
//!    nor a VRAM probe exists. There is deliberately **no guessed fallback**: a cap
//!    invented without evidence can refuse legitimate drawings. This repository
//!    already measured that failure with the old 512 MiB default, which refused the
//!    authorized `fixtures/complex-test.dwg` while the renderer legitimately held
//!    1.57 GB (`gpu-memory-refused: … used=1573159200 requested=144
//!    cap=536870912`). Running unbudgeted is honest; a false refusal is not.
//!
//! Every level is overridable per machine with the flags/env above or
//! [`Renderer::set_gpu_budget_config`](crate::Renderer::set_gpu_budget_config) /
//! [`Renderer::set_gpu_budget`](crate::Renderer::set_gpu_budget). [`MEASURED_FIXTURE_GPU_BYTES`]
//! stays a *measurement* used by a test that a probed 4 GiB card admits the fixture —
//! never a default.
//!
//! The effective cap is still an **application** policy: 90 % of advertised
//! device-local memory leaves headroom for the compositor, the host's own
//! resources on the shared `Device`, allocator fragmentation and the driver's own
//! reservations. It is never a claim that the renderer may fill the card.

#![allow(unused_imports, unused_macros)]
mod gpu_budget;
mod gpu_budget_env;
pub(crate) use gpu_budget::parse_budget_mib;
pub use gpu_budget::GpuBudget;
pub use gpu_budget_env::{
    apply_memory_budget_thresholds, memory_budget_thresholds, threshold_backends_supported,
    BudgetSource, GpuBudgetConfig, ResolvedBudget, DEFAULT_GPU_BUDGET_PERCENT,
    DEVICE_LOSS_BUDGET_PERCENT, GPU_BUDGET_ENV, GPU_BUDGET_PERCENT_ENV, MAX_GPU_BUDGET_PERCENT,
    MEASURED_FIXTURE_GPU_BYTES, MIN_GPU_BUDGET_PERCENT, RESOURCE_CREATION_BUDGET_PERCENT,
};
pub(crate) use gpu_budget_env::{parse_budget_percent, percent_of, MIB};
