#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// Encode and submit one id-pass frame for the current scene and projection.
    ///
    /// The geometry is exactly the color pass's: the same batches, the same
    /// camera-sorted opaque/transparent order and the same per-batch transforms.
    /// The one deliberate difference is that no runs are coalesced, so each draw's
    /// uniform names its own batch's pick key.
    pub(crate) fn render_id_pass(
        &mut self,
        projection: FrameProjection,
        camera_position: [f32; 3],
        camera_matrix: [f32; 16],
    ) -> Result<(), RenderError> {
        let device = self
            .gpu
            .device
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("renderer not initialized".into()))?
            .clone();
        let queue = self
            .gpu
            .queue
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("renderer not initialized".into()))?
            .clone();
        let Some(layout) = self.pipelines.layout.clone() else {
            return Err(RenderError::NotInitialized(
                "renderer uniform layout missing".into(),
            ));
        };
        let Some(pick_view) = self.targets.pick_view.clone() else {
            return Err(RenderError::NotInitialized("id target missing".into()));
        };
        let Some(pick_depth) = self.targets.pick_depth_view.clone() else {
            return Err(RenderError::NotInitialized(
                "id depth target missing".into(),
            ));
        };
        let Some(line_pipeline) = self.pipelines.pick_line_pipeline.clone() else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };
        let Some(line_instanced_pipeline) = self.pipelines.pick_line_instanced_pipeline.clone()
        else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };
        let Some(arc_pipeline) = self.pipelines.pick_arc_pipeline.clone() else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };
        let Some(mesh_pipeline) = self.pipelines.pick_mesh_pipeline.clone() else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };
        let Some(mesh_pipeline_mirrored) = self.pipelines.pick_mesh_pipeline_mirrored.clone()
        else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };
        let Some(mesh_merged_pipeline) = self.pipelines.pick_mesh_merged_pipeline.clone() else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };
        let Some(mesh_merged_pipeline_mirrored) =
            self.pipelines.pick_mesh_merged_pipeline_mirrored.clone()
        else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };
        let Some(image_pipeline) = self.pipelines.pick_image_pipeline.clone() else {
            return Err(RenderError::NotInitialized(
                "id-pass pipelines missing".into(),
            ));
        };

        // The same budgeted plan a single color page uses; the id pass is not
        // progressive (a pick always covers the whole resident page) and is
        // deliberately **not** paced: it reads the un-paced `frame_budget`, so a
        // pick resolves exactly the resident scene regardless of the page size a
        // pan happened to use. It is also **not culled**: chunk-level view
        // culling is a color-frame optimization and must never change a pick
        // result, so the identity mask (culls nothing) is passed here.
        //
        // The renderer-owned transient cursor is structurally excluded: it is not
        // in `self.scene.batches`, has no pick key, and its instance buffer is only ever
        // bound by the colour overlay pass. A click through the crosshair
        // therefore hits the entity behind it (contract: `cursor_transient_*`).
        let cull = ChunkCull::all_visible();
        let plan = plan_from_gpu(
            &self.scene.batches,
            &self.frame_budget,
            cad_scene::FrameUsage::default(),
            &cull,
        );
        let entries: Vec<BatchOrderEntry> = plan
            .accepted
            .iter()
            .map(|&index| {
                let batch = &self.scene.batches[index];
                BatchOrderEntry {
                    draw_order: batch.draw_order,
                    alpha: batch.alpha,
                    centroid: batch.centroid,
                }
            })
            .collect();
        let passes = draw_passes(&plan.accepted, &entries, Some(camera_position));
        let ordered: Vec<usize> = passes
            .opaque
            .iter()
            .chain(passes.transparent.iter())
            .copied()
            .collect();

        // Collect the draws (and their transforms/keys) before touching the
        // uniform arena, so the immutable borrows of the batch/stream/chunk fields
        // end first.
        struct Pending {
            slot: u32,
            matrix: [f32; 16],
            key: u32,
            /// `key_flags.z` for an SDF conic entry: world units per pixel as
            /// `bitcast<f32>` bits, so the id pass rasterises the same quad as
            /// the colour pass. `0` for every other draw.
            world_per_px_bits: u32,
            draw: PickDraw,
        }
        let mut pending: Vec<Pending> = Vec::new();
        let mut slot = 0u32;
        // World units per pixel, shared by every conic entry this id pass.
        let world_per_px_bits = (projection.world_per_px() as f32).to_bits();
        // The line class may use an overridden ramp width (test hook), so the id
        // pass rasterizes the same quad the colour pass did.
        let line_wpp_bits = self
            .scene
            .line_ramp_override
            .map(f32::to_bits)
            .unwrap_or(world_per_px_bits);
        for &index in &ordered {
            let batch = &self.scene.batches[index];
            // A hidden whole-entity draw is not pickable: every run of this batch
            // (merged mesh, instanced lines, conic arcs, or the legacy fallback)
            // shares this batch's key, so skipping the whole batch here is exactly
            // what the colour pass does per fragment. The id target is cleared to
            // "no geometry" before every pass, so a hidden entity reveals whatever
            // is drawn beneath it instead of leaving a stale key.
            if self.draw_suppressed_by_flags(batch.pick_key) {
                continue;
            }
            // Mirror the colour pass's order for a converted mesh batch: the
            // triangles first, then the wireframe overlay. Both are drawn (no
            // coalescing), each with this batch's own key.
            if !batch.mesh_runs.is_empty() {
                for run in &batch.mesh_runs {
                    let origin = self.scene.mesh_chunks[run.chunk as usize].origin;
                    pending.push(Pending {
                        slot,
                        matrix: projection.batch_matrix_f64(origin),
                        key: batch.pick_key,
                        world_per_px_bits: 0,
                        draw: PickDraw::MeshRun(
                            run.chunk as usize,
                            run.index_offset,
                            run.index_offset + run.index_count,
                        ),
                    });
                    slot += 1;
                }
            }
            if !batch.instanced.is_empty() {
                for run in &batch.instanced {
                    let stream = &self.scene.instance_streams[run.stream as usize];
                    let origin = stream.origin;
                    // `run.offset` is stream-local (see `build_instance_chunks`);
                    // on the accelerated tier every stream in a storage segment
                    // shares one buffer, so the global instance index is
                    // `stream.base + run.offset` — exactly as the colour path
                    // re-bases it. `base` is 0 on the universal tier, where each
                    // stream owns its buffer, so the two paths agree there too.
                    let start = stream.base + run.offset;
                    pending.push(Pending {
                        slot,
                        matrix: projection.batch_matrix_f64(origin),
                        key: batch.pick_key,
                        world_per_px_bits: line_wpp_bits,
                        draw: PickDraw::LineRun(run.stream as usize, start, run.count),
                    });
                    slot += 1;
                }
            }
            if !batch.arc_runs.is_empty() {
                for run in &batch.arc_runs {
                    let stream = &self.scene.arc_streams[run.stream as usize];
                    let origin = stream.origin;
                    // Same `base + run.offset` re-basing convention as the line
                    // run (never regress to the stream-local `run.offset`).
                    let start = stream.base + run.offset;
                    pending.push(Pending {
                        slot,
                        matrix: projection.batch_matrix_f64(origin),
                        key: batch.pick_key,
                        world_per_px_bits,
                        draw: PickDraw::ArcRun(run.stream as usize, start, run.count),
                    });
                    slot += 1;
                }
            }
            if batch.mesh_runs.is_empty() && batch.instanced.is_empty() && batch.arc_runs.is_empty()
            {
                pending.push(Pending {
                    slot,
                    matrix: projection.batch_matrix(batch.origin),
                    key: batch.pick_key,
                    world_per_px_bits: line_wpp_bits,
                    draw: PickDraw::Legacy(index),
                });
                slot += 1;
            }
        }
        // Images are drawn last, exactly as in the color pass; they follow the
        // same `FLAG_HIDDEN` rule as the batches above.
        for index in 0..self.scene.images.len() {
            let image = &self.scene.images[index];
            if self.draw_suppressed_by_flags(image.pick_key) {
                continue;
            }
            pending.push(Pending {
                slot,
                matrix: camera_matrix,
                key: image.pick_key,
                world_per_px_bits: 0,
                draw: PickDraw::Image(index),
            });
            slot += 1;
        }

        let total_slots = slot as usize;
        self.arena
            .uniforms
            .ensure_slots(total_slots, &device, &layout, &self.gpu.gpu_memory);
        for entry in &pending {
            let uniform = uniform_bytes(
                &entry.matrix,
                [1.0, 1.0, 1.0, 1.0],
                [entry.key, 0, entry.world_per_px_bits, 0],
                self.state.last_light,
            );
            self.arena
                .uniforms
                .write_slot(entry.slot as usize, &uniform);
        }
        self.arena.uniforms.flush(&queue, total_slots);

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cad-pick-encoder"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cad-pick-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &pick_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // Key 0 is "no geometry"; the target is cleared to it.
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &pick_depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let mut state = EncodeState::new();
            // The pick-image pipeline shares the color image pipeline's group
            // order (camera, flags table, sampled texture), so group 1 must be
            // bound for an image draw even though the id shaders never read it.
            // Frame-constant, exactly as in the color pass.
            if let Some(flags_bind_group) = self.targets.flags_bind_group.as_ref() {
                pass.set_bind_group(1, flags_bind_group, &[]);
            }
            for entry in &pending {
                let (bind_group, offset) = self.arena.uniforms.binding(entry.slot as usize);
                match entry.draw {
                    PickDraw::Image(index) => {
                        draw_image(
                            &mut pass,
                            &mut state,
                            &self.scene.images[index],
                            bind_group,
                            offset,
                            &image_pipeline,
                        );
                    }
                    PickDraw::Legacy(index) => {
                        draw_batch(
                            &mut pass,
                            &mut state,
                            &self.scene.batches[index],
                            bind_group,
                            offset,
                            &line_pipeline,
                            if self.scene.batches[index].mirrored {
                                &mesh_pipeline_mirrored
                            } else {
                                &mesh_pipeline
                            },
                            None,
                            0,
                        );
                    }
                    PickDraw::LineRun(stream, start, count) => {
                        draw_instance_run(
                            &mut pass,
                            &mut state,
                            self.pipelines
                                .unit_quad_buffer
                                .as_ref()
                                .expect("unit quad buffer"),
                            &self.scene.instance_streams[stream].buffer,
                            bind_group,
                            offset,
                            start,
                            count,
                            &line_instanced_pipeline,
                        );
                    }
                    PickDraw::ArcRun(stream, start, count) => {
                        draw_arc_instance_run(
                            &mut pass,
                            &mut state,
                            self.pipelines
                                .unit_quad_buffer
                                .as_ref()
                                .expect("unit quad buffer"),
                            &self.scene.arc_streams[stream].buffer,
                            bind_group,
                            offset,
                            start,
                            count,
                            &arc_pipeline,
                        );
                    }
                    PickDraw::MeshRun(chunk, start, end) => {
                        let mesh = &self.scene.mesh_chunks[chunk];
                        state.set_pipeline(
                            &mut pass,
                            if mesh.mirrored {
                                &mesh_merged_pipeline_mirrored
                            } else {
                                &mesh_merged_pipeline
                            },
                        );
                        state.set_bind_group0(&mut pass, bind_group, offset);
                        state.set_vertex_buffer(&mut pass, 0, &mesh.vertex_buffer);
                        state.set_index_buffer(&mut pass, &mesh.index_buffer);
                        pass.draw_indexed(start..end, 0, 0..1);
                    }
                }
            }
        }
        let submission = queue.submit(Some(encoder.finish()));
        device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(submission),
                timeout: Some(self.state.poll_timeout),
            })
            .map_err(|e| RenderError::Frame(format!("id pass poll failed: {e}")))?;
        Ok(())
    }
}
