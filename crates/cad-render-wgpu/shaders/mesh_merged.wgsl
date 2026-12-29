// Merged-mesh pipeline (triangle list, depth tested, back-face culled).
//
// Used only by flat-merged mesh runs (see `build_mesh_chunks`): several adjacent
// same-pipeline opaque `Mesh` batches are concatenated into one static vertex
// buffer and drawn as a single indexed draw, so the dominant glyph-mesh draw
// class collapses. The shading body is byte-for-byte the same expression as
// `mesh.wgsl`; only the vertex input differs.
//
// Two things make the merged draw equivalent to the per-batch draws it replaces:
//
// * the per-batch constant tint is *baked* into the per-vertex colour at upload
//   (`tint.rgb * vertex_colour`, an f32 product), and the shared uniform tint is
//   written as opaque white, so `camera.tint.rgb * in.color` reproduces the
//   per-batch product. This is mathematically identical to the legacy per-pixel
//   `tint * colour`, but **not bit-identical in general**: the legacy shader
//   evaluates `tint.rgb * interpolate(colour)` per fragment while this evaluates
//   `interpolate(tint.rgb * colour)`. When the per-vertex colours vary across a
//   triangle (a gradient / HATCH ramp) and the tint is not white, the two orders
//   re-associate the f32 product and can round differently. Byte-identity is
//   therefore claimed only for a constant-colour mesh (the interpolated colour
//   is then exact and `1.0 * x == x`) or a white tint; a varying-colour ramp is
//   fenced by a pixel test with a documented tolerance (it is byte-identical on
//   the reference adapter, but that is empirical, not a guarantee);
// * the merged run only ever contains opaque batches (`alpha` clamps to exactly
//   `1.0`), so a single `tint.a` is correct for every member.
//
// `entity_flags.x` is the owning batch's renderer pick key (see `PickTable`),
// passed to the fragment stage flat and read by the selection-flags block
// (group 1). With `flags_ctl.enabled == 0` (default) the output is exactly the
// pre-flags output. The legacy per-batch uniform never carried a pick key.
//
// Kept in sync with `MESH_MERGED_SHADER` in `src/plan.rs` via `include_str!`.

struct Camera {
    transform: mat4x4<f32>,
    // rgb = constant per-batch colour (white for a merged chunk, whose colour is
    // baked per vertex); a = constant per-batch alpha (1.0 for merged chunks).
    tint: vec4<f32>,
    // x = renderer pick key (unused: the per-vertex key wins), y = flags.
    key_flags: vec4<u32>,
    // rgb = unit vector toward the light, in world space (the same space as
    // `world_normal`); a = 1 when the frame's clear colour is light (the
    // ink-flip flag, see `background_is_light`), else 0. It is a per-frame camera property: the
    // 2D view keeps world +Z, the 3D view uses the reversed view direction.
    light: vec4<f32>,
    // Words 28..39 are the PBR payload this shader does not read; the array
    // keeps the explicit uniform offsets so `fog_*` lands at words 40..47.
    pbr_words: array<vec4<f32>, 3>,
    // rgb = fog colour, a = 1 when fog is enabled for this frame.
    fog_color: vec4<f32>,
    // x = start distance, y = end distance (model units), z/w unused.
    fog_range: vec4<f32>,
};
@group(0) @binding(0) var<uniform> camera: Camera;

// --- selection flags (group 1) ---------------------------------------------
struct FlagsCtl {
    enabled: u32,
    // Texels per row; the key is addressed as (key % width, key / width).
    width: u32,
    _pad0: u32,
    _pad1: u32,
};
@group(1) @binding(0) var flags_table: texture_2d<u32>;
@group(1) @binding(1) var<uniform> flags_ctl: FlagsCtl;

const FLAG_SELECTED: u32 = 1u;
const FLAG_HOVERED: u32 = 2u;
const FLAG_HIDDEN: u32 = 4u;
// Mechanical placeholder tints so the toggle is observable; the final selection
// visual system is owned by the follow-up UI slice.
const SELECTED_TINT: vec3<f32> = vec3<f32>(1.0, 0.55, 0.12);
const HOVERED_TINT: vec3<f32> = vec3<f32>(0.30, 0.85, 1.0);

fn flag_bits(key: u32) -> u32 {
    let k = i32(key);
    let w = i32(flags_ctl.width);
    let xy = vec2<i32>(k % w, k / w);
    return textureLoad(flags_table, xy, 0).r;
}

fn flag_tint(color: vec4<f32>, key: u32) -> vec4<f32> {
    if (flags_ctl.enabled == 0u) {
        return color;
    }
    let bits = flag_bits(key);
    if ((bits & FLAG_SELECTED) != 0u) {
        return vec4<f32>(SELECTED_TINT, color.a);
    }
    if ((bits & FLAG_HOVERED) != 0u) {
        return vec4<f32>(HOVERED_TINT, color.a);
    }
    return color;
}

