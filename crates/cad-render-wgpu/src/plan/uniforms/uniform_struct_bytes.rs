#![allow(unused_imports, unused_macros)]
use super::*;

/// Bytes of the per-batch uniform struct: `mat4x4<f32>` (64) + `vec4<f32>` tint
/// (16) + `vec4<u32>` key_flags (16) + `vec4<f32>` light (16) + the three PBR
/// words below (48) in
/// `shaders/{line,mesh,image,line_instanced,mesh_merged,mesh_pbr}.wgsl`.
/// `key_flags.x` is
/// the batch's renderer pick key and `.y` its [`INSTANCE_FLAG_*`] bitfield;
/// `light.rgb` is the frame's unit vector *toward* the light in world space and
/// `light.a` is the frame's **light-background** flag (`1` when the clear colour
/// is light, see [`background_is_light`]; `0` otherwise — the ink-flip flag the
/// colour shaders read). The uniform is 16-byte aligned, so the struct is 160
/// bytes.
///
/// The three trailing words are the ADR-0039 PBR channel payload (factors,
/// linear emissive, and the frame's camera position for the view vector). They
/// are part of the **shared** layout — like `light`, which only a subset of
/// shaders reads — so a per-batch uniform stays one slot on one page and needs no
/// second arena. Every other shader declares the shorter prefix, which is valid
/// for a uniform binding at least as large as the declared struct.
pub(crate) const UNIFORM_STRUCT_BYTES: u32 = 192;
/// Bytes of the selection-flags control uniform (`enabled` + row width + two
/// reserved words, 16-byte aligned for the uniform layout).
pub(crate) const FLAGS_CTL_BYTES: u32 = 16;
/// Texel format of the selection-flags table: one `u32` of bits per key, split
/// across the four `unorm8` channels. An integer format with `TEXTURE_BINDING`
/// on every tier, addressed with `textureLoad` (no sampler), so the layout stays
/// WebGL2-safe.
pub(crate) const FLAGS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Uint;
/// Hard ceiling on slots per uniform page. `max_uniform_buffer_binding_size` is
/// only 64 KiB by default, but an adapter may report far more; this keeps the
/// page buffer bounded regardless.
pub(crate) const MAX_UNIFORM_SLOTS_PER_PAGE: usize = 16_384;
/// Derive `(slot_size, slots_per_page)` for the shared uniform arena.
///
/// `slot_size` is the uniform struct rounded up to the device's
/// `min_uniform_buffer_offset_alignment`, because consecutive dynamic offsets
/// must be aligned. A page's total bytes are kept within
/// `max_uniform_buffer_binding_size`, so every page is a legal uniform binding
/// even where the limit is the WebGPU default 64 KiB (256 slots at 256 bytes).
///
/// Pure so it is unit-testable without a GPU.
pub(crate) fn uniform_layout_params(limits: &wgpu::Limits) -> (u32, usize) {
    // Uniform structs are 16-byte aligned in WGSL; never go below that even if
    // the platform reports a smaller offset alignment.
    let alignment = limits.min_uniform_buffer_offset_alignment.max(16);
    let slot_size = UNIFORM_STRUCT_BYTES.div_ceil(alignment) * alignment;
    let slots = (limits.max_uniform_buffer_binding_size / u64::from(slot_size))
        .clamp(1, MAX_UNIFORM_SLOTS_PER_PAGE as u64) as usize;
    (slot_size, slots)
}
/// Pure `(page, byte offset)` for uniform `slot`.
///
/// Split out so the multi-page/multi-buffer offset selection is tested without
/// a GPU.
pub(crate) fn slot_location(slot: usize, slots_per_page: usize, slot_size: u32) -> (usize, u32) {
    (
        slot / slots_per_page,
        (slot % slots_per_page) as u32 * slot_size,
    )
}
/// Per-frame count of render-pass state-setting calls actually issued.
///
/// The counters are incremented at the call site (never derived from batch
/// topology), so a frame's encode work is measured rather than inferred. When
/// [`EncodeState`] elides a redundant call the counter does not move, which is
/// how state-change dedup is proven to have happened.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EncodeTally {
    pub(crate) set_pipeline_calls: u64,
    pub(crate) set_bind_group_calls: u64,
    pub(crate) set_vertex_buffer_calls: u64,
    pub(crate) set_index_buffer_calls: u64,
}
/// Render-pass encode state for one frame: the per-call tally plus the last
/// bound pipeline/bind group/vertex/index handles.
///
/// The handles let a batch skip a redundant state-setting call when the
/// requested state already equals what is bound. Draw order is never changed:
/// only calls whose state is *identical* to the bound state are elided, so the
/// rendered result is byte-identical.
///
/// Note: wgpu-core already elides redundant `set_pipeline`/`set_bind_group`
/// internally (its pass tracks the current pipeline and bind groups), so this
/// outer dedup mostly saves our own call overhead there; `set_vertex_buffer`
/// and `set_index_buffer` are **not** deduped by wgpu-core, so those are the
/// calls this layer genuinely removes.
pub(crate) struct EncodeState {
    pub(crate) tally: EncodeTally,
    last_pipeline: Option<wgpu::RenderPipeline>,
    last_bind_group0: Option<wgpu::BindGroup>,
    last_bind_offset0: u32,
    last_bind_group2: Option<wgpu::BindGroup>,
    last_bind_offset2: u32,
    last_bind_group2_dynamic: bool,
    last_bind_group3: Option<wgpu::BindGroup>,
    /// Last bound buffer per vertex slot. Five slots cover every pipeline in
    /// this crate: 0 position (or the shared unit quad), 1 normal / instance
    /// stream, 2 colour, 3 UV0 (textured/PBR mesh), 4 tangent (PBR mesh).
    last_vertex: [Option<wgpu::Buffer>; 5],
    last_index: Option<wgpu::Buffer>,
}
impl EncodeState {
    pub(crate) fn new() -> Self {
        EncodeState {
            tally: EncodeTally::default(),
            last_pipeline: None,
            last_bind_group0: None,
            last_bind_offset0: u32::MAX,
            last_bind_group2: None,
            last_bind_offset2: u32::MAX,
            last_bind_group2_dynamic: false,
            last_bind_group3: None,
            last_vertex: [None, None, None, None, None],
            last_index: None,
        }
    }

