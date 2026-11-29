//! Private accelerated-tier GPU contracts for the pulled-prefix fast path.
//!
//! These tests live **inside** `cad-render-wgpu` (children of the crate root
//! module), so they can read [`Renderer`]'s private pulled state and compare the
//! **actual `wgpu::Buffer` handles** the retained base geometry is built from.
//! `wgpu::Buffer` compares by handle identity (`wgpu` implements `PartialEq` for
//! every handle type from "some already-unique property", or a generated
//! never-reused identifier — see `wgpu::cmp`), so an equality here means "the very
//! same buffer was retained", which a reuse *counter* can never prove. These tests
//! also **hold clones of the captured handles** for the whole test, so the
//! identity they compare cannot be recycled: distinctness assertions between an
//! old and a rebuilt buffer stay meaningful, and a re-upload cannot masquerade as
//! a retention. The module is test-only:
//! no new public (production) API is added, and the `mod` declaration in `lib.rs`
//! is `#[cfg(test)]`-gated.
//!
//! Covered contracts (hardware; the pure invariants live in
//! `renderer_impl::pulled_prefix_tests`):
//!
//! 1. An admitted suffix commit retains the base pulled segments' **buffer
//!    identities** on a mixed line + merged-mesh scene; the chunk table is still
//!    rebuilt each commit, and repeated suffix commits leave both the base
//!    identity and the resident resource counts bounded (the replaced suffix is
//!    garbage-collected, not accumulated).
//! 2. `clear_batches` invalidates the checkpoint, so the next commit is a full
//!    warm-up, never a reuse of pre-clear geometry.
//! 3. A device recovery — the documented teardown (`Renderer::rebuild_device`,
//!    which clears the derived GPU state and requires the host to hand in a new
//!    device) followed by that hand-in — clears the checkpoint, the pulled storage,
//!    the selection-flags attachments, the id target and the device/queue **before**
//!    the attach; a `PreparedUpload` staged before it is rejected by the
//!    device-generation check (same GPU) or by device identity (a genuinely
//!    different device), and a new base then draws and picks on the new epoch. A
//!    same-device full replacement is **not** a device recovery and must not be
//!    reported as one.
//!
//! Adapter policy: every test prints the adapter it ran on. Without an adapter,
//! or without vertex-stage storage buffers, it prints `SKIP ... NOT a pass` and
//! returns: a skip is never a pass claim, and a software adapter's result is
//! labelled by the printed backend (it is never presented as real-GPU
//! acceptance).
//!
//! Contract 3 needs **two distinct device handles**, and builds them from **one
//! shared `wgpu::Instance`** (two `enumerate_adapters` calls, one device request
//! each): wgpu 30's device equality is hub-local, so devices from separate
//! instances can both carry id 0 and compare equal. That is a fixture requirement
//! for this contract — not a claim about wgpu's equality in general. See
//! `two_devices_from_one_instance`.
//!
//! Run serially (these bind a real device and poll for submissions):
//!
//! ```text
//! cargo test -p cad-render-wgpu --lib --locked -- --test-threads=1 pulled_prefix_gpu_tests
//! ```

#![allow(unused_imports, unused_macros)]
use crate::headless::{create_headless_gpu, AdapterInfo, HeadlessGpu};
use crate::{BackendPreference, Camera2d, RenderTarget, RenderTier, Renderer};
use cad_domain::{CadError, DocumentId, EntityId, InstancePath, Point3, SelectionRef};
use cad_scene::{RenderBatch, RenderTopology};
use futures_lite::future::block_on;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

mod assert_same_line_buffers;
mod source;
mod tests;
pub(crate) use assert_same_line_buffers::{
    all_distinct, assert_same_line_buffers, assert_same_mesh_buffers,
};
pub(crate) use source::{
    accelerated_supported, adapter_info, assert_draws_and_picks, base_batches, base_line_buffers,
    base_mesh_buffers, camera_2d, commit, device_type_str, first_pickable_pixel, gpu_or_skip,
    init_accelerated, ink_count, line_buffers, lines_batch, mesh_buffers, quad_mesh,
    render_and_read, request_device_for, select_p620, source, suffix_batches, test_backends,
    two_devices_from_one_instance,
};
