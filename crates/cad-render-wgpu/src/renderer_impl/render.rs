use super::*;

impl Renderer {
    pub(super) fn render_with_projection(
        &mut self,
        projection: FrameProjection,
        camera_matrix: [f32; 16],
        camera_position: [f32; 3],
        light: [f32; 4],
        target: &RenderTarget,
        retain_progressive_page: bool,
    ) -> Result<FrameStats, RenderError> {
        // CPU-path timer: plan + uniforms + encode + submit. Stopped right after
        // `queue.submit` so the blocking device poll below is never counted as
        // CPU work.
        let cpu_started = Instant::now();
        // Phase 1: device-loss gate, light resolution, view bookkeeping and the
        // frame-constant tables (target, cursor buffer, selection flags, mask
        // ring). Returns the effective light for the rest of the frame.
        let light =
            self.prepare_render_frame(projection, camera_matrix, camera_position, light, target)?;
        // ADR-0114 P1: refine resident mesh-texture mip levels for this view
        // before planning draws. Bounded work (a few rebuilds per frame); a
        // failure is recorded as a named texture fallback, never a dead frame.
        let _ = self.refresh_texture_residency(projection, camera_position, target);
        // Missing pipeline/attachment checks run before any scratch buffer is
        // taken, exactly as the inline path did.
        self.ensure_frame_resources()?;
        let clear_color_value = target.clear_color();
        // Phase 2: draw-order cache, progressive restart, cull, image
        // reservation, page plan and draw-organisation decision.
        let mut frame = self.plan_render_frame(
            projection,
            camera_matrix,
            camera_position,
            retain_progressive_page,
            clear_color_value,
        )?;
        // ADR-0114 P4: native compute cluster culling runs before the visible
        // pass. Queue order makes the indirect args/count readable; the no-op
        // path (wasm/unsupported) draws the selected level whole.
        self.encode_mesh_cluster_cull(projection, &frame.cull);
        // Phase 3: this page's uniforms, then the accelerated camera tables.
        let uniforms =
            self.write_frame_uniforms(projection, camera_matrix, light, clear_color_value, &frame);
        self.write_pulled_camera_tables(projection, light, frame.use_pulled);
        // Cast-shadow depth pass (native wgpu): its own command buffer, submitted
        // before the visible pass so queue order makes the map readable in the
        // same frame. `None` when off/2D/empty; the shaders then bind the dummy
        // group and return an exact factor of 1.0.
        let shadow_encoder = self.encode_shadow_pass(&frame);
        let shadow_frame = self.shadow_frame(frame.shadow.as_ref());

        let msaa = self.targets.msaa_samples > 1;
        // At n× the base pass resolves directly into the presented 1× target;
        // masks move to the overlay pass (1×) so their boundary never blends with
        // hidden geometry. At 1× everything keeps the historical order.
        let resolve_target =
            msaa.then_some(self.targets.overlay_view.as_ref().expect("overlay view"));
        let base_mask_slots: &[(u32, Option<u32>)] = if msaa { &[] } else { &uniforms.mask_slots };
        let overlay_mask_slots: &[(u32, Option<u32>)] =
            if msaa { &uniforms.mask_slots } else { &[] };
        // Phase 4: encode the base page (or retained base), copy it into the
        // presented target and composite the transient overlay.
        let queue = self
            .gpu
            .queue
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("renderer not initialized".into()))?
            .clone();
        let device = self.gpu.device.as_ref().expect("device");
        let line_pipeline = self
            .pipelines
            .line_pipeline
            .as_ref()
            .expect("line pipeline");
        let line_instanced_pipeline = self
            .pipelines
            .line_instanced_pipeline
            .as_ref()
            .expect("line instanced pipeline");
        let arc_pipeline = self.pipelines.arc_pipeline.as_ref().expect("arc pipeline");
        let unit_quad_buffer = self
            .pipelines
            .unit_quad_buffer
            .as_ref()
            .expect("unit quad buffer");
        let mesh_pipeline = self
            .pipelines
            .mesh_pipeline
            .as_ref()
            .expect("mesh pipeline");
        let mesh_pipeline_mirrored = self
            .pipelines
            .mesh_pipeline_mirrored
            .as_ref()
            .expect("mesh mirrored pipeline");
        let mesh_pipeline_transparent = self
            .pipelines
            .mesh_pipeline_transparent
            .as_ref()
            .expect("mesh transparent pipeline");
        let mesh_pipeline_mirrored_transparent = self
            .pipelines
            .mesh_pipeline_mirrored_transparent
            .as_ref()
            .expect("mesh mirrored transparent pipeline");
        let mesh_pipeline_merged = self
            .pipelines
            .mesh_pipeline_merged
            .as_ref()
            .expect("mesh merged pipeline");
        let mesh_pipeline_merged_mirrored = self
            .pipelines
            .mesh_pipeline_merged_mirrored
            .as_ref()
            .expect("mesh merged mirrored pipeline");
        let image_pipeline = self
            .pipelines
            .image_pipeline
            .as_ref()
            .expect("image pipeline");
        let view = self.targets.target_view.as_ref().expect("target view");
        let depth_view = self.targets.depth_view.as_ref().expect("depth view");
        let overlay_view = self.targets.overlay_view.as_ref().expect("overlay view");
        let overlay_depth_view = self
            .targets
            .overlay_depth_view
            .as_ref()
            .expect("overlay depth view");

