//! Private GPU contracts for the pulled **capacity gate** and its explicit
//! fallback (hardware; the pure byte/verdict invariants live in
//! `renderer_impl::pulled_budget_tests`).
//!
//! Why they live inside the crate: they read [`Renderer`]'s private resident
//! classes and `pulled_state` field, and drive the **test-only** overrides
//! (`set_pulled_memory_budget_override`, `set_pulled_oom_injection`).
//!
//! Covered contracts:
//!
//! 1. An **under-budget** scene still builds and uses the pulled organisation
//!    (`PulledState::Active`, `FrameStats::accelerated == true`) — no regression
//!    for small scenes.
//! 2. An **over-budget** requirement is rejected by the pre-flight gate: the
//!    reported `required_bytes` equals the exact payload the resident classes
//!    need (recomputed from the real types), `budget_bytes` is the **available**
//!    budget the requirement had to fit (the injected pulled budget here), the
//!    pulled classes are absent, and the frame draws through the universal
//!    per-run path with **byte-identical pixels**. An exact fit is accepted.
//! 3. A **captured out-of-memory error** discards the pulled state instead of
//!    panicking, falls back to the universal path, and is reported as
//!    `PulledState::SkippedOutOfMemory`.
//!
//! Honesty boundary on contract 3: the injected message proves the
//! capture → discard → fallback **handler**; it does not prove that this
//! machine's driver routes a real OOM into the scope. No portable test can
//! provoke a real GPU OOM deterministically, so the wgpu-level routing is
//! verified by reading the pinned wgpu 30.0.1 backend source (see
//! `allocation_guard` / `allocation_verdict` in `renderer_impl`) rather than by
//! faking a driver failure.
//!
//! Contract 4 (`refused_allocation_is_reported_without_panicking`) exercises the
//! *mechanism* of the defect on a real device: an allocation the device refuses
//! leaves an invalid handle whose next use is a validation error. It provokes
//! that deterministically by asking for one byte past `max_buffer_size` (wgpu-core
//! rejects it before touching the driver, so it costs no memory), which produces
//! the same (invalid handle, validation error) pair a driver OOM produces. A real
//! OOM is **not** simulatable here and is not claimed.
//!
//! Adapter policy: every test prints the adapter it ran on. Without an adapter,
//! or without vertex-stage storage buffers, it prints `SKIP ... NOT a pass` and
//! returns: a skip is never a pass claim.
//!
//! Run serially (these bind a real device and poll for submissions):
//!
//! ```text
//! cargo test -p cad-render-wgpu --lib --locked -- --test-threads=1 pulled_budget_gpu_tests
//! ```

#![allow(unused_imports, unused_macros)]
use crate::headless::{create_headless_gpu, HeadlessGpu};
use crate::renderer_impl::{allocation_guard, pulled_payload_bytes, PulledAllocationError};
use crate::{BackendPreference, Camera2d, PulledState, RenderTarget, RenderTier, Renderer};
use cad_domain::{DocumentId, EntityId, InstancePath, Point3, SelectionRef};
use cad_scene::{RenderBatch, RenderTopology};

mod application_cap_nets_out_the_replaced_pulled_cop;
mod source;
pub(crate) use application_cap_nets_out_the_replaced_pulled_cop::{
    application_cap_nets_out_the_replaced_pulled_copy,
    captured_out_of_memory_falls_back_instead_of_panicking,
    refused_allocation_is_reported_without_panicking,
    run_free_suffix_skips_the_rebuild_after_the_oom_fallback,
};
pub(crate) use source::{
    accelerated_supported, camera_2d, commit, gpu_or_skip, init_accelerated, init_universal,
    lines_batch, over_budget_requirement_is_rejected_and_reported_exactly, quad_mesh,
    render_and_read, resident_pulled_bytes, resident_required_bytes, scene, source,
    under_budget_scene_still_uses_the_pulled_path,
};
