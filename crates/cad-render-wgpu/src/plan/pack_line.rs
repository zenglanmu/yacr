#![allow(unused_imports, unused_macros)]
use super::*;

mod batch_world_aabb;
mod line_instance_stride;
pub(crate) use batch_world_aabb::{
    aabb_half_diagonal, batch_world_aabb, build_instance_chunks, push_line_instances, ChunkBuilder,
    InstanceChunk,
};
pub(crate) use line_instance_stride::{
    batch_instance_flags, choose_instance_origin, convert_line_batches, expand_line_quads,
    line_batch_is_instanced, line_instance_bytes, line_instance_layout, line_instance_layout_64,
    line_quad_bytes, line_quad_layout, overlay_is_instanced, pack_transient_cursor, push_line_quad,
    transient_instance_bytes, ConvertedLine, LineInstance, LineQuadVertex,
    INSTANCE_FLAG_HAS_SOURCE, INSTANCE_FLAG_LINEWEIGHT, INSTANCE_FLAG_OPAQUE, LINE_INSTANCE_STRIDE,
    LINE_QUAD_CORNERS, LINE_QUAD_STRIDE, MAX_INSTANCES_PER_STREAM, MAX_STREAM_RADIUS,
};
