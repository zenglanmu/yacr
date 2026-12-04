#![allow(unused_imports, unused_macros)]
use super::*;

/// Submit one coalesced instanced line run: `6` unit-quad vertices expanded once
/// per instance in `start..start + count` of `stream`.
///
/// `stream` is the instance buffer (slot 1); `quad` is the shared unit quad
/// `[0,1]^2` (slot 0), the same buffer the SDF conic path binds. Instances are
/// contiguous and in their original upload order, so the run reproduces exactly
/// the draw order the same batches would have had as individual draws.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_instance_run(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    unit: &wgpu::Buffer,
    stream: &wgpu::Buffer,
    bind_group: &wgpu::BindGroup,
    uniform_offset: u32,
    start: u32,
    count: u32,
    pipeline: &wgpu::RenderPipeline,
) {
    if count == 0 {
        return;
    }
    state.set_pipeline(pass, pipeline);
    state.set_bind_group0(pass, bind_group, uniform_offset);
    state.set_vertex_buffer(pass, 0, unit);
    state.set_vertex_buffer(pass, 1, stream);
    pass.draw(0..6, start..start + count);
}
/// Draw and clear a pending coalesced instanced run.
///
/// `pending` is `(stream index, first instance, one-past-last instance)`. Returns
/// whether a draw was issued (so the caller can count draw calls). Split out so
/// the frame path's three flush sites share one implementation.
#[allow(clippy::too_many_arguments)]
pub(crate) fn flush_pending_run(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    pending: &mut Option<(usize, u32, u32)>,
    uniforms: &UniformArena,
    stream_slots: &[u32],
    streams: &[InstanceStream],
    unit: &wgpu::Buffer,
    pipeline: &wgpu::RenderPipeline,
) -> bool {
    let Some((stream, start, end)) = pending.take() else {
        return false;
    };
    let (bind_group, offset) = uniforms.binding(stream_slots[stream] as usize);
    draw_instance_run(
        pass,
        state,
        unit,
        &streams[stream].buffer,
        bind_group,
        offset,
        start,
        end - start,
        pipeline,
    );
    true
}
/// Submit one coalesced SDF conic run: `6` unit-quad vertices expanded once per
/// instance in `start..start + count` of `stream`.
///
/// `stream` is the instance buffer (slot 1); `quad` is the shared unit quad
/// `[0,1]^2` (slot 0). Instances are contiguous and in original upload order, so
/// the run reproduces exactly the draw order the same batches would have had
/// individually.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_arc_instance_run(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    quad: &wgpu::Buffer,
    stream: &wgpu::Buffer,
    bind_group: &wgpu::BindGroup,
    uniform_offset: u32,
    start: u32,
    count: u32,
    pipeline: &wgpu::RenderPipeline,
) {
    if count == 0 {
        return;
    }
    state.set_pipeline(pass, pipeline);
    state.set_bind_group0(pass, bind_group, uniform_offset);
    state.set_vertex_buffer(pass, 0, quad);
    state.set_vertex_buffer(pass, 1, stream);
    pass.draw(0..6, start..start + count);
}
/// Draw and clear a pending coalesced SDF conic run.
///
/// `pending` is `(stream index, first instance, one-past-last instance)`. Returns
/// whether a draw was issued (so the caller can count draw calls).
#[allow(clippy::too_many_arguments)]
pub(crate) fn flush_pending_arc(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    pending: &mut Option<(usize, u32, u32)>,
    uniforms: &UniformArena,
    stream_slots: &[u32],
    streams: &[ArcStream],
    quad: &wgpu::Buffer,
    pipeline: &wgpu::RenderPipeline,
) -> bool {
    let Some((stream, start, end)) = pending.take() else {
        return false;
    };
    let (bind_group, offset) = uniforms.binding(stream_slots[stream] as usize);
    draw_arc_instance_run(
        pass,
        state,
        quad,
        &streams[stream].buffer,
        bind_group,
        offset,
        start,
        end - start,
        pipeline,
    );
    true
}
/// Draw and clear a pending merged-mesh run.
///
/// `pending` is `(chunk index, first triangle index, one-past-last index)` into
/// that chunk's index buffer. The chunk's `mirrored` flag selects the pipeline
/// (a merged chunk never spans both). Returns whether a draw was issued.
#[allow(clippy::too_many_arguments)]
pub(crate) fn flush_pending_mesh(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    pending: &mut Option<(usize, u32, u32)>,
    uniforms: &UniformArena,
    chunk_slots: &[u32],
    chunks: &[GpuMeshChunk],
    pipeline: &wgpu::RenderPipeline,
    pipeline_mirrored: &wgpu::RenderPipeline,
    shadow: &crate::shadow::ShadowFrame<'_>,
) -> bool {
    let Some((chunk, start, end)) = pending.take() else {
        return false;
    };
    if end <= start {
        return false;
    }
    let mesh = &chunks[chunk];
    debug_assert!(
        end <= mesh.index_count,
        "merged mesh run must stay inside its chunk's index buffer"
    );
    let (bind_group, offset) = uniforms.binding(chunk_slots[chunk] as usize);
    state.set_pipeline(
        pass,
        if mesh.mirrored {
            pipeline_mirrored
        } else {
            pipeline
        },
    );
    state.set_bind_group0(pass, bind_group, offset);
    let shadow_binding = shadow.binding_for_chunk(chunk);
    state.set_bind_group2_dynamic(pass, shadow_binding.0, shadow_binding.1);
    state.set_vertex_buffer(pass, 0, &mesh.vertex_buffer);
    state.set_index_buffer(pass, &mesh.index_buffer);
    pass.draw_indexed(start..end, 0, 0..1);
    true
}
/// Draw one whole merged-chunk LOD level once. Returns whether a draw was issued.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_mesh_chunk_lod(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    uniforms: &UniformArena,
    chunk_slots: &[u32],
    chunks: &[GpuMeshChunk],
    chunk: usize,
    level: u8,
    pipeline: &wgpu::RenderPipeline,
    pipeline_mirrored: &wgpu::RenderPipeline,
    shadow: &crate::shadow::ShadowFrame<'_>,
) -> bool {
    let Some(mesh) = chunks.get(chunk) else {
        return false;
    };
    let Some(level) = level
        .checked_sub(1)
        .and_then(|index| mesh.lod.as_ref()?.levels.get(index as usize))
    else {
        return false;
    };
    if level.index_count == 0 {
        return false;
    }
    let (bind_group, offset) = uniforms.binding(chunk_slots[chunk] as usize);
    state.set_pipeline(
        pass,
        if mesh.mirrored {
            pipeline_mirrored
        } else {
            pipeline
        },
    );
    state.set_bind_group0(pass, bind_group, offset);
    let shadow_binding = shadow.binding_for_chunk(chunk);
    state.set_bind_group2_dynamic(pass, shadow_binding.0, shadow_binding.1);
    state.set_vertex_buffer(pass, 0, &level.vertex_buffer);
    state.set_index_buffer(pass, &level.index_buffer);
    pass.draw_indexed(0..level.index_count, 0, 0..1);
    true
}

