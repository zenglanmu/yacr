#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// Flush the queue's pending `write_buffer` staging.
    ///
    /// wgpu keeps every `Queue::write_buffer` in its pending-writes staging
    /// until a submission. A progressive full-scene upload stages the whole
    /// scene across many owner ticks before the single commit, so without an
    /// intermediate submit the host retains one staged copy of every uploaded
    /// byte until the first frame — a peak proportional to the scene, not to one
    /// chunked piece.
    ///
    /// An empty submit performs no GPU work: it is the documented point where
    /// wgpu flushes (and recycles) its staging buffers. Callers use this between
    /// bounded staging slices so the peak stays O(piece), exactly like the
    /// materialisation it stages.
    pub fn flush_upload_writes(&self) {
        if let Some(queue) = self.gpu.queue.as_ref() {
            queue.submit(std::iter::empty());
        }
    }

    /// The single run-free-suffix predicate shared by every commit fast path (A1
    /// keeps the base draw plan/facts, A2 skips GC, A3 skips the pulled rebuild).
    ///
    /// `is_run_free_suffix_commit(keep_prefix, base_end, prepared)` is
    /// `keep_prefix > 0 && keep_prefix >= base_end_before_commit && base_end ==
    /// base_end_before_commit && prepared.instances/arcs/mesh_chunks are empty`.
    /// The engine's suffix commit produces
    /// `keep_prefix == base_end == the old base_end`; a partial keep inside the
    /// base (`keep_prefix ∈ (0, base_end)`) is a base change, not a suffix.
    ///
    /// `prepared_has_runs` is the defensive `!prepared.instances.is_empty() ||
    /// !prepared.arcs.is_empty() || !prepared.mesh_chunks.is_empty()` check: even
    /// though a true suffix can only carry run-free overlay batches (converted
    /// overlay batches are rejected above), a future staging change can never make
    /// a run-carrying upload take the GC/pulled skip.
    pub(crate) fn run_free_suffix(
        keep_prefix: usize,
        base_end: usize,
        base_end_before_commit: usize,
        prepared_has_runs: bool,
    ) -> bool {
        keep_prefix > 0
            && keep_prefix >= base_end_before_commit
            && base_end == base_end_before_commit
            && !prepared_has_runs
    }

    /// Whether this commit touches the resident base prefix. The engine's suffix
    /// commit (`keep_prefix == base_end == the old base_end`) is the only false
    /// case; a partial keep inside the base (`keep_prefix < base_end`) and any
    /// changed base boundary are base changes.
    pub(crate) fn commit_changes_base(
        keep_prefix: usize,
        base_end: usize,
        base_end_before_commit: usize,
    ) -> bool {
        keep_prefix < base_end || base_end != base_end_before_commit
    }

    // Upload CPU batches as static GPU buffers (once per change).
    //
    // Mesh batches get an index buffer and a repaired normal buffer; line
    // batches keep the position-only layout.
    pub fn upload(&mut self, delta: &SceneDelta) -> CadResult<()> {
        let prepared = self.prepare_upload(delta)?;
        self.commit_upload(prepared, self.scene.batches.len())?;
        // Wipeout masks are a separate resident set, exactly like images: a full
        // scene upload replaces them wholesale (ADR 0022). Hosts that stage and
        // commit geometry themselves call `upload_masks` on their base change.
        self.upload_masks(&delta.masks)
    }

    /// Atomically replace the suffix after `keep_prefix` (0 replaces the scene).
    /// This supports independently updating an annotation overlay while keeping
    /// base drawing buffers. A stale-device upload cannot be published.
    ///
    /// Compatibility entry point: the **whole resulting resident scene is base**
    /// (no overlay range), which is how every pre-base/overlay direct caller
    /// behaved. Hosts with a real transient overlay use
    /// [`Renderer::commit_upload_with_base`] so the overlay stays out of the base
    /// target and the base walk is not reset.
    pub fn commit_upload(&mut self, prepared: PreparedUpload, keep_prefix: usize) -> CadResult<()> {
        let base_end = keep_prefix.saturating_add(prepared.batches.len());
        self.commit_upload_with_base(prepared, keep_prefix, base_end)
    }

    /// Commit with an explicit base/overlay split: base batches are
    /// `[0, base_end)`, the transient overlay is `[base_end, batch_count)`.
    ///
    /// A true suffix commit (`keep_prefix > 0` and an unchanged `base_end`) keeps
    /// `progressive_frame` intact (the base prefix indices are unchanged) and
    /// touches neither the base targets nor pacing: the next render only
    /// recomposites the overlay on top of the resident base. A base change
    /// (`keep_prefix == 0`, or a changed `base_end`) drops the frame so the base
    /// walk restarts.
    ///
    /// Overlay batches must be staged with
    /// [`Renderer::prepare_upload_batches_legacy`]; the overlay pass draws them
    /// with per-batch uniforms only (no stream/chunk/arc slots).
    pub fn commit_upload_with_base(
        &mut self,
        mut prepared: PreparedUpload,
        keep_prefix: usize,
        base_end: usize,
    ) -> CadResult<()> {
        if self.gpu.device.as_ref() != Some(&prepared.device)
            || prepared.device_generation != self.state.device_generation
            || self.state.device_lost
            || keep_prefix > self.scene.batches.len()
        {
            return Err(CadError::StaleResult);
        }
        let new_total = keep_prefix + prepared.batches.len();
        if base_end > new_total || base_end < keep_prefix {
            return Err(CadError::InvalidInput(format!(
                "base_end {base_end} is outside the committed range \
                 [{keep_prefix}, {new_total})"
            )));
        }
        // The overlay pass binds per-batch uniforms only (no stream/chunk/arc
        // slots), so an overlay batch with converted runs could not be drawn.
        // Reject it explicitly instead of dropping or corrupting geometry.
        let staged_overlay = &prepared.batches[base_end - keep_prefix..];
        if staged_overlay.iter().any(|batch| {
            !batch.instanced.is_empty() || !batch.mesh_runs.is_empty() || !batch.arc_runs.is_empty()
        }) {
            return Err(CadError::InvalidInput(
                "overlay batches must be staged with prepare_upload_batches_legacy \
                 (converted runs have no overlay draw path)"
                    .into(),
            ));
        }
        // The base end **before** this commit. A base change is anything that
        // touches the resident base prefix: a partial keep inside the base
        // (`keep_prefix < base_end`), or a different base boundary. The engine's
        // suffix commit is exactly `keep_prefix == base_end == the old base_end`;
        // `keep_prefix ∈ (0, base_end)` is a base change even though a prefix is
        // kept.
        let base_end_before_commit = self.scene.base_end;
        // The single run-free-suffix predicate every fast path below shares (A1
        // keeps the base draw plan, A2 skips GC, A3 skips the pulled rebuild).
        let run_free_suffix = Self::run_free_suffix(
            keep_prefix,
            base_end,
            base_end_before_commit,
            !prepared.instances.is_empty()
                || !prepared.arcs.is_empty()
                || !prepared.mesh_chunks.is_empty(),
        );
        // `commit_started` covers the incoming reference collection and the
        // admission (prefix scans/allocs) below plus the staging/append/commit, so
        // `CommitTiming::total_us >= the sum of the substages` (it additionally
        // covers those prefix scans/allocs and the append). It begins **after** the
        // stale-validation guard above, which is therefore not attributed to any
        // substage or to `total_us` (negligible, and deliberately unclaimed).
        let commit_started = Instant::now();
        // The **new (incoming)** suffix's rebased resource references (for the
        // ownership proof): the prepared runs are rebased onto the current
        // resource counts.
        let incoming = IncomingResources {
            streams: prepared
                .batches
                .iter()
                .flat_map(|batch| {
                    batch
                        .instanced
                        .iter()
                        .map(|run| run.stream + self.scene.instance_streams.len() as u32)
                })
                .collect(),
            meshes: prepared
                .batches
                .iter()
                .flat_map(|batch| {
                    batch
                        .mesh_runs
                        .iter()
                        .map(|run| run.chunk + self.scene.mesh_chunks.len() as u32)
                })
                .collect(),
            arcs: prepared
                .batches
                .iter()
                .flat_map(|batch| {
                    batch
                        .arc_runs
                        .iter()
                        .map(|run| run.stream + self.scene.arc_streams.len() as u32)
                })
                .collect(),
        };
        // Admission is computed **before** any mutation, from the renderer's own
        // retained state (never from the caller's `base_changed` alone). A
        // run-free suffix with a coherent retained pulled state skips the whole
        // pulled rebuild: nothing was appended/renumbered/removed, so the
        // retained segments/chunk table/bind groups stay valid.
        let skip_pulled = self.try_skip_pulled_rebuild(run_free_suffix);
        let fast = if skip_pulled {
            None
        } else {
            Some(self.pulled_fastpath_plan(keep_prefix, &incoming))
        };
        // Re-base the prepared streams' run indices onto the existing streams so
        // a kept prefix's converted batches keep pointing at valid buffers.
        let rebase_started = Instant::now();
        let base = self.scene.instance_streams.len() as u32;
        for batch in &mut prepared.batches {
            for run in &mut batch.instanced {
                run.stream += base;
            }
        }
        let mesh_base = self.scene.mesh_chunks.len() as u32;
        for batch in &mut prepared.batches {
            for run in &mut batch.mesh_runs {
                run.chunk += mesh_base;
            }
        }
        // Re-base the prepared conic runs onto the existing conic streams.
        let arc_base = self.scene.arc_streams.len() as u32;
        for batch in &mut prepared.batches {
            for run in &mut batch.arc_runs {
                run.stream += arc_base;
            }
        }
        let rebase_us = rebase_started.elapsed().as_micros() as u64;
        let append_started = Instant::now();
        self.state.instance_stream_uploads += prepared.instances.len() as u64;
        self.state.arc_stream_uploads += prepared.arcs.len() as u64;
        self.state.arc_degenerate_skips += prepared.arc_degenerate_skips;
        self.state.line_odd_vertex_skips += prepared.line_odd_vertex_skips;
        self.state.mesh_chunk_uploads += prepared.mesh_chunks.len() as u64;
        self.scene.instance_streams.append(&mut prepared.instances);
        self.scene.arc_streams.append(&mut prepared.arcs);
        self.scene.mesh_chunks.append(&mut prepared.mesh_chunks);
        // The pick keys of the batches this commit drops (the replaced suffix):
        // the pick table retires exactly these entries incrementally instead of
        // rebuilding over the whole resident scene.
        let retired_pick_keys: Vec<u32> = self.scene.batches[keep_prefix..]
            .iter()
            .map(|batch| batch.pick_key)
            .collect();
        self.scene.batches.truncate(keep_prefix);
        self.scene.batches.extend(prepared.batches);
        let append_us = append_started.elapsed().as_micros() as u64;
        let gc_started = Instant::now();
        if run_free_suffix {
            // A run-free suffix append/truncates only batches that own no runs: no
            // stream/chunk/arc becomes unreferenced and no run index can be
            // renumbered, so the GC scan (O(all runs) + a full `vec![None; n]`) is
            // a provable no-op. The guard also requires `prepared.*` empty (part of
            // the shared predicate), and overlay batches with runs are rejected
            // above, so skipping never hides a stale reference.
            self.state.gc_skipped_commits += 1;
        } else {
            self.gc_instance_streams();
            self.gc_arc_streams();
            self.gc_mesh_chunks();
        }
        let gc_us = gc_started.elapsed().as_micros() as u64;
        let pulled_started = Instant::now();
        match fast {
            Some(fast) => self.rebuild_pulled(fast),
            // The skip was admitted (and counted) before any mutation; the
            // retained pulled organisation is still exactly valid. Never skip on
            // doubt: `fast` is only `None` when the skip was admitted.
            None => assert!(
                skip_pulled,
                "pulled rebuild skipped without an admitted run-free suffix"
            ),
        }
        let pulled_us = pulled_started.elapsed().as_micros() as u64;
        let pick_started = Instant::now();
        self.rebuild_pick_table(Some((keep_prefix, retired_pick_keys)))?;
        let pick_us = pick_started.elapsed().as_micros() as u64;
        // Base/overlay split of the new resident scene. A true suffix commit
        // leaves the base prefix untouched, so the cached progressive walk
        // (`ordered` is base-only, indices are stable) stays valid and is *not*
        // reset, and the base-only `draw_plan`/`batch_facts` are kept: only the
        // transient overlay suffix changed. A base change (a full replacement, a
        // partial keep inside the base, or a base count change) invalidates both.
        let base_changed = Self::commit_changes_base(keep_prefix, base_end, base_end_before_commit);
        self.scene.base_end = base_end;
        if base_changed {
            self.scene.progressive_frame = None;
            // Geometry changed, so any retained-colour exception is void.
            self.scene.preserve_color_on_restart = false;
            // The base prefix changed: the base-only draw-order cache AND the
            // segmented planner's facts are stale. They share this one
            // invalidation and are rebuilt together on the next render.
            self.scene.draw_plan = None;
        }
        // Page-cost knowledge is scene-specific, so a commit that replaces the
        // scene resets the controller. A **suffix-only** commit (a true prefix is
        // kept: `keep_prefix > 0`, the same discriminator the pick table's
        // incremental path uses) only re-uploads the transient overlay range and
        // does not change the base draw-cost profile, so it must NOT reset:
        // otherwise a periodic overlay refresh (e.g. the deferred reference-grid
        // settle, once per camera settle) knocks the learned scale back to 1.0
        // every settle, the controller never converges, and pages stay
        // vertex-heavy. A base change (`keep_prefix == 0`) still resets, as do
        // `clear_batches` and a device generation change / device loss.
        //
        // This is a heuristic cost model, **not** correctness state: it is
        // deliberately not modelled as a dirty/invalidation flag, and nothing
        // else is coupled to the reset (the restart-pending flag is left as-is
        // here — a suffix commit does not reset the knowledge, so a pending
        // restart from an earlier real reset correctly stays pending).
        if keep_prefix == 0 {
            self.reset_pacing();
        }
        let lineweight_started = Instant::now();
        self.rebuild_lineweight_cache();
        let lineweight_us = lineweight_started.elapsed().as_micros() as u64;
        self.state.uploaded_bytes += prepared.bytes;
        self.state.last_upload_ms = Some(prepared.elapsed_ms);
        self.state.last_commit_timing = Some(CommitTiming {
            rebase_us,
            append_us,
            gc_us,
            pulled_us,
            pick_us,
            lineweight_us,
            total_us: commit_started.elapsed().as_micros() as u64,
            draw_plan_rebuilds: self.state.draw_plan_rebuilds,
            gc_skipped_commits: self.state.gc_skipped_commits,
            pulled_suffix_skips: self.state.pulled_suffix_skips,
        });
        Ok(())
    }

    /// Drop instance streams no surviving batch references and re-number the
    /// rest, so a truncated scene does not leak GPU buffers across commits.
    pub(super) fn gc_instance_streams(&mut self) {
        if self.scene.instance_streams.is_empty() {
            return;
        }
        let mut map: Vec<Option<usize>> = vec![None; self.scene.instance_streams.len()];
        let mut next = 0usize;
        for batch in &mut self.scene.batches {
            for run in &mut batch.instanced {
                let slot = &mut map[run.stream as usize];
                let new_index = match *slot {
                    Some(index) => index,
                    None => {
                        *slot = Some(next);
                        next += 1;
                        next - 1
                    }
                };
                run.stream = new_index as u32;
            }
        }
        if next == self.scene.instance_streams.len()
            && map
                .iter()
                .enumerate()
                .all(|(index, slot)| *slot == Some(index))
        {
            // Identity mapping: nothing dropped and no renumbering happened.
            return;
        }
        let mut result: Vec<Option<InstanceStream>> = (0..next).map(|_| None).collect();
        for (old_index, stream) in std::mem::take(&mut self.scene.instance_streams)
            .into_iter()
            .enumerate()
        {
            if let Some(new_index) = map[old_index] {
                result[new_index] = Some(stream);
            }
        }
        self.scene.instance_streams = result
            .into_iter()
            .map(|stream| stream.expect("referenced by a surviving batch"))
            .collect();
    }

    /// Drop SDF conic streams no surviving batch references and re-number the
    /// rest, so a truncated scene does not leak GPU buffers across commits.
    pub(super) fn gc_arc_streams(&mut self) {
        if self.scene.arc_streams.is_empty() {
            return;
        }
        let mut map: Vec<Option<usize>> = vec![None; self.scene.arc_streams.len()];
        let mut next = 0usize;
        for batch in &mut self.scene.batches {
            for run in &mut batch.arc_runs {
                let slot = &mut map[run.stream as usize];
                let new_index = match *slot {
                    Some(index) => index,
                    None => {
                        *slot = Some(next);
                        next += 1;
                        next - 1
                    }
                };
                run.stream = new_index as u32;
            }
        }
        if next == self.scene.arc_streams.len()
            && map
                .iter()
                .enumerate()
                .all(|(index, slot)| *slot == Some(index))
        {
            return;
        }
        let mut result: Vec<Option<ArcStream>> = (0..next).map(|_| None).collect();
        for (old_index, stream) in std::mem::take(&mut self.scene.arc_streams)
            .into_iter()
            .enumerate()
        {
            if let Some(new_index) = map[old_index] {
                result[new_index] = Some(stream);
            }
        }
        self.scene.arc_streams = result
            .into_iter()
            .map(|stream| stream.expect("referenced by a surviving batch"))
            .collect();
    }

    /// Drop merged mesh chunks no surviving batch references and re-number the
    /// rest, so a truncated scene does not leak GPU buffers across commits.
    pub(super) fn gc_mesh_chunks(&mut self) {
        if self.scene.mesh_chunks.is_empty() {
            return;
        }
        let mut map: Vec<Option<usize>> = vec![None; self.scene.mesh_chunks.len()];
        let mut next = 0usize;
        for batch in &mut self.scene.batches {
            for run in &mut batch.mesh_runs {
                let slot = &mut map[run.chunk as usize];
                let new_index = match *slot {
                    Some(index) => index,
                    None => {
                        *slot = Some(next);
                        next += 1;
                        next - 1
                    }
                };
                run.chunk = new_index as u32;
            }
        }
        if next == self.scene.mesh_chunks.len()
            && map
                .iter()
                .enumerate()
                .all(|(index, slot)| *slot == Some(index))
        {
            // Identity mapping: nothing dropped and no renumbering happened.
            return;
        }
        let mut result: Vec<Option<GpuMeshChunk>> = (0..next).map(|_| None).collect();
        for (old_index, chunk) in std::mem::take(&mut self.scene.mesh_chunks)
            .into_iter()
            .enumerate()
        {
            if let Some(new_index) = map[old_index] {
                result[new_index] = Some(chunk);
            }
        }
        self.scene.mesh_chunks = result
            .into_iter()
            .map(|chunk| chunk.expect("referenced by a surviving batch"))
            .collect();
    }
}
