// Shadow-map depth pass (native wgpu backend only).
//
// One draw per mesh batch/chunk, with the batch's `light_view_proj * T(origin)`
// bound through group 0's dynamic offset. There is deliberately **no fragment
// stage**: the pass writes depth into a single 2048×2048 `Depth32Float` map and
// the visible mesh shaders sample it with a 3×3 comparison PCF. Lines, images,
// masks, overlays and the id/pick pass are not part of this pass.
//
// The vertex input is only `@location(0)` (the stored local position). The two
// pipelines that use this shader declare either the per-batch position layout
// (12-byte stride) or the merged-mesh interleaved layout (44-byte stride); the
// extra merged attributes are ignored by this shader.
//
// Kept in sync with `SHADOW_SHADER` in `src/plan/shaders.rs` via `include_str!`.

struct ShadowUniform {
    // Local space → light clip space for this batch/chunk.
    light_view_proj: mat4x4<f32>,
    // x/y = 1/shadow-map width,height; z = 1 when the cast pass is live.
    params: vec4<f32>,
};
@group(0) @binding(0) var<uniform> shadow: ShadowUniform;

@vertex
fn vs_main(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return shadow.light_view_proj * vec4<f32>(position, 1.0);
}
