//! batch module.

#![allow(unused_imports, unused_macros)]
use super::*;
use std::sync::Arc;

mod metadata_only;
mod render_topology;
pub use metadata_only::{
    mesh_texture_keys, sanitize_alpha, sanitize_color, sanitize_color_channel, sanitize_lineweight,
    ImageBatch, MaskBatch, CONIC_INSTANCE_BYTES, DEFAULT_BATCH_COLOR, DEFAULT_BATCH_LINEWEIGHT_MM,
};
pub use render_topology::{RenderBatch, RenderConic, RenderPbr, RenderTopology, TANGENT_STRIDE};