    pub(crate) fn set_pipeline(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        pipeline: &wgpu::RenderPipeline,
    ) {
        // Skip when the identical pipeline is already bound. Draw order is not
        // changed; only a redundant state-setting call is elided.
        if self.last_pipeline.as_ref() == Some(pipeline) {
            return;
        }
        pass.set_pipeline(pipeline);
        self.last_pipeline = Some(pipeline.clone());
        self.tally.set_pipeline_calls += 1;
    }

    pub(crate) fn set_bind_group0(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        bind_group: &wgpu::BindGroup,
        offset: u32,
    ) {
        // Same bind group *and* dynamic offset: nothing to change.
        if self.last_bind_group0.as_ref() == Some(bind_group) && self.last_bind_offset0 == offset {
            return;
        }
        pass.set_bind_group(0, bind_group, &[offset]);
        self.last_bind_group0 = Some(bind_group.clone());
        self.last_bind_offset0 = offset;
        self.tally.set_bind_group_calls += 1;
    }

    /// Bind group 0 without a dynamic offset (the accelerated tier's shared
    /// pulled-camera uniform). Kept separate from [`EncodeState::set_bind_group0`]
    /// so the dynamic-offset dedup state cannot be confused by a static bind.
    pub(crate) fn set_bind_group0_static(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        bind_group: &wgpu::BindGroup,
    ) {
        if self.last_bind_group0.as_ref() == Some(bind_group) && self.last_bind_offset0 == 0 {
            return;
        }
        pass.set_bind_group(0, bind_group, &[]);
        self.last_bind_group0 = Some(bind_group.clone());
        self.last_bind_offset0 = 0;
        self.tally.set_bind_group_calls += 1;
    }

    /// Bind the sampled texture (group 2; group 1 is the selection-flags table).
    pub(crate) fn set_bind_group2(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        bind_group: &wgpu::BindGroup,
    ) {
        if self.last_bind_group2.as_ref() == Some(bind_group)
            && self.last_bind_offset2 == 0
            && !self.last_bind_group2_dynamic
        {
            return;
        }
        pass.set_bind_group(2, bind_group, &[]);
        self.last_bind_group2 = Some(bind_group.clone());
        self.last_bind_offset2 = 0;
        self.last_bind_group2_dynamic = false;
        self.tally.set_bind_group_calls += 1;
    }