        let base_outcome = self.encode_frame(
            device,
            view,
            resolve_target,
            depth_view,
            frame.clear_color,
            frame.clear_depth,
            clear_color_value,
            frame.use_pulled,
            &frame.opaque,
            &frame.transparent,
            &frame.draw_images,
            &frame.cull,
            &uniforms.stream_slots,
            &uniforms.chunk_slots,
            &uniforms.arc_slots,
            base_mask_slots,
            false,
            // The base pass never draws the renderer-owned transient cursor.
            None,
            line_pipeline,
            line_instanced_pipeline,
            arc_pipeline,
            mesh_pipeline,
            mesh_pipeline_mirrored,
            mesh_pipeline_transparent,
            mesh_pipeline_mirrored_transparent,
            mesh_pipeline_merged,
            mesh_pipeline_merged_mirrored,
            image_pipeline,
            unit_quad_buffer,
            &shadow_frame,
        );
        let mut encoder = base_outcome.encoder;
        // Capture the split sizes before the scratch Vecs are returned to `self`
        // below.
        let opaque_batches = frame.opaque.len();
        let transparent_batches = frame.transparent.len();
        // Converted batches own no per-batch draw; they contribute coalesced
        // instanced draws and/or merged mesh draws instead (a batch over a cap
        // contributes one draw per run). Everything else stays one draw per batch.
        let legacy_opaque = opaque_batches.saturating_sub(base_outcome.converted_batches);
        // Every resident mask is one draw in the frame's final pass, whatever the
        // page; a framed mask adds its boundary draw after the fill.
        let (mask_draws, mask_frames) = masks::mask_draw_counts(&self.scene.masks);

        // Present the copy of the base plus the transient overlay (see
        // `overlay.rs`). At 1× the copy runs on every render, even when the base
        // page is a continuation and even when there is no overlay; at n× the
        // base pass's resolve target already wrote the presented texture.
        if !msaa {
            self.copy_base_to_overlay(&mut encoder);
        }

        let submit_started = Instant::now();
        // Measurement-only: close the bracket, resolve the two queries and copy
        // the ticks into the reusable `MAP_READ` buffer — all on the base
        // encoder/submission (no extra submit). The copy perturbs the frame; it
        // exists only under the explicit opt-in. The overlay pass below runs in a
        // later submission and is not part of the measured bracket.
        if let Some(gpu_time) = self.gpu.gpu_time.as_ref() {
            encoder.write_timestamp(&gpu_time.query_set, 1);
            encoder.resolve_query_set(&gpu_time.query_set, 0..2, &gpu_time.resolve, 0);
            encoder.copy_buffer_to_buffer(&gpu_time.resolve, 0, &gpu_time.readback, 0, 16);
        }
        // Submission 1: the cast-shadow depth map (when planned), then the base
        // page (or retained base) + the base→overlay copy. Queue order guarantees
        // the map is complete before any visible mesh shader samples it.
        let mut commands = Vec::with_capacity(2);
        if let Some(shadow) = shadow_encoder {
            commands.push(shadow.finish());
        }
        commands.push(encoder.finish());
        queue.submit(commands);

