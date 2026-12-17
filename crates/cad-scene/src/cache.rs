//! cache module.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::wireframe::{
    mesh_boundary_edge_positions, stored_edge_positions, triangle_edge_positions,
};
use cad_representation::DisplayFragment;

mod build_internal;
mod publish;
mod scene_cache;
pub(crate) use publish::{
    conic_fragment_merges_into, line_fragment_merges_into, mesh_streams,
    point_fragment_merges_into, MeshStreams,
};
pub use scene_cache::SceneCache;
