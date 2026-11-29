//! Native GPU contracts for the in-place resident-batch overwrite (P4).
//!
//! These tests live inside `cad-render-wgpu` (children of the crate root), so
//! they can read [`Renderer`]'s private resident state (the `GpuBatch` fields,
//! the instance-stream CPU mirrors and the pulled segments) and sample the
//! rendered pixels. They bind a real headless device and auto-skip when none is
//! available: a skip prints `SKIP ... NOT a pass` and is never reported as
//! evidence.
//!
//! What is contracted:
//!
//! 1. A transform-only overwrite of a **legacy** line batch moves the drawn line
//!    (pixels), keeps the batch slot, the pick key, the selection flag, the batch
//!    count and the cached draw plan, and does not re-upload any buffer.
//! 2. The same for an **instanced** line batch on the universal tier (the moved
//!    geometry is read back from the rendered pixels; the tier keeps no CPU
//!    mirror), and for the accelerated tier (mirror + pulled records kept in
//!    lockstep, segment count unchanged).
//! 3. The same for an **SDF conic** batch: a larger radius and a shifted centre
//!    are re-packed against the stream's stored `f64` origin into the existing
//!    instance buffer (same slot, pick key, batch count, conic draw count, no
//!    stream upload), the stream AABB is widened by union, and a multi-run split
//!    is written per run in batch order — see `conic_overwrite_gpu_tests`.
//! 4. Every refusal gate refuses **by name**: topology, count, run list, stream
//!    origin, merged mesh, conic fit gate (count/run/degeneracy/radius),
//!    unresolvable pulled mapping, out of range, and a renderer without a device.
//!
//! Run serially (these bind a real device):
//!
//! ```text
//! cargo test -p cad-render-wgpu --lib --locked -- --test-threads=1 overwrite_gpu_tests
//! ```
#![allow(unused_imports, unused_macros)]
use crate::headless::{create_headless_gpu, HeadlessGpu};
use crate::{BackendPreference, Camera2d, RenderTarget, RenderTier, Renderer};
use cad_domain::{DocumentId, EntityId, InstancePath, Point3, SelectionRef};
use cad_scene::{RenderBatch, RenderConic, RenderTopology};
use std::time::Duration;

mod accelerated_overwrite_updates_the_mirror_and_the;
mod world_per_px;
pub(crate) use accelerated_overwrite_updates_the_mirror_and_the::{
    accelerated_overwrite_resolves_the_record_range_in_a_later_pulled_segment,
    accelerated_overwrite_updates_the_mirror_and_the_pulled_records_together,
    an_unresolvable_pulled_mapping_is_refused_rather_than_written,
    every_refusal_gate_names_its_reason_and_writes_nothing,
};
pub(crate) use world_per_px::{
    camera, circle_at, circle_batch, col_of, commit, gpu_or_skip, init,
    instanced_line_overwrite_moves_ink_without_reuploading_a_stream,
    legacy_line_overwrite_moves_ink_and_keeps_every_identity, line_batch, max_channel,
    pick_key_near, quad_mesh, render, render_frame, row_of, source, SIZE, WORLD_PER_PX,
};