        // Submission 2: composite the transient overlay into the presented
        // target (queue order guarantees the copied base is visible first).
        // The renderer-owned cursor contributes exactly one instanced draw when
        // present (one instance per packed segment, bounded to 6).
        let transient_draw = match (
            uniforms.overlay_transient_slot,
            self.scene.cursor_transient_buffer.as_ref(),
        ) {
            (Some(slot), Some(buffer)) if frame.overlay_plan.transient => {
                let count = (self.scene.cursor_transient_packed.len()
                    / self.transient_line_stride() as usize) as u32;
                (count > 0).then_some((buffer, count, slot))
            }
            _ => None,
        };
        let overlay = self.encode_overlay_pass(
            &queue,
            device,
            overlay_view,
            overlay_depth_view,
            clear_color_value,
            &frame.overlay_plan,
            overlay_mask_slots,
            msaa,
            transient_draw,
        );
        let submission = overlay.submission;
        // Draw-time texture failures (both passes) must stay observable.
        self.scene.mesh_texture_fallbacks = merged_texture_fallbacks(
            &base_outcome.mesh_texture_fallbacks,
            &overlay.mesh_texture_fallbacks,
        );
        let submit_ms = submit_started.elapsed().as_secs_f64() * 1000.0;
        // Overlay batches are staged legacy, so each is exactly one per-batch
        // draw (its class is 0). The renderer-owned transient cursor adds one
        // instanced draw. Adding both keeps the documented
        // `legacy_opaque_draws + arc + instanced + mesh + transparent + images +
        // transient == draw_calls` identity true for the presented frame.
        let draw_calls = (legacy_opaque
            + base_outcome.instanced_draws as usize
            + base_outcome.mesh_draws as usize
            + base_outcome.arc_draws as usize
            + transparent_batches
            + frame.draw_images.len()
            + mask_draws as usize
            + mask_frames as usize
            + overlay.draw_calls
            + overlay.transient_draws as usize) as u64;
        let encode_ms = base_outcome.encode_ms + overlay.encode_ms;
        // Every state-setting call actually issued this frame (both passes).
        // `legacy_opaque_draws` includes the overlay's per-batch draws.
        let set_pipeline_calls =
            base_outcome.encode_state.tally.set_pipeline_calls + overlay.set_pipeline_calls;
        let set_bind_group_calls =
            base_outcome.encode_state.tally.set_bind_group_calls + overlay.set_bind_group_calls;
        let set_vertex_buffer_calls = base_outcome.encode_state.tally.set_vertex_buffer_calls
            + overlay.set_vertex_buffer_calls;
        let set_index_buffer_calls =
            base_outcome.encode_state.tally.set_index_buffer_calls + overlay.set_index_buffer_calls;
        let legacy_opaque_draws = (legacy_opaque + overlay.opaque_batches) as u64;
        let opaque_batches = opaque_batches + overlay.opaque_batches;
        let transparent_batches = transparent_batches + overlay.transparent_batches;
        let invisible_batches = frame.invisible_batches + overlay.invisible_batches;
        let instanced_draws = base_outcome.instanced_draws;
        let instanced_batches = base_outcome.instanced_batches;
        let mesh_draws = base_outcome.mesh_draws;
        let merged_mesh_batches = base_outcome.merged_mesh_batches;
        let arc_draws = base_outcome.arc_draws;
        let arc_batches = base_outcome.arc_batches;
        // Request the timestamp readback mapping before the blocking poll below,
        // so that poll completes it (blocking readback strategy: no second poll).
        if let Some(gpu_time) = self.gpu.gpu_time.as_ref() {
            gpu_time
                .readback
                .slice(0..16)
                .map_async(wgpu::MapMode::Read, |_| {});
        }
        // Stop the CPU timer here: everything above is the render thread's CPU
        // work (plan/cache, uniforms, encode, submit). The poll below blocks on
        // the GPU and is not CPU time.
        let cpu_ms = cpu_started.elapsed().as_secs_f64() * 1000.0;
        // Distinguish device loss from a bad frame. A bounded wait classifies
        // the submission; the host's device-lost callback is the authoritative
        // loss signal (see `note_device_lost`).
        let wait_started = Instant::now();
        let outcome = self.device_scope_outcome(device, submission);
        let wait_ms = wait_started.elapsed().as_secs_f64() * 1000.0;
        // Measurement-only readback: the blocking poll above has completed the
        // mapping requested right after submit, so this reads ticks without a
        // second blocking wait. `None` when measurement is off, unsupported, or
        // the mapping did not complete (never an estimate).
        let gpu_ms = self.read_gpu_time_ms(&queue);
        self.state.draw_calls = draw_calls;
        match outcome {
            ScopeOutcome::Clean => {}
            ScopeOutcome::FrameError => {
                return Err(RenderError::Frame(
                    "frame rejected by GPU validation".into(),
                ));
            }
            ScopeOutcome::DeviceLost => {
                let report = self.note_device_lost("GPU device lost while rendering");
                return Err(report);
            }
        }
        if let Some(progressive) = &mut self.scene.progressive_frame {
            progressive.cursor += frame.budget_plan.accepted.len();
        }
        // Adaptive page-budget feedback: fold this frame's measured cost in.
        // Only a frame that accepted page work is a signal, and only when pacing
        // is active (progressive + a completion signal); camera moves never reset
        // the controller, so a pan keeps feeding it. `accepted` counts only
        // batches with a **surviving** run (a culled chunk's batch is not work),
        // so a page whose accepted batches were all culled is not a cost
        // observation.
        // Same predicate as `batch_has_visible_work`, but the compact per-frame
        // encode mask avoids a scattered ~200 B `GpuBatch` read per accepted
        // batch (a deep-zoom page accepts the whole ordered set).
        let accepted_with_work = self.accepted_with_work(&frame.budget_plan.accepted);
        if frame.pacing_mode == pacing::PacingMode::Active && accepted_with_work > 0 {
            let sample = pacing::Sample {
                cpu_ms,
                wait_ms,
                accepted: accepted_with_work,
                restart: self.state.pacing_restart_pending,
            };
            let (next, _) = pacing::step(self.state.pacing, sample);
            self.state.pacing = next;
            self.state.pacing_restart_pending = false;
        }
        // Return the scratch index buffers so the next frame reuses them.
        self.arena.scratch_opaque = std::mem::take(&mut frame.opaque);
        self.arena.scratch_transparent = std::mem::take(&mut frame.transparent);
        // Publish this frame's edge-LOD counters on the residency snapshot so a
        // host reading `RenderResidencyStats` sees the same numbers as
        // `FrameStats` (ADR-0114 P0/D2).
        self.scene.residency.stats.edge_segments_total = frame.cull.edge_segments_total;
        self.scene.residency.stats.edge_segments_skipped = frame.cull.edge_segments_skipped;
        self.scene.residency.stats.edge_pixels_skipped = frame.cull.edge_pixels_skipped;
        self.scene.residency.stats.mesh_clusters_total = frame.cull.mesh_clusters_total;
        self.scene.residency.stats.mesh_clusters_selected = frame.cull.mesh_clusters_selected;
        self.scene.residency.stats.mesh_cluster_error_px = frame.cull.mesh_cluster_error_px;
        self.scene.residency.stats.mesh_triangles_selected = frame.cull.mesh_triangles_selected;
        Ok(FrameStats {
            cpu_ms,
            gpu_ms,
            gpu_time: self.gpu.gpu_time_state,
            draw_calls,
            transient_draws: overlay.transient_draws,
            legacy_opaque_draws,
            uniform_writes: uniforms.uniform_writes,
            uploaded_bytes: self.state.uploaded_bytes,
            vertices: frame.budget_plan.usage.vertices,
            triangles: frame.budget_plan.usage.triangles,
            over_budget: frame.budget_plan.over_budget,
            budget_scale: frame.paced_scale,
            budget_target_ms: self.state.pacing.target_ms,
            budget_cost_ema_ms: frame.pacing_cost_ema_ms,
            budget_vertices: frame.active_budget.max_vertices,
            budget_triangles: frame.active_budget.max_triangles,
            pacing: frame.pacing_mode.as_str(),
            opaque_batches,
            transparent_batches,
            invisible_batches,
            image_batches: frame.draw_images.len(),
            mask_draws,
            mask_frames,
            cull_chunks_total: frame.cull.total() as u64,
            cull_chunks_kept: frame.cull.kept(),
            lineweight_not_drawn: frame.lineweight_not_drawn.clone(),
            lineweight_reason: lineweight_reason(&frame.lineweight_not_drawn),
            plan_ms: frame.plan_ms,
            uniform_ms: uniforms.uniform_ms,
            encode_ms,
            submit_ms,
            wait_ms,
            set_pipeline_calls,
            set_bind_group_calls,
            set_vertex_buffer_calls,
            set_index_buffer_calls,
            uniform_slots: uniforms.total_slots,
            progressive_restarts: frame.progressive_restarts,
            instanced_draws,
            instanced_batches,
            instance_streams: self.scene.instance_streams.len(),
            mesh_draws,
            merged_mesh_batches,
            mesh_chunks: self.scene.mesh_chunks.len(),
            arc_draws,
            arc_batches,
            arc_streams: self.scene.arc_streams.len(),
            arc_instances: self
                .scene
                .arc_streams
                .iter()
                .map(|stream| u64::from(stream.instance_count))
                .sum(),
            tier: self.scene.render_tier,
            accelerated: frame.use_pulled,
            accelerated_draws: if frame.use_pulled {
                instanced_draws + mesh_draws
            } else {
                0
            },
            line_odd_vertex_skips: self.state.line_odd_vertex_skips,
            edge_segments_total: frame.cull.edge_segments_total,
            edge_segments_skipped: frame.cull.edge_segments_skipped,
            edge_pixels_skipped: frame.cull.edge_pixels_skipped,
            pulled_state: self.scene.pulled_state.clone(),
        })
    }

    /// Fail with the same `NotInitialized` errors as the inline frame path when a
    /// resource is missing. Nothing here mutates renderer state, so the caller can
    /// re-borrow the pipelines at the encode site.
    pub(super) fn ensure_frame_resources(&self) -> Result<(), RenderError> {
        if self.gpu.queue.is_none() {
            return Err(RenderError::NotInitialized(
                "renderer not initialized".into(),
            ));
        }
        // The inline frame path unwrapped the device after the queue check; keep
        // that same precondition (a missing device here is a programming error,
        // not a classified frame error).
        let _device = self.gpu.device.as_ref().unwrap();
        if self.pipelines.line_pipeline.is_none()
            || self.pipelines.line_instanced_pipeline.is_none()
            || self.pipelines.arc_pipeline.is_none()
            || self.pipelines.unit_quad_buffer.is_none()
            || self.pipelines.mesh_pipeline.is_none()
            || self.pipelines.mesh_pipeline_mirrored.is_none()
            || self.pipelines.mesh_pipeline_transparent.is_none()
            || self.pipelines.mesh_pipeline_mirrored_transparent.is_none()
            || self.pipelines.mesh_pipeline_merged.is_none()
            || self.pipelines.mesh_pipeline_merged_mirrored.is_none()
            || self.pipelines.image_pipeline.is_none()
        {
            return Err(RenderError::NotInitialized(
                "renderer resources missing".into(),
            ));
        }
        if self.targets.target_view.is_none() {
            return Err(RenderError::NotInitialized(
                "renderer target missing".into(),
            ));
        }
        if self.targets.depth_view.is_none() {
            return Err(RenderError::NotInitialized(
                "renderer depth target missing".into(),
            ));
        }
        if self.targets.overlay_view.is_none() {
            return Err(RenderError::NotInitialized(
                "renderer overlay view missing".into(),
            ));
        }
        if self.targets.overlay_depth_view.is_none() {
            return Err(RenderError::NotInitialized(
                "renderer overlay depth target missing".into(),
            ));
        }
        if self.pipelines.layout.is_none() {
            return Err(RenderError::NotInitialized(
                "renderer uniform layout missing".into(),
            ));
        }
        Ok(())
    }
}
