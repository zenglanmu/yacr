//! Batch planning, GPU packing and pipeline layout helpers.

use super::*;

/// Sentinel overlay index for the renderer-owned transient cursor (ADR 0028).
///
/// It is appended to the overlay draw-order list (never to `batches`), so the
/// sort can place it exactly at its `draw_order` (between preview and snap
/// hints). Every consumer that walks an overlay list must recognise it before
/// indexing the resident batch array.
pub(crate) const TRANSIENT_CURSOR: usize = usize::MAX;

mod frame_plan;
mod images;
mod pack_arc;
mod pack_line;
mod pack_mesh;
mod pack_pulled;
mod page_plan;
mod pick;
mod projection;
mod shaders;
mod shadow;
mod tier;
mod uniforms;

#[cfg(test)]
mod accelerated_tier_tests;
#[cfg(test)]
mod base_only_plan_tests;
#[cfg(test)]
mod instanced_line_tests;
#[cfg(test)]
mod mesh_merge_tests;
#[cfg(test)]
mod mesh_overlay_tests;
#[cfg(test)]
mod page_plan_tests;
#[cfg(test)]
mod pbr_tangent_tests;
#[cfg(test)]
mod pick_table_tests;

pub(crate) use frame_plan::*;
pub(crate) use images::*;
pub(crate) use pack_arc::*;
pub(crate) use pack_line::*;
pub(crate) use pack_mesh::*;
pub(crate) use pack_pulled::*;
pub(crate) use page_plan::*;
pub(crate) use pick::*;
pub(crate) use projection::*;
pub(crate) use shaders::*;
pub(crate) use shadow::*;
pub(crate) use tier::*;
pub(crate) use uniforms::*;
