#![allow(unused_imports, unused_macros)]
use super::*;

/// The validated, still-unwritten effect of one in-place overwrite.
///
/// Built entirely before the first write; nothing in it can fail afterwards, so
/// a refusal never leaves a half-updated batch.
pub(crate) struct OverwritePlan {
    /// `(target buffer, byte offset, payload)` in write order.
    pub(crate) writes: Vec<(wgpu::Buffer, u64, Vec<u8>)>,
    /// Accelerated-tier instance-mirror updates: `(stream, first instance,
    /// instances)`. Kept in lockstep with the pulled records written above so the
    /// two never disagree.
    pub(crate) mirrors: Vec<(u32, u32, Vec<LineInstance>)>,
    /// Instanced line streams whose world AABB must be widened to cover the
    /// rebuilt geometry. Widening only (never shrinking) keeps the frame's chunk
    /// cull conservative: a moved run is never culled away, and other batches
    /// sharing the stream are never exposed to a too-small box.
    pub(crate) aabbs: Vec<(u32, WorldAabb)>,
    /// SDF conic streams whose world AABB must be widened, for the same reason.
    /// Kept separate from [`OverwritePlan::aabbs`] because the two classes index
    /// different arrays.
    pub(crate) arc_aabbs: Vec<(u32, WorldAabb)>,
}
