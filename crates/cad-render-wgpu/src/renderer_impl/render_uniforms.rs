//! Per-frame uniform and accelerated-camera-table writes.
//!
//! Split from [`Renderer::render_with_projection`] so the render orchestrator
//! only sequences phases. Every slot index, flush range and write order matches
//! the inline implementation.

use super::render_plan::FramePlan;
use super::*;

/// Slot assignments and upload counters produced by the uniform phase.
pub(super) struct UniformOutcome {
    pub(super) stream_slots: Vec<u32>,
    pub(super) chunk_slots: Vec<u32>,
    pub(super) arc_slots: Vec<u32>,
    pub(super) mask_slots: Vec<(u32, Option<u32>)>,
    pub(super) overlay_transient_slot: Option<u32>,
    pub(super) total_slots: usize,
    pub(super) uniform_writes: u64,
    pub(super) uniform_ms: f64,
}

impl Renderer {
    /// Write this page's batch, image, stream, chunk, conic, mask and overlay
    /// uniforms into the shared arena and flush them with one `write_buffer`.
    pub(super) fn write_frame_uniforms(
        &mut self,
        projection: FrameProjection,
        camera_matrix: [f32; 16],
        light: [f32; 4],
        clear_color_value: [f32; 4],
        frame: &FramePlan,
    ) -> UniformOutcome {
        // Slots are assigned per frame in accepted order; the slot maps are
        // reused across frames to avoid a per-frame allocation.
        let uniform_started = Instant::now();
        let use_pulled = frame.use_pulled;
        let accepted_len = frame.budget_plan.accepted.len();
        if self.arena.frame_slots.len() != self.scene.batches.len() {
            self.arena
                .frame_slots
                .resize(self.scene.batches.len(), u32::MAX);
        }
        if self.arena.image_slots.len() != self.scene.images.len() {
            self.arena
                .image_slots
                .resize(self.scene.images.len(), u32::MAX);
        }
        // Upper bound for arena growth; the frame flushes only the slots it
        // actually filled (converted batches are compacted out; see below).
        // On the accelerated path the per-stream/per-chunk uniforms are replaced
        // by the pulled pipelines' shared camera uniform + storage chunk table,
        // so no stream/chunk slots are written.
        let stream_slot_count = if use_pulled {
            0
        } else {
            self.scene.instance_streams.len()
        };
        let chunk_slot_count = if use_pulled {
            0
        } else {
            self.scene.mesh_chunks.len()
        };
        // SDF conic streams draw on the universal per-run path on **every** tier,
        // so their uniform slots are always reserved.
        let arc_slot_count = self.scene.arc_streams.len();
        let draw_images = &frame.draw_images;
        let max_slots = accepted_len
            + draw_images.len()
            + stream_slot_count
            + chunk_slot_count
            + arc_slot_count
            + self.scene.masks.len()
            + masks::framed_mask_slot_count(&self.scene.masks)
            + frame.overlay_plan.drawn_batches()
            // The renderer-owned cursor's single uniform slot (not an overlay
            // batch; `drawn_batches()` excludes it).
            + usize::from(frame.overlay_plan.transient);
        let device = self.gpu.device.as_ref().expect("device").clone();
        let layout = self.pipelines.layout.as_ref().expect("uniform layout");
        self.arena
            .uniforms
            .ensure_slots(max_slots, &device, layout, &self.gpu.gpu_memory);

        // Write only this page's uniforms (rewriting every batch per continuation
        // repeats full work). Each is the transform plus the constant per-batch
        // colour/alpha, packed into the shared arena and uploaded with one
        // `write_buffer` per page. Converted streams/chunks own no per-batch
        // uniform, so their slots are skipped and legacy slots compacted.
        // World units per pixel rides the otherwise-unused `key_flags.z` word
        // (bitcast f32): the SDF conic stage floors its quad margin with it and
        // the AA line stages use it as the ramp width (`w = world_per_px` → 1.0 px
        // of linear ink). Mesh/image shaders ignore it.
        let world_per_px_bits = (projection.world_per_px() as f32).to_bits();
        // The line class may use an overridden ramp width (test hook); the SDF
        // conic class always uses the projection's real value.
        let line_wpp_bits = self
            .scene
            .line_ramp_override
            .map(f32::to_bits)
            .unwrap_or(world_per_px_bits);
        let mut legacy_slots = 0usize;
        for &index in &frame.budget_plan.accepted {
            // Only a batch that owns **no runs** needs a per-batch uniform slot:
            // the legacy `draw_batch` path is the only reader of `frame_slots`, and
            // it is taken only for a run-free batch. A batch with runs draws through
            // its runs (stream/chunk/arc slots) and a fully-culled one emits
            // nothing at all, so both are skipped. `class` is a cache-resident byte
            // instead of the ~200-byte `GpuBatch` the old scan read per batch.
            // `accepted` is a base-only prefix (`< base_end`), exactly the range
            // `batch_facts` describes.
            if self.scene.batch_facts.class[index] != 0 {
                continue;
            }
            let batch = &self.scene.batches[index];
            let (m, [r, g, b], alpha) = (
                projection.batch_matrix(batch.origin),
                renderer_color(batch.color),
                clamp_alpha(batch.alpha),
            );
            let key_flags = [batch.pick_key, batch.instance_flags(), line_wpp_bits, 0];
            let uniform = self.batch_uniform(batch, &m, [r, g, b, alpha], key_flags);
            self.arena.uniforms.write_slot(legacy_slots, &uniform);
            self.arena.frame_slots[index] = legacy_slots as u32;
            legacy_slots += 1;
        }

        // Image slots follow the geometry slots in the same page upload; the
        // per-image display transfer rides their `key_flags.z`/`.w` words.
        images::write_image_uniforms(
            &self.scene.images,
            draw_images,
            &mut self.arena.image_slots,
            &mut self.arena.uniforms,
            camera_matrix,
            clear_color_value,
            light,
            legacy_slots,
        );

        // Instanced line streams: one uniform slot per **visible** stream,
        // carrying the stream's fixed-point origin through the same `f64` camera
        // subtraction as a legacy batch (see `FrameProjection::batch_matrix_f64`).
        // Every run of a stream shares it, so streams — not batches — bound this
        // cost. A culled stream's runs are never drawn, so its slot is skipped and
        // its `stream_slots` entry stays `u32::MAX` (never bound by a draw).
        // Skipped entirely on the accelerated path, which writes the equivalent
        // per-chunk translation table into its storage buffer instead.
        //
        // Each surviving entry's uniform is byte-identical to the
        // pre-skip layout; only the (purely internal) slot index changes, and the
        // `flush` range shrinks to the compacted count. These classes carry their
        // colour per instance or per vertex, so their uniform tint is opaque white.
        let mut next_slot = legacy_slots + draw_images.len();
        let mut stream_slots: Vec<u32> = vec![u32::MAX; stream_slot_count];
        for (s, slot) in stream_slots.iter_mut().enumerate() {
            if !frame.cull.stream_visible(s) {
                continue;
            }
            *slot = next_slot as u32;
            let matrix = projection.batch_matrix_f64(self.scene.instance_streams[s].origin);
            // The instanced shader ignores the uniform tint (colour and the pick
            // key are per-instance) but the layout keeps them; write opaque white
            // and a zero key, and the SDF ramp width in `key_flags.z`.
            let uniform = self.stream_uniform(
                &matrix,
                [0, 0, line_wpp_bits, 0],
                light,
                self.scene.instance_streams[s].origin,
            );
            self.arena.uniforms.write_slot(next_slot, &uniform);
            next_slot += 1;
        }

        // Merged mesh chunks: one uniform slot per **visible** chunk, carrying the
        // chunk's fixed-point origin through the same `f64` camera subtraction. The
        // tint is opaque white because the per-batch colour is baked into each
        // vertex. A culled chunk's runs are never drawn, so its slot is skipped.
        let mut chunk_slots: Vec<u32> = vec![u32::MAX; chunk_slot_count];
        for (c, slot) in chunk_slots.iter_mut().enumerate() {
            if !frame.cull.mesh_visible(c) {
                continue;
            }
            *slot = next_slot as u32;
            let matrix = projection.batch_matrix_f64(self.scene.mesh_chunks[c].origin);
            let uniform = self.stream_uniform(
                &matrix,
                [0, 0, 0, 0],
                light,
                self.scene.mesh_chunks[c].origin,
            );
            self.arena.uniforms.write_slot(next_slot, &uniform);
            next_slot += 1;
        }

        // SDF conic streams: one uniform slot per **visible** stream, carrying the
        // stream's fixed-point origin through the same `f64` camera subtraction as a
        // legacy batch. The tint is opaque white and the key 0: colour and the pick
        // key are per-instance. A culled conic stream's runs are never drawn, so its
        // slot is skipped.
        let mut arc_slots: Vec<u32> = vec![u32::MAX; arc_slot_count];
        // World units per pixel travels in the otherwise-unused `key_flags.z` word
        // (bitcast f32) so the SDF conic vertex stage can floor its quad margin
        // at ~2 px for small on-screen circles (see `shaders/arc.wgsl`).
        for (a, slot) in arc_slots.iter_mut().enumerate() {
            if !frame.cull.arc_visible(a) {
                continue;
            }
            *slot = next_slot as u32;
            let matrix = projection.batch_matrix_f64(self.scene.arc_streams[a].origin);
            let uniform = self.stream_uniform(
                &matrix,
                [0, 0, world_per_px_bits, 0],
                light,
                self.scene.arc_streams[a].origin,
            );
            self.arena.uniforms.write_slot(next_slot, &uniform);
            next_slot += 1;
        }
        // Wipeout mask uniforms: one fill slot per resident mask, plus one
        // frame slot per framed mask (the frame colour travels there). The
        // clear colour is the same value the image loop packed for fade.
        let (mask_slots, mut next_slot) = masks::write_mask_uniforms(
            &self.scene.masks,
            &mut self.arena.uniforms,
            &projection,
            clear_color_value,
            light,
            line_wpp_bits,
            next_slot,
        );
        // Overlay uniforms: one slot per overlay batch, after every base slot.
        // The overlay is legacy geometry (no runs), so the legacy per-batch
        // `draw_batch` path is its only reader; the shape is identical to the
        // base legacy loop above so the same shaders/tint apply. The transient
        // sentinel is skipped and gets its own single slot.
        let (next_after_overlay, overlay_transient_slot) = Self::write_overlay_uniforms(
            &self.scene.batches,
            &mut self.arena.frame_slots,
            &mut self.arena.uniforms,
            &projection,
            light,
            line_wpp_bits,
            next_slot,
            &frame.overlay_plan,
            self.scene.cursor_transient.as_ref(),
        );
        next_slot = next_after_overlay;
        // One `Queue::write_buffer` per page (vs. one per batch), reported as
        // `FrameStats::uniform_writes`. Only the compacted slot count is flushed.
        let total_slots = next_slot;
        let queue = self.gpu.queue.as_ref().expect("queue");
        let uniform_writes = self.arena.uniforms.flush(queue, total_slots);
        let uniform_ms = uniform_started.elapsed().as_secs_f64() * 1000.0;

        UniformOutcome {
            stream_slots,
            chunk_slots,
            arc_slots,
            mask_slots,
            overlay_transient_slot,
            total_slots,
            uniform_writes,
            uniform_ms,
        }
    }