pub(crate) fn pack_positions(vectors: &[[f32; 3]]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(vectors.len() * 12);
    for v in vectors {
        bytes.extend_from_slice(&v[0].to_le_bytes());
        bytes.extend_from_slice(&v[1].to_le_bytes());
        bytes.extend_from_slice(&v[2].to_le_bytes());
    }
    bytes
}
/// PBR channel bits carried in `Camera.pbr_factors.w` (bitcast to `u32` by the
/// shader) for the `mesh_pbr` channel (ADR-0039 D6).
///
/// A clear bit means "this channel is disabled": the renderer binds the exact
/// multiplicative identity for its texture slot, so the sample is neutral. The
/// normal bit additionally requires a generated tangent frame — without one the
/// normal map is disabled and the tangent is never invented.
pub(crate) const PBR_CHANNEL_BASE_COLOUR: u32 = 1 << 0;
pub(crate) const PBR_CHANNEL_METALLIC_ROUGHNESS: u32 = 1 << 1;
pub(crate) const PBR_CHANNEL_NORMAL: u32 = 1 << 2;
pub(crate) const PBR_CHANNEL_EMISSIVE: u32 = 1 << 3;
pub(crate) const PBR_CHANNEL_OCCLUSION: u32 = 1 << 4;
/// The per-batch PBR payload of the shared uniform (ADR-0039 D6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PbrUniforms {
    /// Metallic factor in `[0, 1]`.
    pub(crate) metallic: f32,
    /// Roughness factor in `[0, 1]`.
    pub(crate) roughness: f32,
    /// Ambient-occlusion strength in `[0, 1]`.
    pub(crate) occlusion_strength: f32,
    /// [`PBR_CHANNEL_*`] bits of the channels the bind group actually supplies.
    pub(crate) channels: u32,
    /// **Linear** emissive RGB in `[0, 1]`.
    pub(crate) emissive: [f32; 3],
    /// Procedural image-based lighting (ADR-0044) for this frame
    /// (`camera.pbr_eye.w`). Defaults to the legacy `AMBIENT` floor.
    pub(crate) ibl: bool,
}
impl Default for PbrUniforms {
    fn default() -> Self {
        PbrUniforms {
            metallic: 0.0,
            roughness: 1.0,
            occlusion_strength: 0.0,
            channels: 0,
            emissive: [0.0, 0.0, 0.0],
            ibl: false,
        }
    }
}
/// Pack one per-batch uniform: `mat4x4<f32>` transform, `vec4<f32>` tint,
/// `vec4<u32> key_flags` (x = renderer pick key, y = [`INSTANCE_FLAG_*`] bits)
/// and `vec4<f32>` light (`rgb` = unit vector toward the light in world space,
/// `a` = the frame's light-background ink flag, see [`background_is_light`]).
///
/// `light` is a per-frame constant, but it travels in every slot because all
/// shaders share one uniform layout (see [`UNIFORM_STRUCT_BYTES`]). The PBR words
/// default to "no channel enabled" for every non-PBR slot.
///
/// Word-oriented so the byte layout is exactly what the shaders declare and does
/// not depend on the host's float representation or `bytemuck` alignment rules.
///
/// This wrapper writes **no fog** (words 40..47 stay zero, `enabled = 0`); the
/// frame's visible geometry uses [`uniform_bytes_fog`] so the fog words and the
/// camera position (the fog distance reference) travel together.
pub(crate) fn uniform_bytes(
    matrix: &[f32; 16],
    tint: [f32; 4],
    key_flags: [u32; 4],
    light: [f32; 4],
) -> [u8; UNIFORM_STRUCT_BYTES as usize] {
    uniform_bytes_pbr(
        matrix,
        tint,
        key_flags,
        light,
        PbrUniforms::default(),
        [0.0; 3],
        [0.0; 8],
    )
}
/// [`uniform_bytes`] plus the frame's fog: `fog` is `[r, g, b, enabled,
/// start, end, 0, 0]` and `camera_position` is the eye in the same vertex space
/// as the geometry (a stream's fixed-point origin already subtracted).
pub(crate) fn uniform_bytes_fog(
    matrix: &[f32; 16],
    tint: [f32; 4],
    key_flags: [u32; 4],
    light: [f32; 4],
    fog: [f32; 8],
    camera_position: [f32; 3],
) -> [u8; UNIFORM_STRUCT_BYTES as usize] {
    uniform_bytes_pbr(
        matrix,
        tint,
        key_flags,
        light,
        PbrUniforms::default(),
        camera_position,
        fog,
    )
}
/// [`uniform_bytes`] plus the PBR payload: the material factors, the linear
/// emissive term and the frame's camera position (the `mesh_pbr` view vector).
/// Every other shader reads only the leading 112 bytes.
pub(crate) fn uniform_bytes_pbr(
    matrix: &[f32; 16],
    tint: [f32; 4],
    key_flags: [u32; 4],
    light: [f32; 4],
    pbr: PbrUniforms,
    camera_position: [f32; 3],
    fog: [f32; 8],
) -> [u8; UNIFORM_STRUCT_BYTES as usize] {
    let mut words = [0u32; UNIFORM_STRUCT_BYTES as usize / 4];
    for (slot, value) in matrix.iter().enumerate() {
        words[slot] = value.to_bits();
    }
    for (slot, value) in tint.iter().enumerate() {
        words[16 + slot] = value.to_bits();
    }
    words[20..24].copy_from_slice(&key_flags);
    for (slot, value) in light.iter().enumerate() {
        words[24 + slot] = value.to_bits();
    }
    words[28] = pbr.metallic.to_bits();
    words[29] = pbr.roughness.to_bits();
    words[30] = pbr.occlusion_strength.to_bits();
    // Channel bits travel as an exactly-representable small `f32` so the whole
    // struct stays float-worded; the shader rounds back to `u32`.
    words[31] = (pbr.channels as f32).to_bits();
    words[32] = pbr.emissive[0].to_bits();
    words[33] = pbr.emissive[1].to_bits();
    words[34] = pbr.emissive[2].to_bits();
    words[35] = 0;
    words[36] = camera_position[0].to_bits();
    words[37] = camera_position[1].to_bits();
    words[38] = camera_position[2].to_bits();
    // Word 39 is `Camera.pbr_eye.w`, the frame's procedural-IBL flag (ADR-0044).
    words[39] = (if pbr.ibl { 1.0f32 } else { 0.0 }).to_bits();
    // Words 40..47: `Camera.fog_color` (rgb + enabled) and `Camera.fog_range`
    // (start, end, 0, 0). A fog-less frame writes zeros, which the shaders read
    // as `enabled == 0`.
    for (slot, value) in fog.iter().enumerate() {
        words[40 + slot] = value.to_bits();
    }
    let mut bytes = [0u8; UNIFORM_STRUCT_BYTES as usize];
    for (slot, word) in words.iter().enumerate() {
        bytes[slot * 4..slot * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    bytes
}
/// Sanitise a batch colour for the uniform: finite `[0, 1]` channels.///
/// Mirrors `cad_scene::sanitize_color` so a value that bypassed the scene cache
/// still cannot put a NaN into the shader.
/// The per-batch uniform for `batch`.
///
/// A non-PBR batch is exactly [`uniform_bytes`] (the PBR words stay at their
/// neutral defaults). A PBR batch adds its material (ADR-0039 D6): the scalar
/// factors, the [`PBR_CHANNEL_*`] bits of the channels its bind group supplies,
/// the linear emissive term, and the camera position expressed in the batch's own
/// vertex space (`batch.origin` is already folded into `matrix`, so
/// `eye - position` is the view vector in that space).
///
/// The normal-map bit additionally requires a generated tangent frame
/// ([`GpuBatch::has_tangents`]); without one the channel is disabled rather than
/// evaluated against an invented tangent.
///
/// `ibl` is the frame's procedural-IBL switch (ADR-0044) and travels in
/// `Camera.pbr_eye.w`; it is per-frame renderer state, not a batch property.
#[allow(clippy::too_many_arguments)]
pub(crate) fn batch_uniform(
    batch: &GpuBatch,
    matrix: &[f32; 16],
    tint: [f32; 4],
    key_flags: [u32; 4],
    light: [f32; 4],
    camera_position: [f32; 3],
    ibl: bool,
    fog: [f32; 8],
) -> [u8; UNIFORM_STRUCT_BYTES as usize] {
    let eye = [
        camera_position[0] - batch.origin[0],
        camera_position[1] - batch.origin[1],
        camera_position[2] - batch.origin[2],
    ];
    let Some(pbr) = &batch.pbr else {
        return uniform_bytes_fog(matrix, tint, key_flags, light, fog, eye);
    };
    let mut channels = 0;
    if batch.texture.is_some() {
        channels |= PBR_CHANNEL_BASE_COLOUR;
    }
    if pbr.metallic_roughness.is_some() {
        channels |= PBR_CHANNEL_METALLIC_ROUGHNESS;
    }
    if pbr.normal.is_some() && batch.has_tangents {
        channels |= PBR_CHANNEL_NORMAL;
    }
    if pbr.emissive_texture.is_some() {
        channels |= PBR_CHANNEL_EMISSIVE;
    }
    if pbr.occlusion.is_some() {
        channels |= PBR_CHANNEL_OCCLUSION;
    }
    uniform_bytes_pbr(
        matrix,
        tint,
        key_flags,
        light,
        PbrUniforms {
            metallic: pbr.metallic,
            roughness: pbr.roughness,
            occlusion_strength: pbr.occlusion_strength,
            channels,
            emissive: pbr.emissive,
            ibl,
        },
        eye,
        fog,
    )
}
pub(crate) fn renderer_color(color: [f32; 3]) -> [f32; 3] {
    let channel = |c: f32| {
        if c.is_finite() {
            c.clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    [channel(color[0]), channel(color[1]), channel(color[2])]
}