// --- cast shadows (group 2) -------------------------------------------------
// Same 80-byte per-object shadow uniform and 3×3 comparison PCF as `mesh.wgsl`;
// `local` is the stored chunk-local position (the matrix folds the chunk origin
// in). With cast shadows off `params.z` is 0 and the factor is exactly 1.0, so
// the merged path stays byte-identical to its pre-shadow output.
struct ShadowUniform {
    light_view_proj: mat4x4<f32>,
    params: vec4<f32>,
};
@group(2) @binding(0) var<uniform> shadow: ShadowUniform;
@group(2) @binding(1) var shadow_map: texture_depth_2d;
@group(2) @binding(2) var shadow_sampler: sampler_comparison;

fn shadow_factor(local: vec3<f32>) -> f32 {
    if (shadow.params.z < 0.5) {
        return 1.0;
    }
    let clip = shadow.light_view_proj * vec4<f32>(local, 1.0);
    if (clip.w <= 0.0) {
        return 1.0;
    }
    let ndc = clip.xyz / clip.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let texel = shadow.params.xy;
    let reference = ndc.z - 0.0008;
    var lit = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel;
            lit = lit + textureSampleCompare(shadow_map, shadow_sampler, uv + offset, reference);
        }
    }
    return lit / 9.0;
}

struct VsOut {
    @builtin(position) position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    // The pick key is an integer, so it must be passed flat.
    @location(2) @interpolate(flat) key: u32,
    @location(3) world_position: vec3<f32>,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    // [0] = the batch's renderer pick key; [1] = its INSTANCE_FLAG_* bits.
    @location(3) entity_flags: vec2<u32>,
) -> VsOut {
    var out: VsOut;
    out.position = camera.transform * vec4<f32>(position, 1.0);
    out.world_normal = normal;
    out.color = color;
    out.key = entity_flags.x;
    out.world_position = position;
    return out;
}

// --- light-background ink flip ---------------------------------------------
// `camera.light.a` is the frame's light-background flag (1 when the canvas
// clear colour is light; see `background_is_light`). Only *near-white* ink —
// every channel at least 0.75 — is flipped to black, so default ACI-7 geometry
// stays visible on a white theme. Saturated colours are deliberately untouched:
// e.g. yellow ink stays yellow and may be unreadable on white (explicit
// limitation). Pick/mask/image shaders never apply this transform.
fn ink_for_background(rgb: vec3<f32>) -> vec3<f32> {
    if (camera.light.a > 0.5 && min(rgb.r, min(rgb.g, rgb.b)) >= 0.75) {
        return vec3<f32>(0.0);
    }
    return rgb;
}

// Near-white *surface* ink on a light background is remapped to a dark neutral
// value *before* lighting (same rule as `mesh.wgsl`): flipping the
// post-lighting colour would only catch fully lit facets and leave a solid's
// sides near-white. Dark backgrounds and all other colours are untouched.
const LIGHT_BACKGROUND_SURFACE_SCALE: f32 = 0.2;

fn surface_for_background(base: vec3<f32>) -> vec3<f32> {
    if (camera.light.a > 0.5 && min(base.r, min(base.g, base.b)) >= 0.75) {
        return base * LIGHT_BACKGROUND_SURFACE_SCALE;
    }
    return base;
}


// Distance fog (SketchUp's Fog): blend toward `camera.fog_color.rgb` as the
// fragment's distance from the eye goes from `start` to `end`. The eye rides
// `pbr_words[2].xyz` in the same vertex space as `world`. `enabled` is 0 for an
// unfogged frame, so the branch costs one uniform read.
fn fog_mix(color: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    if (camera.fog_color.a < 0.5) {
        return color;
    }
    let start = camera.fog_range.x;
    let end = max(camera.fog_range.y, start + 1e-3);
    let t = clamp((distance(world, camera.pbr_words[2].xyz) - start) / (end - start), 0.0, 1.0);
    return mix(color, camera.fog_color.rgb, t);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    // Same display-convention diffuse term as `mesh.wgsl`: `camera.light.rgb` is
    // the frame's unit vector toward the light (2D: world +Z; 3D: the
    // camera-relative key light, offset from the view axis).
    let diffuse = max(dot(n, camera.light.xyz), 0.0);
    let base = surface_for_background(camera.tint.rgb * in.color);
    let shadow = shadow_factor(in.world_position);
    let lit = base * (0.25 + 0.75 * diffuse * shadow);
    if (flags_ctl.enabled != 0u && (flag_bits(in.key) & FLAG_HIDDEN) != 0u) {
        discard;
    }
    let shaded = flag_tint(vec4<f32>(lit, camera.tint.a), in.key);
    return vec4<f32>(fog_mix(ink_for_background(shaded.rgb), in.world_position), shaded.a);
}
