#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn position_only_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: 12,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3],
    }
}
pub(crate) fn mesh_vertex_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: 12,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![0 => Float32x3],
    }
}
/// Per-vertex normals travel in their own vertex buffer (slot 1, see
/// `draw_batch`). `mesh.wgsl` reads them at `@location(1)`, so the pipeline must
/// declare this layout too or `create_render_pipeline` fails validation with
/// "Location[1] ... is not provided by the previous stage outputs".
pub(crate) fn mesh_normal_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: 12,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![1 => Float32x3],
    }
}
/// Per-vertex colours travel in their own vertex buffer (slot 2, see
/// `draw_batch`). The buffer is always present for a mesh — white when the
/// batch has no gradient — so `mesh.wgsl`'s `@location(2)` is always supplied.
pub(crate) fn mesh_color_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: 12,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![2 => Float32x3],
    }
}
/// Per-vertex UV0 travels in its own vertex buffer (slot 3), and **only** for a
/// batch that carries a base-colour texture (ADR-0038 D9).
///
/// The untextured `mesh` pipelines deliberately keep their three-buffer layout:
/// a batch without a texture uploads no UV buffer and is drawn through exactly
/// the same pipeline state as before this feature existed.
pub(crate) fn mesh_uv_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: 8,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![3 => Float32x2],
    }
}
/// The packed bytes of a batch's UV0 stream (`Float32x2` per vertex; 8 bytes).
pub(crate) fn pack_uvs(uvs: &[[f32; 2]]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(uvs.len() * 8);
    for uv in uvs {
        bytes.extend_from_slice(&uv[0].to_le_bytes());
        bytes.extend_from_slice(&uv[1].to_le_bytes());
    }
    bytes
}
/// Per-vertex tangent frame travels in its own vertex buffer (slot 4), and
/// **only** for a PBR batch that needs one: the `mesh_pbr` pipeline's full
/// variant (ADR-0039 D6).
///
/// `Float32x4`: `xyz` is the unit tangent, `w` the bitangent handedness
/// (`+1`/`-1`) so the shader can rebuild `B = cross(N, T) * w` without a second
/// attribute.
pub(crate) fn mesh_tangent_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: u64::from(cad_scene::TANGENT_STRIDE),
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &wgpu::vertex_attr_array![4 => Float32x4],
    }
}
/// The packed bytes of a batch's tangent stream (`Float32x4` per vertex).
pub(crate) fn pack_tangents(tangents: &[[f32; 4]]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(tangents.len() * 16);
    for tangent in tangents {
        for component in tangent {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    bytes
}
/// A normal shorter than this is degenerate; stored normals are expected to be
/// ~unit length, so this is an absolute floor, not a scale-relative one.
pub(crate) const NORMAL_LENGTH_EPSILON: f32 = 1e-8;
/// Absolute UV-area floor, relative to the mesh's **squared UV extent**.
///
/// `f32` UVs quantise at ~1e-7 of their own magnitude, so a UV triangle area
/// below `1e-12 · extent²` is subtraction noise from the determinant, not a
/// parameterisation. Making it relative keeps the test honest for a mesh whose
/// UVs are in millimetres and for one in the unit square.
pub(crate) const UV_AREA_RELATIVE_EPSILON: f32 = 1e-12;
/// Largest `|det(duv1, duv2)| / (|duv1| · |duv2|)` — the sine of the angle
/// between the two UV edges — a triangle may have and still be usable.
///
/// Below it the two UV edges are numerically collinear: the gradient solve would
/// divide by rounding noise and produce a huge, meaningless direction.
pub(crate) const UV_SLIVER_SINE: f32 = 1e-6;
/// A vertex's accumulated tangent counts as **cancelled out** when the part
/// orthogonal to its normal is below this fraction of the strongest
/// single-triangle tangent the vertex received. Relative, so it tracks mesh
/// scale; far above the `f32` accumulation noise (~n · 6e-8 of the summands) and
/// far below any real area-weighted average.
pub(crate) const TANGENT_CANCEL_RATIO: f32 = 1e-5;
/// A raw tangent whose orthogonal component is below this fraction of its own
/// length is (numerically) parallel to the normal and carries no direction.
pub(crate) const TANGENT_PARALLEL_RATIO: f32 = 1e-6;
/// Generate one tangent frame per vertex from positions + UV0 + triangles.
///
/// The domain stores **no** tangents (glTF's `TANGENT` accessor is not imported),
/// so they are derived here at pack time with a MikkTSpace-style simplification:
///
/// 1. per triangle, solve the UV gradient for a tangent and bitangent and
///    accumulate both on each of its three vertices. A **UV-degenerate**
///    triangle — zero UV area at `f32` precision ([`UV_AREA_RELATIVE_EPSILON`])
///    or two numerically collinear UV edges ([`UV_SLIVER_SINE`]) — is **skipped**
///    and contributes nothing. Skipping is not inventing: that triangle holds no
///    UV gradient to read, so the frame is built only from the triangles that do
///    have one. A sliver triangle is extremely common in game assets, and
///    refusing the whole batch for it used to cost the asset its whole normal
///    map;
/// 2. per vertex, remove the normal component of the accumulated tangent and
///    normalise it. When the accumulation **cancels** (see
///    [`TANGENT_CANCEL_RATIO`]), the frame falls back to the **largest-magnitude
///    single-triangle tangent that vertex actually received** — still a real
///    triangle's tangent, with that triangle's bitangent deciding `w`; never a
///    fabricated direction;
/// 3. a vertex whose triangles were *all* UV-degenerate received no UV gradient
///    at all. Its frame is inherited from a vertex at the **identical** stored
///    position (exact `f32` bit pattern: a UV-seam duplicate, i.e. the same
///    surface point on another chart) that did resolve, re-orthonormalised
///    against this vertex's normal and keeping the donor chart's handedness.
///    That is again a real measured tangent at the same point, not an invented
///    one;
/// 4. `w` is the handedness `sign(dot(cross(N, T), B))`, `+1` when the frame
///    degenerates to zero.
///
/// `None` means the batch has **no usable tangent frame**: a structural mismatch
/// (UV0/normal stream not exactly one entry per vertex, no triangles, an
/// out-of-range index, a zero-length normal), or **any** vertex still without a
/// resolved frame — it has no non-degenerate triangle and no coincident vertex
/// to inherit from. A per-vertex attribute cannot be partial, so one undetermined
/// vertex refuses the batch. The caller must then treat the normal-map channel as
/// absent and record `render.pbr.tangent_unavailable` — a tangent is **never**
/// invented (ADR-0039 D6).
pub(crate) fn generate_tangents(
    vertices: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[[u32; 3]],
) -> Option<Vec<[f32; 4]>> {
    if vertices.is_empty()
        || uvs.len() != vertices.len()
        || normals.len() != vertices.len()
        || indices.is_empty()
    {
        return None;
    }
    let mut unit_normals = Vec::with_capacity(normals.len());
    for normal in normals {
        unit_normals.push(tangent_unit(*normal)?);
    }
    let area_floor = uv_area_floor(uvs);
    let mut tangent_accum = vec![[0.0f32; 3]; vertices.len()];
    let mut bitangent_accum = vec![[0.0f32; 3]; vertices.len()];
    // Per vertex: the strongest single-triangle tangent it actually received
    // (largest raw magnitude) with that triangle's bitangent, plus that
    // magnitude as the scale reference for the cancellation test.
    let mut strongest: Vec<Option<([f32; 3], [f32; 3])>> = vec![None; vertices.len()];
    let mut strongest_length = vec![0.0f32; vertices.len()];
    for triangle in indices {
        let [i0, i1, i2] = triangle.map(|index| index as usize);
        if i0 >= vertices.len() || i1 >= vertices.len() || i2 >= vertices.len() {
            return None;
        }
        let p0 = vertices[i0];
        let p1 = vertices[i1];
        let p2 = vertices[i2];
        let uv0 = uvs[i0];
        let uv1 = uvs[i1];
        let uv2 = uvs[i2];
        let edge1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let edge2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let duv1 = [uv1[0] - uv0[0], uv1[1] - uv0[1]];
        let duv2 = [uv2[0] - uv0[0], uv2[1] - uv0[1]];
        let determinant = duv1[0] * duv2[1] - duv2[0] * duv1[1];
        // `|det| / (|duv1|·|duv2|)` is `sin` of the angle between the UV edges,
        // so the sliver test is scale-free; the area floor covers the case where
        // both edges are short enough that their determinant is pure noise.
        let edge_product = (duv1[0] * duv1[0] + duv1[1] * duv1[1]).sqrt()
            * (duv2[0] * duv2[0] + duv2[1] * duv2[1]).sqrt();
        if !determinant.is_finite()
            || !edge_product.is_finite()
            || determinant.abs() <= area_floor.max(UV_SLIVER_SINE * edge_product)
        {
            continue;
        }
        let reciprocal = 1.0 / determinant;
        let tangent = [
            (edge1[0] * duv2[1] - edge2[0] * duv1[1]) * reciprocal,
            (edge1[1] * duv2[1] - edge2[1] * duv1[1]) * reciprocal,
            (edge1[2] * duv2[1] - edge2[2] * duv1[1]) * reciprocal,
        ];
        let bitangent = [
            (edge2[0] * duv1[0] - edge1[0] * duv2[0]) * reciprocal,
            (edge2[1] * duv1[0] - edge1[1] * duv2[0]) * reciprocal,
            (edge2[2] * duv1[0] - edge1[2] * duv2[0]) * reciprocal,
        ];
        if !tangent.iter().all(|value| value.is_finite())
            || !bitangent.iter().all(|value| value.is_finite())
        {
            // A non-finite vertex/UV stream is refused by the upload gate before
            // this point; a triangle that still lands here contributes nothing
            // instead of poisoning every vertex it touches.
            continue;
        }
        let magnitude = tangent_length(tangent);
        for index in [i0, i1, i2] {
            for axis in 0..3 {
                tangent_accum[index][axis] += tangent[axis];
                bitangent_accum[index][axis] += bitangent[axis];
            }
            if magnitude > strongest_length[index] {
                strongest_length[index] = magnitude;
                strongest[index] = Some((tangent, bitangent));
            }
        }
    }
    let mut frames: Vec<Option<[f32; 4]>> = Vec::with_capacity(vertices.len());
    for index in 0..vertices.len() {
        let normal = unit_normals[index];
        let accumulated = tangent_accum[index];
        // Only average when the average still carries a direction: compare the
        // part of the sum that remains orthogonal to the normal (a sum that is
        // mostly along the normal has no tangent direction) against the strongest
        // real contribution, so the ratio tracks mesh scale. Below it the sum is
        // cancellation noise and the strongest real triangle tangent is the
        // honest answer.
        let mut frame = None;
        if orthogonal_length(normal, accumulated) > TANGENT_CANCEL_RATIO * strongest_length[index] {
            frame = tangent_frame(normal, accumulated, bitangent_accum[index]);
        }
        if frame.is_none() {
            if let Some((tangent, bitangent)) = strongest[index] {
                frame = tangent_frame(normal, tangent, bitangent);
            }
        }
        frames.push(frame);
    }
    // Vertices whose triangles were all skipped: inherit the frame of a vertex
    // at the *identical* stored position (a UV-seam duplicate of the same
    // surface point). Exact bit equality only — no tolerance is guessed.
    let mut by_position: std::collections::HashMap<[u32; 3], usize> =
        std::collections::HashMap::new();
    for (index, frame) in frames.iter().enumerate() {
        if frame.is_some() {
            by_position
                .entry(position_bits(vertices[index]))
                .or_insert(index);
        }
    }
    for index in 0..frames.len() {
        if frames[index].is_some() {
            continue;
        }
        let Some(&donor) = by_position.get(&position_bits(vertices[index])) else {
            continue;
        };
        let Some(donor_frame) = frames[donor] else {
            continue;
        };
        let donor_normal = unit_normals[donor];
        let donor_tangent = [donor_frame[0], donor_frame[1], donor_frame[2]];
        // Rebuild the donor's bitangent from its stored handedness so the
        // inherited frame keeps that chart's orientation.
        let donor_bitangent = tangent_cross(donor_normal, donor_tangent);
        let donor_bitangent = [
            donor_bitangent[0] * donor_frame[3],
            donor_bitangent[1] * donor_frame[3],
            donor_bitangent[2] * donor_frame[3],
        ];
        frames[index] = tangent_frame(unit_normals[index], donor_tangent, donor_bitangent);
    }
    let mut tangents = Vec::with_capacity(vertices.len());
    for frame in frames {
        tangents.push(frame?);
    }
    Some(tangents)
}
/// Absolute UV-area floor for one mesh's parameterisation: [`UV_AREA_RELATIVE_EPSILON`]
/// times the squared UV extent (the larger side of the UV bounding box).
pub(crate) fn uv_area_floor(uvs: &[[f32; 2]]) -> f32 {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for uv in uvs {
        for axis in 0..2 {
            min[axis] = min[axis].min(uv[axis]);
            max[axis] = max[axis].max(uv[axis]);
        }
    }
    let extent = (max[0] - min[0]).max(max[1] - min[1]);
    if !extent.is_finite() || extent <= 0.0 {
        return 0.0;
    }
    UV_AREA_RELATIVE_EPSILON * extent * extent
}
/// Orthonormalise `raw_tangent` against the unit `normal` and derive the
/// handedness from `raw_bitangent`.
///
/// `None` when the raw tangent is zero, non-finite, or (numerically) parallel to
/// the normal: it then carries no usable direction in the tangent plane.
pub(crate) fn tangent_frame(
    normal: [f32; 3],
    raw_tangent: [f32; 3],
    raw_bitangent: [f32; 3],
) -> Option<[f32; 4]> {
    let raw_length = tangent_length(raw_tangent);
    if !raw_length.is_finite() || raw_length <= 0.0 {
        return None;
    }
    // Gram-Schmidt: remove the normal component, then normalise.
    let projection = tangent_dot(raw_tangent, normal);
    let orthogonal = [
        raw_tangent[0] - normal[0] * projection,
        raw_tangent[1] - normal[1] * projection,
        raw_tangent[2] - normal[2] * projection,
    ];
    let length = tangent_length(orthogonal);
    if !length.is_finite() || length <= TANGENT_PARALLEL_RATIO * raw_length {
        return None;
    }
    let tangent = [
        orthogonal[0] / length,
        orthogonal[1] / length,
        orthogonal[2] / length,
    ];
    // `cross(N, T)` points along +B when w = +1. A zero bitangent (no
    // information) keeps +1.
    let cross = tangent_cross(normal, tangent);
    let w = if tangent_dot(cross, raw_bitangent) < 0.0 {
        -1.0
    } else {
        1.0
    };
    Some([tangent[0], tangent[1], tangent[2], w])
}
/// `value` scaled to unit length, or `None` when it is degenerate.
pub(crate) fn tangent_unit(value: [f32; 3]) -> Option<[f32; 3]> {
    let length = tangent_length(value);
    if !length.is_finite() || length <= NORMAL_LENGTH_EPSILON {
        return None;
    }
    Some([value[0] / length, value[1] / length, value[2] / length])
}
/// Length of the part of `raw` orthogonal to the unit `normal`.
pub(crate) fn orthogonal_length(normal: [f32; 3], raw: [f32; 3]) -> f32 {
    let projection = tangent_dot(raw, normal);
    tangent_length([
        raw[0] - normal[0] * projection,
        raw[1] - normal[1] * projection,
        raw[2] - normal[2] * projection,
    ])
}
pub(crate) fn tangent_length(value: [f32; 3]) -> f32 {
    (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt()
}
pub(crate) fn tangent_dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn tangent_cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
/// Exact bit pattern of a stored position: the key for "the same surface point"
/// (`+0.0` and `-0.0` are folded together so a seam duplicate is still found).
pub(crate) fn position_bits(position: [f32; 3]) -> [u32; 3] {
    position.map(|value| {
        if value == 0.0 {
            0.0f32.to_bits()
        } else {
            value.to_bits()
        }
    })
}

// ---------------------------------------------------------------------------
// Flat-merged mesh runs ("entity = data", second slice)
// ---------------------------------------------------------------------------
//
// The second dominant draw class on real scenes is the tessellated glyph mesh
// (`MeshWithoutEdgeOverlay`): thousands of small opaque triangle lists, one draw
// each. Instead of one draw per batch, adjacent same-pipeline opaque `Mesh`
// batches are concatenated into one static vertex buffer at upload and drawn as
// one indexed draw. The per-batch uniform tint is baked into the per-vertex
// colour (see `shaders/mesh_merged.wgsl`); that is mathematically equal to the
// legacy per-pixel product but only **bit**-equal for a constant-colour mesh or a
// white tint, because a varying colour re-associates the f32 product (fenced by
// a tolerance pixel test, not byte-identity). A per-vertex `entity_flags`
// attribute carries the low 32 bits of the source `EntityId` (from the batch's
// first source) so a later picking phase can resolve fragments; the legacy
// per-batch draw carried no explicit pick key. The layout is WebGL2-safe: one
// interleaved buffer of plain vertex attributes, no vertex-stage storage buffer.
