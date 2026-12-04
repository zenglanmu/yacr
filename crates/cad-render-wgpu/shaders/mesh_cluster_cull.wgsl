// ADR-0114 P4: native GPU cluster frustum culling for large-mesh LOD levels.
//
// One invocation per ~128-triangle cluster. A cluster is written to the indirect
// draw list only when its bounding sphere survives every frustum plane. The
// count buffer is reset by the CPU before the dispatch; the render pass reads it
// with `multi_draw_indexed_indirect_count`, so no readback is involved.
//
// This is frustum culling only: no HZB occlusion, no visibility buffer and no
// software rasterizer. A carrier without compute/multi-draw draws the whole
// selected level (the CPU fallback), never a silently different image.

struct Cluster {
    // xyz = local-space sphere center; w = radius.
    center: vec4<f32>,
    // x = first index, y = index count (3 per triangle).
    range: vec4<u32>,
};

struct DrawIndexedIndirect {
    index_count: u32,
    instance_count: u32,
    first_index: u32,
    base_vertex: i32,
    first_instance: u32,
};

@group(0) @binding(0) var<storage, read> clusters: array<Cluster>;
@group(0) @binding(1) var<storage, read_write> args: array<DrawIndexedIndirect>;
@group(0) @binding(2) var<storage, read_write> visible_count: atomic<u32>;
@group(0) @binding(3) var<uniform> planes: array<vec4<f32>, 6>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let index = gid.x;
    if (index >= arrayLength(&clusters)) {
        return;
    }
    let cluster = clusters[index];
    let radius = cluster.center.w;
    for (var plane_index = 0u; plane_index < 6u; plane_index = plane_index + 1u) {
        let plane = planes[plane_index];
        // The last two ortho planes are (0,0,0,1), i.e. always satisfied.
        if (dot(plane.xyz, cluster.center.xyz) + plane.w < -radius) {
            return;
        }
    }
    let slot = atomicAdd(&visible_count, 1u);
    if (slot >= arrayLength(&args)) {
        return;
    }
    args[slot] = DrawIndexedIndirect(
        cluster.range.y,
        1u,
        cluster.range.x,
        0,
        0u,
    );
}