    /// Write the accelerated tier's per-frame camera uniform and the resident
    /// stream/chunk translation tables. These are the only per-frame writes the
    /// pulled path issues; the static storage buffers are never rewritten on a
    /// camera move.
    pub(super) fn write_pulled_camera_tables(
        &self,
        projection: FrameProjection,
        light: [f32; 4],
        use_pulled: bool,
    ) {
        if !use_pulled {
            return;
        }
        let queue = self.gpu.queue.as_ref().expect("queue");
        if let Some(camera_buffer) = self.pipelines.pulled_camera_buffer.as_ref() {
            let mut columns = pulled_camera_columns(
                projection,
                light,
                self.fog_words(),
                self.state.last_camera_position.unwrap_or([0.0; 3]),
            );
            // The line class may use an overridden ramp width (test hook).
            if let Some(w) = self.scene.line_ramp_override {
                columns[3][0] = w;
            }
            queue.write_buffer(camera_buffer, 0, &pulled_camera_bytes(&columns));
        }
        if let (Some(pulled), false) = (
            self.scene.pulled_lines.as_ref(),
            self.scene.instance_streams.is_empty(),
        ) {
            let table: Vec<[f32; 4]> = self
                .scene
                .instance_streams
                .iter()
                .map(|stream| chunk_transform_column(projection, stream.origin))
                .collect();
            queue.write_buffer(&pulled.chunk_table, 0, &chunk_transform_bytes(&table));
        }
        if let (Some(pulled), false) = (
            self.scene.pulled_mesh.as_ref(),
            self.scene.mesh_chunks.is_empty(),
        ) {
            let table: Vec<[f32; 4]> = self
                .scene
                .mesh_chunks
                .iter()
                .map(|chunk| chunk_transform_column(projection, chunk.origin))
                .collect();
            queue.write_buffer(&pulled.chunk_table, 0, &chunk_transform_bytes(&table));
        }
    }
}
