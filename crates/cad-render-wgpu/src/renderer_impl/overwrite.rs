//! In-place resident-batch overwrite (phase P4: transform-only updates).
//!
//! A transform-only edit of one entity must move its GPU geometry in place: the
//! same batch slot, the same pick key, the same batch order and draw plan, and
//! no scene re-upload. [`Renderer::overwrite_batch`] does exactly that after
//! proving the rebuilt [`cad_scene::RenderBatch`] is interchangeable with the
//! resident [`GpuBatch`] — see [`BatchOverwriteRefusal`] for every refusal.
//!
//! # Never a partial write
//!
//! [`Renderer::overwrite_batch`] validates the **whole** gate first and only
//! then writes. [`Renderer::check_overwrite_batch`] runs the same gate without
//! writing, so the engine can prove a multi-batch entity update is all-or-nothing
//! before the first byte moves.
//!
//! # What is deliberately not touched
//!
//! The flags table (the pick key is unchanged), the pick table, the batch order,
//! the cached draw plan (the paint order is gated equal; only the retained
//! transparent-sort centroid is refreshed), the accelerated pulled segment
//! organisation (stream/segment counts and identities are gated equal) and the
//! per-batch GPU buffers' allocations (the writes target the existing buffers).
//!
//! # SDF conics
//!
//! A conic batch moves/resizes in place too ([`Renderer::plan_conic_overwrite`]).
//! No CPU mirror is needed: the caller's rebuilt [`cad_scene::RenderBatch`] **is**
//! the mirror — its `conics` are exactly the records the packer consumed at
//! upload. The run list carries the split as well: a batch contributes its
//! conics to its runs in order, so `run.count` is the conic-index range and the
//! batch's conic order is the order. Every run re-packs its slice against the
//! **stream's stored `f64` origin** with the upload path's own packing routine
//! ([`push_arc_instance`]), and the 72-byte `ArcInstance` payload is written at
//! the run's instance offset of the existing stream buffer. The stream's world
//! AABB is widened by union (never shrunk) exactly like the line path, so the
//! frame cull cannot drop the moved/resized conic.
//!
//! Conics are **universal-tier only** and are not part of the accelerated pulled
//! line storage (`PulledLines` only concatenates `InstanceStream`s), so the
//! accelerated tier has no second copy of conic data to keep in sync; the class
//! draws per-run after the pulled classes (ADR-0008 tie exception).
//!
//! # Classes that cannot be proven equivalent are refused by name
//!
//! * merged mesh ([`BatchOverwriteRefusal::MeshNotSupported`]): a `MeshRun`
//!   records its triangle/index range but not the member's vertex offset inside
//!   the chunk's interleaved vertex buffer, so no exact in-place rewrite exists
//!   today.
//! * SDF conics when the rebuilt conics no longer fit the resident run split
//!   ([`BatchOverwriteRefusal::ConicNotUpdatable`]): a changed conic count, a
//!   changed/incoherent run list, a conic that became degenerate, or a re-packed
//!   local coordinate beyond `MAX_STREAM_RADIUS` of the (never rewritten) stream
//!   origin.
//! * the accelerated pulled line storage when its record mapping cannot be
//!   resolved exactly ([`BatchOverwriteRefusal::PulledNotUpdatable`]).
#![allow(unused_imports, unused_macros)]
use super::upload::batch_world_z_range;
use super::*;
use crate::overwrite::BatchOverwriteRefusal;

mod check_overwrite_batch;
mod overwrite_plan;
mod plan_conic_overwrite;
pub(crate) use overwrite_plan::OverwritePlan;
pub(crate) use plan_conic_overwrite::{
    arc_instances_finite, arc_instances_within_stream_radius, batch_world_conic_aabb,
    batch_world_line_aabb, instances_within_stream_radius, push_index_write, push_shape_write,
    widen_aabb,
};
