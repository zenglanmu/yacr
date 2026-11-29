//! PBR channel resources and draw path (ADR-0039 D6).
//!
//! One module owns everything the `mesh_pbr` channel adds: its pipeline families,
//! the five-texture bind-group layout, the exact multiplicative-identity textures
//! bound for a disabled channel, the per-channel-set bind-group cache, the
//! per-batch uniform payload and the draw dispatch. Everything else in this crate
//! keeps its previous layout and state.
//!
//! Kept out of `init.rs`/`encode.rs`/`pipelines.rs` so those stay within the
//! file-size gate; the items are inherent methods/functions of the same `Renderer`
//! and reach the rest of the crate through `super::*`.

#![allow(unused_imports, unused_macros)]
use super::*;

mod create_mesh_pbr_pipeline;
mod pbr_draw_state;
mod pbr_vertex_layout;
pub(crate) use pbr_vertex_layout::PbrVertexLayout;
