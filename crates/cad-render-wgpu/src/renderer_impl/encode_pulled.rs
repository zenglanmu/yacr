//! Accelerated-tier opaque encode walk.
//!
//! Split out of [`Renderer::encode_frame`]: when the whole base page is
//! accepted and every converted class has pulled storage, the merged-mesh and
//! line classes draw once per segment and the residual SDF conic class draws
//! per run. The counter and pipeline state effects are identical to the inline
//! branch.

use super::encode::DrawCounters;
use super::*;

impl Renderer {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn encode_pulled_opaque(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        encode_state: &mut EncodeState,
        counters: &mut DrawCounters,
        opaque: &[usize],
        transient: Option<(&wgpu::Buffer, u32, u32)>,
        arc_slots: &[u32],
        unit_quad_buffer: &wgpu::Buffer,
        arc_pipeline: &wgpu::RenderPipeline,
        line_pipeline: &wgpu::RenderPipeline,
        mesh_pipeline: &wgpu::RenderPipeline,
        mesh_pipeline_mirrored: &wgpu::RenderPipeline,
        shadow: &crate::shadow::ShadowFrame<'_>,
        cull: &ChunkCull,
    ) {
        // `use_pulled` requires `!cull.any_culled()`, so every batch keeps
        // its runs and there is nothing to skip; only the reporting
        // counters remain, and they read the cache-resident class byte
        // instead of the ~200-byte `GpuBatch`.
        for &i in opaque {
            if i == plan::TRANSIENT_CURSOR {
                // The transient cursor is only planned for the overlay pass,
                // which always passes `use_pulled == false`; the sentinel is
                // not a resident batch and the pulled path cannot draw it.
                debug_assert!(
                    transient.is_none(),
                    "the pulled path must never carry the transient sentinel"
                );
                continue;
            }
            // `batch_facts` is base-only, but `encode_frame` is also the
            // overlay pass's encoder and its `opaque` holds absolute
            // overlay indices. Overlay batches are run-free (enforced at
            // commit), so a missing entry is correctly class `0`; never
            // index the base-only table directly.
            let class = self.scene.batch_facts.class.get(i).copied().unwrap_or(0);
            if class & plan::CLASS_INSTANCED != 0 {
                counters.instanced_batches += 1;
            }
            if class & plan::CLASS_MESH != 0 {
                counters.merged_mesh_batches += 1;
            }
            if class & plan::CLASS_ARC != 0 {
                counters.arc_batches += 1;
            }
            if class != 0 {
                counters.converted_batches += 1;
            }
        }
        // The merged-mesh class is drawn **before** the line class: with
        // anti-aliased line strokes an overlapping line's sub-unit-coverage
        // fringe composites over whatever is behind it, and the universal
        // per-run path draws the meshes (plan order) before the lines, so
        // drawing the mesh class first keeps the accelerated frame
        // byte-identical to the universal one for a line crossing a mesh at
        // equal depth (fenced by
        // `accelerated_overlapping_ties_match_universal_pixels`). The tie
        // itself is order-independent (the line's `LessEqual` beats the
        // meshes' `Less`); only the fringe blend background depends on it.
        if let (Some(pulled), Some(camera_bg)) = (
            self.scene.pulled_mesh.as_ref(),
            self.pipelines.pulled_camera_bind_group.as_ref(),
        ) {
            for segment in &pulled.segments {
                if segment.mirror_split > 0 {
                    if let Some(pipeline) = self.pipelines.mesh_pulled_pipeline.as_ref() {
                        encode_state.set_pipeline(pass, pipeline);
                        encode_state.set_bind_group0_static(pass, camera_bg);
                        encode_state.set_bind_group2(pass, &segment.bind_group);
                        pass.draw(0..segment.mirror_split, 0..1);
                        counters.mesh_draws += 1;
                    }
                }
                if segment.index_count > segment.mirror_split {
                    if let Some(pipeline) = self.pipelines.mesh_pulled_mirrored_pipeline.as_ref() {
                        encode_state.set_pipeline(pass, pipeline);
                        encode_state.set_bind_group0_static(pass, camera_bg);
                        encode_state.set_bind_group2(pass, &segment.bind_group);
                        pass.draw(segment.mirror_split..segment.index_count, 0..1);
                        counters.mesh_draws += 1;
                    }
                }
            }
        }
        if let (Some(pulled), Some(pipeline), Some(camera_bg)) = (
            self.scene.pulled_lines.as_ref(),
            self.pipelines.line_pulled_pipeline.as_ref(),
            self.pipelines.pulled_camera_bind_group.as_ref(),
        ) {
            for segment in &pulled.segments {
                encode_state.set_pipeline(pass, pipeline);
                encode_state.set_bind_group0_static(pass, camera_bg);
                encode_state.set_bind_group2(pass, &segment.bind_group);
                // Six unit-quad vertices expanded once per pulled instance
                // (the corners are selected from a constant table); the
                // instance index addresses this segment's storage buffer.
                pass.draw(0..6, 0..segment.instance_count);
                counters.instanced_draws += 1;
            }
        }
        // The SDF conic class is residual on the accelerated tier: it has
        // no pulled variant this round, so it draws per-run (universal
        // style) after the pulled classes. This is the documented
        // "pulled classes draw before residual" tie exception (ADR-0008).
        let mut pending_arc: Option<(usize, u32, u32)> = None;
        for &i in opaque {
            let batch = &self.scene.batches[i];
            if !batch.instanced.is_empty() || !batch.mesh_runs.is_empty() {
                continue;
            }
            if !batch.arc_runs.is_empty() {
                for run in &batch.arc_runs {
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
                    pending_arc = Some((run.stream as usize, start, end));
                }
                continue;
            }
            // A pending SDF conic run precedes this legacy batch in plan
            // order: flush it before the legacy `draw_batch` so the
            // residual path never reorders the arc behind the batch (and
            // so a legacy batch between two arc batches cannot let their
            // runs coalesce across it).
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
    }
}