    /// Bind group 2 with a dynamic offset (the per-object cast-shadow uniform).
    pub(crate) fn set_bind_group2_dynamic(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        bind_group: &wgpu::BindGroup,
        offset: u32,
    ) {
        if self.last_bind_group2.as_ref() == Some(bind_group)
            && self.last_bind_offset2 == offset
            && self.last_bind_group2_dynamic
        {
            return;
        }
        pass.set_bind_group(2, bind_group, &[offset]);
        self.last_bind_group2 = Some(bind_group.clone());
        self.last_bind_offset2 = offset;
        self.last_bind_group2_dynamic = true;
        self.tally.set_bind_group_calls += 1;
    }

    /// Bind the mesh material texture (group 3 of the textured/PBR pipelines;
    /// group 2 is the cast-shadow state).
    pub(crate) fn set_bind_group3(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        bind_group: &wgpu::BindGroup,
    ) {
        if self.last_bind_group3.as_ref() == Some(bind_group) {
            return;
        }
        pass.set_bind_group(3, bind_group, &[]);
        self.last_bind_group3 = Some(bind_group.clone());
        self.tally.set_bind_group_calls += 1;
    }

    pub(crate) fn set_vertex_buffer(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        slot: u32,
        buffer: &wgpu::Buffer,
    ) {
        let slot_index = slot as usize;
        if self.last_vertex[slot_index].as_ref() == Some(buffer) {
            return;
        }
        pass.set_vertex_buffer(slot, buffer.slice(..));
        self.last_vertex[slot_index] = Some(buffer.clone());
        self.tally.set_vertex_buffer_calls += 1;
    }

