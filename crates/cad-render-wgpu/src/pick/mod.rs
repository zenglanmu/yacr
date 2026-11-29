//! On-demand GPU id pass and `Renderer::pick_at` (native only).
//!
//! A pick is a **separate, on-demand pass**, never part of a color frame: the
//! same visible geometry is drawn once more into a small offscreen *id target*
//! whose fragment value is the owning batch's renderer pick key (see
//! [`PickTable`]). Exactly one texel is then copied back and resolved on the CPU.
//!
//! Why a second pass instead of a per-frame id buffer: a per-frame id target
//! would cost bandwidth on every navigation frame for a gesture that happens on
//! click. The color pass is left completely untouched — a pick uses its own color
//! attachment, its own depth buffer and its own uniform slots — so a frame
//! rendered after a pick is byte-identical to a frame rendered without one (the
//! pick-pass non-interference fence).
//!
//! The id pass deliberately does **not** coalesce instanced/merged runs: each
//! batch (and each of its runs) is drawn with its own uniform carrying its own
//! pick key, so a fragment can never inherit a neighbouring batch's key.
//!
//! Sub-element (mesh-face) resolution is **not** attempted here: wgpu exposes no
//! primitive index to the fragment stage, so a face cannot be derived from the id
//! pass. Sub-element picking stays on CPU refinement (`cad_spatial`) and is never
//! faked.
//!
//! This module is native only (a blocking GPU→CPU readback is not available on
//! the browser tiers, which keep CPU picking).

#![allow(unused_imports, unused_macros)]
use super::*;

mod shaders;

#[cfg(test)]
mod hidden_pick_tests;
#[cfg(test)]
mod shader_tests;

pub use shaders::*;
mod pick_at;
mod pick_draw;
mod render_id_pass;
pub(crate) use pick_at::{mesh_depth, mesh_primitive, IdFragment};
pub(crate) use pick_draw::PickDraw;
