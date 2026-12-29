// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
//! Universal-tier opaque encode walk.
//!
//! Split out of [`Renderer::encode_frame`]: the per-run coalescing state
//! machine (instanced lines, merged mesh chunks, SDF conics) and the residual
//! legacy per-batch draws, in plan order. Counter and pipeline state effects are
//! identical to the inline branch.

use super::encode::DrawCounters;
use super::*;

impl Renderer {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn encode_universal_opaque(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        encode_state: &mut EncodeState,
        counters: &mut DrawCounters,
        opaque: &[usize],
        transient: Option<(&wgpu::Buffer, u32, u32)>,
        cull: &ChunkCull,
        stream_slots: &[u32],
        chunk_slots: &[u32],
        arc_slots: &[u32],
        unit_quad_buffer: &wgpu::Buffer,
        line_pipeline: &wgpu::RenderPipeline,
        line_instanced_pipeline: &wgpu::RenderPipeline,
        arc_pipeline: &wgpu::RenderPipeline,
        mesh_pipeline: &wgpu::RenderPipeline,
        mesh_pipeline_mirrored: &wgpu::RenderPipeline,
        mesh_pipeline_merged: &wgpu::RenderPipeline,
        mesh_pipeline_merged_mirrored: &wgpu::RenderPipeline,
        shadow: &crate::shadow::ShadowFrame<'_>,
    ) {
        let mut pending: Option<(usize, u32, u32)> = None;
        let mut pending_mesh: Option<(usize, u32, u32)> = None;
        let mut pending_arc: Option<(usize, u32, u32)> = None;
        let mut drawn_chunk_lod = vec![false; self.scene.mesh_chunks.len()];
        for &i in opaque {
            if i == plan::TRANSIENT_CURSOR {
                // Renderer-owned transient cursor (ADR 0028): not a resident
                // batch, so flush every pending coalesced run first (its
                // sorted position is between those batches), then draw its
                // own instanced run. It is opaque-only and carries pick key
                // 0, so the id/pick pass (which never sees this list) can
                // never resolve it.
                let Some((buffer, count, slot)) = transient.filter(|(_, count, _)| *count > 0)
                else {
                    continue;
                };
                if flush_pending_mesh(
                    pass,
                    encode_state,
                    &mut pending_mesh,
                    &self.arena.uniforms,
                    chunk_slots,
                    &self.scene.mesh_chunks,
                    mesh_pipeline_merged,
                    mesh_pipeline_merged_mirrored,
                    shadow,
                ) {
                    counters.mesh_draws += 1;
                }
                if flush_pending_arc(
                    pass,
                    encode_state,
                    &mut pending_arc,
                    &self.arena.uniforms,
                    arc_slots,
                    &self.scene.arc_streams,
                    unit_quad_buffer,
                    arc_pipeline,
                ) {
                    counters.arc_draws += 1;
                }
                if flush_pending_run(
                    pass,
                    encode_state,
                    &mut pending,
                    &self.arena.uniforms,
                    stream_slots,
                    &self.scene.instance_streams,
                    unit_quad_buffer,
                    line_instanced_pipeline,
                ) {
                    counters.instanced_draws += 1;
                }
                let (bind_group, offset) = self.arena.uniforms.binding(slot as usize);
                draw_instance_run(
                    pass,
                    encode_state,
                    unit_quad_buffer,
                    buffer,
                    bind_group,
                    offset,
                    0,
                    count,
                    line_instanced_pipeline,
                );
                counters.transient_draws += 1;
                continue;
            }
            // Skip a batch that provably emits nothing this frame: it owns
            // runs, none of which survives the cull, so its per-class branch
            // below is a pure no-op (no draw, no pending-run flush). The
            // reporting counters still fold it in — they count accepted
            // converted batches, not emitted draws. `class` is one
            // cache-resident byte, so the skipped entries cost almost
            // nothing (the old scan read the ~200-byte `GpuBatch`). The
            // table is base-only; the overlay pass also calls this encoder
            // with absolute overlay indices, and those batches are
            // run-free, so a missing entry is class `0`.
            let class = self.scene.batch_facts.class.get(i).copied().unwrap_or(0);
            if class != 0 {
                counters.converted_batches += 1;
                if class & plan::CLASS_MESH != 0 {
                    counters.merged_mesh_batches += 1;
                }
                if class & plan::CLASS_INSTANCED != 0 {
                    counters.instanced_batches += 1;
                }
                if class & plan::CLASS_ARC != 0 {
                    counters.arc_batches += 1;
                }
                if !self.scene.encode_emit_mask.participates(i) {
                    continue;
                }
            }
            let batch = &self.scene.batches[i];
            let has_mesh = !batch.mesh_runs.is_empty();
            // ADR-0114 P2: a batch whose whole edge extent is sub-pixel (or
            // off-screen) submits no line runs this frame. Stored edges are
            // unchanged; picking never uses this mask (`all_visible`).
            let has_line = !batch.instanced.is_empty() && !cull.edge_batch_hidden(i);
            let has_arc = !batch.arc_runs.is_empty();
            if cull.edge_batch_hidden(i)
                && matches!(
                    batch.topology,
                    cad_scene::RenderTopology::Lines | cad_scene::RenderTopology::MeshEdges
                )
            {
                continue;
            }
            if !has_mesh && !has_line && !has_arc {
                // Legacy per-batch draw: flush every pending run.
                if flush_pending_mesh(
                    pass,
                    encode_state,
                    &mut pending_mesh,
                    &self.arena.uniforms,
                    chunk_slots,
                    &self.scene.mesh_chunks,
                    mesh_pipeline_merged,
                    mesh_pipeline_merged_mirrored,
                    shadow,
                ) {
                    counters.mesh_draws += 1;
                }
                if flush_pending_arc(
                    pass,
                    encode_state,
                    &mut pending_arc,
                    &self.arena.uniforms,
                    arc_slots,
                    &self.scene.arc_streams,
                    unit_quad_buffer,
                    arc_pipeline,
                ) {
                    counters.arc_draws += 1;
                }
                if flush_pending_run(
                    pass,
                    encode_state,
                    &mut pending,
                    &self.arena.uniforms,
                    stream_slots,
                    &self.scene.instance_streams,
                    unit_quad_buffer,
                    line_instanced_pipeline,
                ) {
                    counters.instanced_draws += 1;
                }
                let (bind_group, offset) = self
                    .arena
                    .uniforms
                    .binding(self.arena.frame_slots[i] as usize);
                self.draw_resident_batch(
                    pass,
                    encode_state,
                    i,
                    bind_group,
                    offset,
                    line_pipeline,
                    if self.scene.batches[i].mirrored {
                        mesh_pipeline_mirrored
                    } else {
                        mesh_pipeline
                    },
                    false,
                    &mut counters.mesh_texture_fallbacks,
                    shadow.binding_for_batch(i),
                    cull,
                );
                continue;
            }
            if has_mesh {
                // A batch over the vertex cap contributes several runs (one
                // per piece); a normal batch one.
                for run in &batch.mesh_runs {
                    let chunk_index = run.chunk as usize;
                    // Culled chunk: skip this run entirely (never drawn,
                    // never charged). The next visible run's offset is not
                    // contiguous with the pending run across the gap, so a
                    // merge can never span a culled chunk.
                    if !cull.mesh_visible(chunk_index) {
                        continue;
                    }
                    // ADR-0114 P3b: a chunk with a selected LOD level draws its
                    // simplified whole-chunk index buffer once, at the first
                    // member run. The original chunk stays resident for picking.
                    let chunk_lod = cull.chunk_lod_level(chunk_index);
                    if chunk_lod > 0 {
                        if drawn_chunk_lod[chunk_index] {
                            continue;
                        }
                        drawn_chunk_lod[chunk_index] = true;
                        // Pending original ranges for this same chunk are
                        // discarded (the LOD draw replaces them).
                        if matches!(pending_mesh, Some((chunk, _, _)) if chunk == chunk_index) {
                            pending_mesh = None;
                        }
                        if flush_pending_mesh(
                            pass,
                            encode_state,
                            &mut pending_mesh,
                            &self.arena.uniforms,
                            chunk_slots,
                            &self.scene.mesh_chunks,
                            mesh_pipeline_merged,
                            mesh_pipeline_merged_mirrored,
                            shadow,
                        ) {
                            counters.mesh_draws += 1;
                        }
                        if flush_pending_arc(
                            pass,
                            encode_state,
                            &mut pending_arc,
                            &self.arena.uniforms,
                            arc_slots,
                            &self.scene.arc_streams,
                            unit_quad_buffer,
                            arc_pipeline,
                        ) {
                            counters.arc_draws += 1;
                        }
                        if flush_pending_run(
                            pass,
                            encode_state,
                            &mut pending,
                            &self.arena.uniforms,
                            stream_slots,
                            &self.scene.instance_streams,
                            unit_quad_buffer,
                            line_instanced_pipeline,
                        ) {
                            counters.instanced_draws += 1;
                        }
                        if draw_mesh_chunk_lod(
                            pass,
                            encode_state,
                            &self.arena.uniforms,
                            chunk_slots,
                            &self.scene.mesh_chunks,
                            chunk_index,
                            chunk_lod,
                            mesh_pipeline_merged,
                            mesh_pipeline_merged_mirrored,
                            shadow,
                        ) {
                            counters.mesh_draws += 1;
                        }
                        continue;
                    }
                    let contiguous = matches!(
                        pending_mesh,
                        Some((chunk, _, end))
                            if chunk == run.chunk as usize && end == run.index_offset
                    );
                    if contiguous {
                        let (chunk, start, _) = pending_mesh.expect("contiguous mesh run");
                        pending_mesh = Some((chunk, start, run.index_offset + run.index_count));
                        continue;
                    }
                    if flush_pending_mesh(
                        pass,
                        encode_state,
                        &mut pending_mesh,
                        &self.arena.uniforms,
                        chunk_slots,
                        &self.scene.mesh_chunks,
                        mesh_pipeline_merged,
                        mesh_pipeline_merged_mirrored,
                        shadow,
                    ) {
                        counters.mesh_draws += 1;
                    }
                    // A new mesh run starts: flush the pending line run so the
                    // mesh keeps its interleaved position among the lines.
                    if flush_pending_arc(
                        pass,
                        encode_state,
                        &mut pending_arc,
                        &self.arena.uniforms,
                        arc_slots,
                        &self.scene.arc_streams,
                        unit_quad_buffer,
                        arc_pipeline,
                    ) {
                        counters.arc_draws += 1;
                    }
                    if flush_pending_run(
                        pass,
                        encode_state,
                        &mut pending,
                        &self.arena.uniforms,
                        stream_slots,
                        &self.scene.instance_streams,
                        unit_quad_buffer,
                        line_instanced_pipeline,
                    ) {
                        counters.instanced_draws += 1;
                    }
                    pending_mesh = Some((
                        run.chunk as usize,
                        run.index_offset,
                        run.index_offset + run.index_count,
                    ));
                }
            }
            if has_line {
                // Instanced batch: draw each of its runs in order. A batch
                // over the stream cap contributes several runs; a normal
                // batch one.
                for run in &batch.instanced {
                    // Culled chunk: skip this run entirely. The next
                    // visible run's offset is not contiguous with the
                    // pending run across the gap, so no merge spans a
                    // culled chunk.
                    if !cull.stream_visible(run.stream as usize) {
                        continue;
                    }
                    // Global instance index within the stream's buffer
                    // (`base` is 0 on the universal tier, where each
                    // stream owns its buffer).
                    let base = self.scene.instance_streams[run.stream as usize].base;
                    let start = base + run.offset;
                    let end = start + run.count;
                    if let Some((stream, _, pending_end)) = pending {
                        if stream == run.stream as usize && pending_end == start {
                            let start = pending.map_or(0, |pending| pending.1);
                            pending = Some((stream, start, end));
                            continue;
                        }
                    }
                    // This line run cannot extend the pending run, so the
                    // line-coalescing window ends here. If a line run is
                    // actually pending (a draw is about to be issued), flush
                    // the pending merged-mesh run *first* so a mesh that
                    // would otherwise merge across this line batch keeps its
                    // legacy position relative to it: legacy order for
                    // `mesh A + overlay A`, line, `mesh B` is
                    // `A.tri, A.overlay, line, B.tri`. Without this flush the
                    // merged `A+B.tri` run would draw after the line. Exact
                    // depth ties still resolve line-wins, but non-exact
                    // coplanar fragments could flip on other vendors.
                    // A pending SDF conic run precedes this line in plan
                    // order: flush it before starting the line run.
                    if flush_pending_arc(
                        pass,
                        encode_state,
                        &mut pending_arc,
                        &self.arena.uniforms,
                        arc_slots,
                        &self.scene.arc_streams,
                        unit_quad_buffer,
                        arc_pipeline,
                    ) {
                        counters.arc_draws += 1;
                    }
                    if pending.is_some()
                        && flush_pending_mesh(
                            pass,
                            encode_state,
                            &mut pending_mesh,
                            &self.arena.uniforms,
                            chunk_slots,
                            &self.scene.mesh_chunks,
                            mesh_pipeline_merged,
                            mesh_pipeline_merged_mirrored,
                            shadow,
                        )
                    {
                        counters.mesh_draws += 1;
                    }
                    if flush_pending_run(
                        pass,
                        encode_state,
                        &mut pending,
                        &self.arena.uniforms,
                        stream_slots,
                        &self.scene.instance_streams,
                        unit_quad_buffer,
                        line_instanced_pipeline,
                    ) {
                        counters.instanced_draws += 1;
                    }
                    pending = Some((run.stream as usize, start, end));
                }
            }
            if has_arc {
                // SDF conic runs coalesce only with adjacent conic runs in
                // the same stream. A non-contiguous run flushes the pending
                // conic run, then any pending mesh/line run, so plan order is
                // preserved (arcs and lines are both `LessEqual`+depth-write,
                // so an equal-depth arc-vs-line tie is decided by plan order).
                for run in &batch.arc_runs {
                    // Culled chunk: skip this conic run entirely.
                    if !cull.arc_visible(run.stream as usize) {
                        continue;
                    }
                    let start = self.scene.arc_streams[run.stream as usize].base + run.offset;
                    let end = start + run.count;
                    if let Some((stream, _, pending_end)) = pending_arc {
                        if stream == run.stream as usize && pending_end == start {
                            let start = pending_arc.map_or(0, |pending| pending.1);
                            pending_arc = Some((stream, start, end));
                            continue;
                        }
                    }
                    if flush_pending_arc(
                        pass,
                        encode_state,
                        &mut pending_arc,
                        &self.arena.uniforms,
                        arc_slots,
                        &self.scene.arc_streams,
                        unit_quad_buffer,
                        arc_pipeline,
                    ) {
                        counters.arc_draws += 1;
                    }
                    if flush_pending_mesh(
                        pass,
                        encode_state,
                        &mut pending_mesh,
                        &self.arena.uniforms,
                        chunk_slots,
                        &self.scene.mesh_chunks,
                        mesh_pipeline_merged,
                        mesh_pipeline_merged_mirrored,
                        shadow,
                    ) {
                        counters.mesh_draws += 1;
                    }
                    if flush_pending_run(
                        pass,
                        encode_state,
                        &mut pending,
                        &self.arena.uniforms,
                        stream_slots,
                        &self.scene.instance_streams,
                        unit_quad_buffer,
                        line_instanced_pipeline,
                    ) {
                        counters.instanced_draws += 1;
                    }
                    pending_arc = Some((run.stream as usize, start, end));
                }
            }
        }
        if flush_pending_mesh(
            pass,
            encode_state,
            &mut pending_mesh,
            &self.arena.uniforms,
            chunk_slots,
            &self.scene.mesh_chunks,
            mesh_pipeline_merged,
            mesh_pipeline_merged_mirrored,
            shadow,
        ) {
            counters.mesh_draws += 1;
        }
        if flush_pending_arc(
            pass,
            encode_state,
            &mut pending_arc,
            &self.arena.uniforms,
            arc_slots,
            &self.scene.arc_streams,
            unit_quad_buffer,
            arc_pipeline,
        ) {
            counters.arc_draws += 1;
        }
        if flush_pending_run(
            pass,
            encode_state,
            &mut pending,
            &self.arena.uniforms,
            stream_slots,
            &self.scene.instance_streams,
            unit_quad_buffer,
            line_instanced_pipeline,
        ) {
            counters.instanced_draws += 1;
        }
    }
}