    pub(crate) fn set_index_buffer(
        &mut self,
        pass: &mut wgpu::RenderPass<'_>,
        buffer: &wgpu::Buffer,
    ) {
        if self.last_index.as_ref() == Some(buffer) {
            return;
        }
        pass.set_index_buffer(buffer.slice(..), wgpu::IndexFormat::Uint32);
        self.last_index = Some(buffer.clone());
        self.tally.set_index_buffer_calls += 1;
    }
}
/// Submit one batch, dispatching on its topology.
///
/// `bind_group`/`uniform_offset` are group 0's shared uniform page and this
/// batch's dynamic slot offset (see [`super::super::UniformArena`]).
///
/// The caller chooses the mesh pipeline (opaque vs transparent, mirrored vs
/// normal); line and `MeshEdges` topologies always use the line pipeline. A mesh
/// batch also draws its optional wireframe overlay.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_batch(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    batch: &GpuBatch,
    bind_group: &wgpu::BindGroup,
    uniform_offset: u32,
    line_pipeline: &wgpu::RenderPipeline,
    mesh_pipeline: &wgpu::RenderPipeline,
    shadow: Option<(&wgpu::BindGroup, u32)>,
    lod_level: u8,
) {
    match batch.topology {
        // Line geometry (`Lines` and `MeshEdges`) is uploaded pre-expanded into
        // anti-aliased triangle-list quads (see `expand_line_quads`); a batch with
        // no quads (fewer than two vertices) draws nothing.
        RenderTopology::Lines | RenderTopology::MeshEdges => {
            let Some(quads) = batch.line_quads.as_ref() else {
                return;
            };
            state.set_pipeline(pass, line_pipeline);
            state.set_bind_group0(pass, bind_group, uniform_offset);
            state.set_vertex_buffer(pass, 0, quads);
            pass.draw(0..batch.line_quad_count, 0..1);
        }
        RenderTopology::Mesh => {
            // ADR-0114 P3: an eligible large mesh may draw a simplified level.
            // Level 0 (or an out-of-range level) is the original mesh below.
            let lod = lod_level.checked_sub(1).and_then(|level| {
                batch
                    .lod
                    .as_ref()
                    .and_then(|lod| lod.levels.get(level as usize))
            });
            if let Some(level) = lod {
                state.set_pipeline(pass, mesh_pipeline);
                state.set_bind_group0(pass, bind_group, uniform_offset);
                if let Some((shadow_group, shadow_offset)) = shadow {
                    state.set_bind_group2_dynamic(pass, shadow_group, shadow_offset);
                }
                state.set_vertex_buffer(pass, 0, &level.vertices);
                state.set_vertex_buffer(pass, 1, &level.normals);
                state.set_vertex_buffer(pass, 2, &level.colors);
                state.set_index_buffer(pass, &level.indices);
                if let (Some(args), Some(count)) = (&level.indirect_args, &level.indirect_count) {
                    if level.max_clusters > 0 {
                        pass.multi_draw_indexed_indirect_count(
                            args,
                            0,
                            count,
                            0,
                            level.max_clusters,
                        );
                    }
                } else {
                    pass.draw_indexed(0..level.index_count, 0, 0..1);
                }
                // Stored edges stay authoritative and are drawn unchanged; the
                // simplified surface is only the triangle payload.
                if let Some(quads) = batch.line_quads.as_ref() {
                    state.set_pipeline(pass, line_pipeline);
                    state.set_vertex_buffer(pass, 0, quads);
                    pass.draw(0..batch.line_quad_count, 0..1);
                }
                return;
            }
            // A mesh converted to a merged chunk owns no per-batch vertex buffer;
            // it is never routed through `draw_batch`. A batch whose edge overlay
            // was instanced keeps its triangle buffer but owns no overlay quads.
            let Some(vertices) = batch.vertices.as_ref() else {
                return;
            };
            let draw_plan = mesh_draw_plan(batch.indices.is_some(), batch.line_quads.is_some());
            if draw_plan.triangles {
                state.set_pipeline(pass, mesh_pipeline);
                state.set_bind_group0(pass, bind_group, uniform_offset);
                if let Some((shadow_group, shadow_offset)) = shadow {
                    state.set_bind_group2_dynamic(pass, shadow_group, shadow_offset);
                }
                state.set_vertex_buffer(pass, 0, vertices);
                if let Some(normals) = &batch.normals {
                    state.set_vertex_buffer(pass, 1, normals);
                }
                if let Some(colors) = &batch.colors {
                    state.set_vertex_buffer(pass, 2, colors);
                }
                let indices = batch
                    .indices
                    .as_ref()
                    .expect("mesh draw plan requires triangle indices");
                state.set_index_buffer(pass, indices);
                pass.draw_indexed(0..batch.index_count, 0, 0..1);
            }
            // Optional anti-aliased wireframe overlay (pre-expanded quads over
            // the shared mesh vertices), drawn after the triangles exactly as the
            // legacy line-list overlay was.
            if draw_plan.edge_overlay {
                let quads = batch
                    .line_quads
                    .as_ref()
                    .expect("draw plan requires overlay quads");
                state.set_pipeline(pass, line_pipeline);
                state.set_vertex_buffer(pass, 0, quads);
                pass.draw(0..batch.line_quad_count, 0..1);
            }
        }
        // A conic batch owns no per-batch buffers; it is drawn through the SDF
        // instance-run path, never `draw_batch`.
        RenderTopology::Conics => {}
    }
}
/// Submit one textured mesh batch (`mesh_textured`, ADR-0038 D9).
///
/// Mirrors [`draw_batch`]'s mesh arm, but binds the batch's UV0 buffer at slot 3
/// and its texture bind group at group 2, and draws through the textured
/// pipeline. The optional anti-aliased wireframe overlay is drawn exactly like
/// the untextured path (the line pipeline, after the triangles), so a textured
/// body keeps its edge display.
///
/// The caller guarantees this batch has a `texture` and a resident texture bind
/// group: a batch whose texture could not be resolved is routed through
/// [`draw_batch`] instead, never drawn with a placeholder texture.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_batch_textured(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    batch: &GpuBatch,
    bind_group: &wgpu::BindGroup,
    uniform_offset: u32,
    texture_bind_group: &wgpu::BindGroup,
    line_pipeline: &wgpu::RenderPipeline,
    mesh_pipeline: &wgpu::RenderPipeline,
    shadow: (&wgpu::BindGroup, u32),
) {
    let Some(vertices) = batch.vertices.as_ref() else {
        return;
    };
    let Some(uvs) = batch.uvs.as_ref() else {
        return;
    };
    let draw_plan = mesh_draw_plan(batch.indices.is_some(), batch.line_quads.is_some());
    if draw_plan.triangles {
        state.set_pipeline(pass, mesh_pipeline);
        state.set_bind_group0(pass, bind_group, uniform_offset);
        state.set_bind_group2_dynamic(pass, shadow.0, shadow.1);
        state.set_bind_group3(pass, texture_bind_group);
        state.set_vertex_buffer(pass, 0, vertices);
        if let Some(normals) = &batch.normals {
            state.set_vertex_buffer(pass, 1, normals);
        }
        if let Some(colors) = &batch.colors {
            state.set_vertex_buffer(pass, 2, colors);
        }
        state.set_vertex_buffer(pass, 3, uvs);
        let indices = batch
            .indices
            .as_ref()
            .expect("mesh draw plan requires triangle indices");
        state.set_index_buffer(pass, indices);
        pass.draw_indexed(0..batch.index_count, 0, 0..1);
    }
    if draw_plan.edge_overlay {
        let quads = batch
            .line_quads
            .as_ref()
            .expect("draw plan requires overlay quads");
        state.set_pipeline(pass, line_pipeline);
        state.set_vertex_buffer(pass, 0, quads);
        pass.draw(0..batch.line_quad_count, 0..1);
    }
}
/// Submit one PBR mesh batch (`mesh_pbr`, ADR-0039 D6).
///
/// Mirrors [`draw_batch_textured`] for the triangle draw, but binds the PBR
/// channel bind group at group 2 and whichever vertex buffers the pipeline's
/// layout declares: `bind_uv` for the UV0 slot (slot 3) and `bind_tangent` for the
/// CPU-generated tangent slot (slot 4). The `flat` layout declares neither, for a
/// scalar-only PBR material with no UV stream.
///
/// The optional anti-aliased wireframe overlay is drawn exactly like the other
/// mesh paths (the line pipeline, after the triangles), so a PBR body keeps its
/// edge display.
///
/// The caller guarantees the batch has a resident (or all-identity) PBR bind
/// group; an unresolved channel is never drawn with a placeholder texture.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_batch_pbr(
    pass: &mut wgpu::RenderPass<'_>,
    state: &mut EncodeState,
    batch: &GpuBatch,
    bind_group: &wgpu::BindGroup,
    uniform_offset: u32,
    pbr_bind_group: &wgpu::BindGroup,
    line_pipeline: &wgpu::RenderPipeline,
    mesh_pipeline: &wgpu::RenderPipeline,
    bind_uv: bool,
    bind_tangent: bool,
    shadow: (&wgpu::BindGroup, u32),
) {
    let Some(vertices) = batch.vertices.as_ref() else {
        return;
    };
    let draw_plan = mesh_draw_plan(batch.indices.is_some(), batch.line_quads.is_some());
    if draw_plan.triangles {
        state.set_pipeline(pass, mesh_pipeline);
        state.set_bind_group0(pass, bind_group, uniform_offset);
        state.set_bind_group2_dynamic(pass, shadow.0, shadow.1);
        state.set_bind_group3(pass, pbr_bind_group);
        state.set_vertex_buffer(pass, 0, vertices);
        if let Some(normals) = &batch.normals {
            state.set_vertex_buffer(pass, 1, normals);
        }
        if let Some(colors) = &batch.colors {
            state.set_vertex_buffer(pass, 2, colors);
        }
        if bind_uv {
            if let Some(uvs) = &batch.uvs {
                state.set_vertex_buffer(pass, 3, uvs);
            }
        }
        if bind_tangent {
            if let Some(tangents) = &batch.tangents {
                state.set_vertex_buffer(pass, 4, tangents);
            }
        }
        let indices = batch
            .indices
            .as_ref()
            .expect("mesh draw plan requires triangle indices");
        state.set_index_buffer(pass, indices);
        pass.draw_indexed(0..batch.index_count, 0, 0..1);
    }
    if draw_plan.edge_overlay {
        let quads = batch
            .line_quads
            .as_ref()
            .expect("draw plan requires overlay quads");
        state.set_pipeline(pass, line_pipeline);
        state.set_vertex_buffer(pass, 0, quads);
        pass.draw(0..batch.line_quad_count, 0..1);
    }
}
