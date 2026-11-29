#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// Validate an in-place overwrite **without writing anything**.
    ///
    /// Same fit gate as [`Renderer::overwrite_batch`]; a caller that updates
    /// several batches of one entity uses it to guarantee the group is
    /// all-or-nothing (see the engine's overwrite path).
    pub fn check_overwrite_batch(
        &self,
        index: usize,
        batch: &cad_scene::RenderBatch,
    ) -> Result<(), BatchOverwriteRefusal> {
        self.plan_overwrite(index, batch).map(|_| ())
    }

    /// Overwrite resident batch `index` in place with `batch`.
    ///
    /// On `Ok` the batch's GPU geometry has been rewritten into its **existing**
    /// buffers and its non-geometry facts (`origin`, `centroid`, `z_range`,
    /// `color`, `alpha`, `lineweight`, `sources`) are refreshed. `pick_key`,
    /// batch order, draw order, the pick table and the flags table are unchanged,
    /// so a live selection survives a move.
    ///
    /// On `Err` **nothing** was written: every gate in [`BatchOverwriteRefusal`]
    /// is checked before the first buffer write. The caller must fall back to a
    /// full base re-stage rather than keep the old geometry.
    pub fn overwrite_batch(
        &mut self,
        index: usize,
        batch: &cad_scene::RenderBatch,
    ) -> Result<(), BatchOverwriteRefusal> {
        let plan = self.plan_overwrite(index, batch)?;
        let queue = self
            .gpu
            .queue
            .clone()
            .ok_or(BatchOverwriteRefusal::NotInitialized)?;
        // Everything is validated; execute the writes.
        for (buffer, offset, bytes) in &plan.writes {
            queue.write_buffer(buffer, *offset, bytes);
        }
        for (stream, first, instances) in plan.mirrors {
            if let Some(target) = self.scene.instance_streams.get_mut(stream as usize) {
                let start = first as usize;
                let end = start + instances.len();
                target.pulled_instances[start..end].clone_from_slice(&instances);
            }
        }
        for (stream, aabb) in plan.aabbs {
            if let Some(target) = self.scene.instance_streams.get_mut(stream as usize) {
                target.aabb = widen_aabb(target.aabb, aabb);
            }
        }
        // The SDF conic streams the plan proved in range before any byte moved.
        for (stream, aabb) in plan.arc_aabbs {
            if let Some(target) = self.scene.arc_streams.get_mut(stream as usize) {
                target.aabb = widen_aabb(target.aabb, aabb);
            }
        }
        let centroid = batch.centroid();
        let z_range = batch_world_z_range(batch);
        let lineweight_changed = self
            .scene
            .batches
            .get(index)
            .is_some_and(|existing| existing.lineweight != batch.lineweight);
        if let Some(existing) = self.scene.batches.get_mut(index) {
            // Geometry-moving facts only. `pick_key`, `topology`, `mirrored`, the
            // counts, the run lists and `upload_bytes` are gated equal, so they
            // are not rewritten; `upload_bytes` in particular has exactly the
            // same inputs (counts + run shape + tier), so its value is unchanged.
            existing.origin = [
                batch.local_origin.x as f32,
                batch.local_origin.y as f32,
                batch.local_origin.z as f32,
            ];
            existing.centroid = centroid;
            existing.z_range = z_range;
            existing.color = batch.color;
            existing.alpha = batch.alpha;
            existing.lineweight = batch.lineweight;
            existing.sources = batch.sources.clone();
        }
        // The retained transparent-sort centroid is a mirror of the field just
        // updated. Refreshing it is what keeps the back-to-front order correct
        // without rebuilding the plan (the paint order and class are gated equal).
        if let Some(plan) = self.scene.draw_plan.as_mut() {
            plan.set_centroid(index, centroid);
        }
        // A carried-but-not-drawn lineweight report is baked from the batch set at
        // commit. A move does not change it; a lineweight change (outside the
        // transform-only contract, but gated fit) rebuilds the small report.
        if lineweight_changed {
            self.rebuild_lineweight_cache();
        }
        // Geometry changed: the progressive page walk must redraw from page 0 and
        // cannot preserve the retained colour (unlike a flags/tint restart).
        self.scene.preserve_color_on_restart = false;
        if let Some(frame) = self.scene.progressive_frame.as_mut() {
            frame.cursor = 0;
        }
        self.state.batch_overwrites += 1;
        Ok(())
    }

    /// Cumulative successful in-place batch overwrites (diagnostic).
    pub fn batch_overwrites(&self) -> u64 {
        self.state.batch_overwrites
    }

    /// The fit gate: everything that must hold for a safe in-place write.
    fn plan_overwrite(
        &self,
        index: usize,
        batch: &cad_scene::RenderBatch,
    ) -> Result<OverwritePlan, BatchOverwriteRefusal> {
        if self.gpu.device.is_none() || self.gpu.queue.is_none() || self.state.device_lost {
            return Err(BatchOverwriteRefusal::NotInitialized);
        }
        let existing = self
            .scene
            .batches
            .get(index)
            .ok_or(BatchOverwriteRefusal::OutOfRange {
                index,
                batches: self.scene.batches.len(),
            })?;
        if existing.topology != batch.topology {
            return Err(BatchOverwriteRefusal::TopologyChanged);
        }
        if classify_alpha(existing.alpha) != classify_alpha(batch.alpha) {
            return Err(BatchOverwriteRefusal::AlphaClassChanged);
        }
        if existing.mirrored != batch.mirrored {
            return Err(BatchOverwriteRefusal::MirroredChanged);
        }
        if existing.draw_order != batch.draw_order {
            return Err(BatchOverwriteRefusal::DrawOrderChanged);
        }
        // A PBR batch's tangent frame was generated from its positions + UV0 at
        // pack time; an in-place rewrite cannot regenerate it (ADR-0039 D6).
        if existing.pbr.is_some() || batch.pbr.is_some() {
            return Err(BatchOverwriteRefusal::PbrNotUpdatable);
        }
        // A merged mesh chunk's member vertex offset is not recorded on its run,
        // so no exact in-place rewrite is provable. Refuse by name.
        if !existing.mesh_runs.is_empty() {
            return Err(BatchOverwriteRefusal::MeshNotSupported);
        }
        // SDF conics: the rebuilt batch's `conics` are the CPU mirror, and the
        // run list is the conic split. See `plan_conic_overwrite`.
        if !existing.arc_runs.is_empty() {
            return self.plan_conic_overwrite(existing, batch);
        }
        // The rebuilt batch would convert to the conic path but the resident
        // batch owns no conic run (it was uploaded with no conics), so there is
        // no resident stream slice to rewrite. Refuse instead of reporting a
        // successful overwrite that cannot draw the new conic.
        if arc_batch_is_instanced(batch) {
            return Err(BatchOverwriteRefusal::ConicNotUpdatable);
        }
        if existing.instanced.is_empty() {
            self.plan_legacy_overwrite(existing, batch)
        } else {
            self.plan_instanced_overwrite(existing, batch)
        }
    }

    /// The legacy per-batch path: positions / normals / colors / triangle
    /// indices / anti-aliased line quads live in the batch's own buffers.
    fn plan_legacy_overwrite(
        &self,
        existing: &GpuBatch,
        batch: &cad_scene::RenderBatch,
    ) -> Result<OverwritePlan, BatchOverwriteRefusal> {
        if batch
            .vertices
            .iter()
            .flatten()
            .any(|value| !value.is_finite())
            || batch.edges.iter().flatten().any(|value| !value.is_finite())
        {
            return Err(BatchOverwriteRefusal::InvalidGeometry);
        }
        if existing.vertex_count as usize != batch.vertices.len() {
            return Err(BatchOverwriteRefusal::VertexCountChanged {
                existing: existing.vertex_count,
                rebuilt: batch.vertices.len(),
            });
        }
        // The exact buffers the staging path would produce for this batch (see
        // `prepare_upload_batches_inner`'s non-converted arm).
        let (positions, indices, normals, colors, quads) = match batch.topology {
            RenderTopology::Mesh => {
                let positions = pack_positions(&batch.vertices);
                let indices: Vec<u32> = batch
                    .indices
                    .iter()
                    .flat_map(|triangle| [triangle[0], triangle[1], triangle[2]])
                    .collect();
                let normals = pack_positions(&geometry::repaired_normals(batch));
                let colors = pack_positions(&geometry::repaired_colors(batch));
                let mut quads = Vec::new();
                if !batch.edges.is_empty() {
                    expand_line_quads(&mut quads, batch, true);
                }
                (positions, indices, normals, colors, line_quad_bytes(&quads))
            }
            RenderTopology::MeshEdges | RenderTopology::Lines => {
                let mut quads = Vec::new();
                expand_line_quads(&mut quads, batch, false);
                (
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    line_quad_bytes(&quads),
                )
            }
            // An invisible conic batch owns no draw path and no per-batch buffer.
            RenderTopology::Conics => (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
        };
        if existing.index_count as usize != indices.len() {
            return Err(BatchOverwriteRefusal::IndexCountChanged {
                existing: existing.index_count,
                rebuilt: indices.len(),
            });
        }
        let quad_count = quads.len() / LINE_QUAD_STRIDE as usize;
        if existing.line_quad_count as usize != quad_count {
            return Err(BatchOverwriteRefusal::LineQuadCountChanged {
                existing: existing.line_quad_count,
                rebuilt: quad_count,
            });
        }
        let mut writes = Vec::new();
        push_shape_write(&mut writes, &existing.vertices, &positions, "positions")?;
        push_shape_write(&mut writes, &existing.normals, &normals, "normals")?;
        push_shape_write(&mut writes, &existing.colors, &colors, "colors")?;
        push_shape_write(&mut writes, &existing.line_quads, &quads, "line_quads")?;
        push_index_write(&mut writes, &existing.indices, &indices, "indices")?;
        Ok(OverwritePlan {
            writes,
            mirrors: Vec::new(),
            aabbs: Vec::new(),
            arc_aabbs: Vec::new(),
        })
    }

    /// The instanced line path: re-pack this batch's instances against the
    /// **stream's stored `f64` origin** and write them at the run's instance
    /// offset in the existing stream buffer (and, on the accelerated tier, at the
    /// exact whole-scene pulled record range).
    fn plan_instanced_overwrite(
        &self,
        existing: &GpuBatch,
        batch: &cad_scene::RenderBatch,
    ) -> Result<OverwritePlan, BatchOverwriteRefusal> {
        if !matches!(
            existing.topology,
            RenderTopology::Lines | RenderTopology::MeshEdges
        ) {
            // A mesh batch with instanced runs is a merged mesh (its edge
            // overlay); its triangle range cannot be rewritten in place.
            return Err(BatchOverwriteRefusal::MeshNotSupported);
        }
        if existing.vertex_count as usize != batch.vertices.len() {
            return Err(BatchOverwriteRefusal::VertexCountChanged {
                existing: existing.vertex_count,
                rebuilt: batch.vertices.len(),
            });
        }
        // The rebuilt batch must still convert to the instanced path with the same
        // segment derivation (consecutive vertex pairs), or a rebuild would place
        // it somewhere else entirely.
        if !line_batch_is_instanced(batch) {
            return Err(BatchOverwriteRefusal::RunListChanged);
        }
        let segments = (batch.vertices.len() / 2) as u64;
        let resident: u64 = existing
            .instanced
            .iter()
            .map(|run| u64::from(run.count))
            .sum();
        if resident != segments {
            return Err(BatchOverwriteRefusal::RunListChanged);
        }
        let accelerated = self.scene.render_tier == RenderTier::Accelerated;
        let stride = if accelerated {
            PULLED_LINE_STRIDE
        } else {
            LINE_INSTANCE_STRIDE
        };
        let mut writes = Vec::new();
        let mut mirrors = Vec::new();
        let mut aabbs = Vec::new();
        let mut first_segment = 0u32;
        for run in &existing.instanced {
            let stream = self
                .scene
                .instance_streams
                .get(run.stream as usize)
                .ok_or(BatchOverwriteRefusal::RunListChanged)?;
            if run.offset.checked_add(run.count).is_none()
                || run.offset + run.count > stream.instance_count
            {
                return Err(BatchOverwriteRefusal::RunListChanged);
            }
            let mut packed = Vec::with_capacity(run.count as usize);
            push_line_instances(
                &mut packed,
                batch,
                false,
                stream.origin,
                first_segment,
                run.count,
                existing.pick_key,
            );
            if packed.len() != run.count as usize {
                return Err(BatchOverwriteRefusal::RunListChanged);
            }
            if packed
                .iter()
                .flat_map(|instance| instance.p0_width[..3].iter().chain(&instance.p1_pad[..3]))
                .any(|value| !value.is_finite())
            {
                return Err(BatchOverwriteRefusal::InvalidGeometry);
            }
            // Fixed-point gate: every stored coordinate must stay inside the
            // documented stream radius. Otherwise a rebuild would have chosen a
            // different origin (and possibly a different split), so this origin is
            // no longer a valid reference.
            if !instances_within_stream_radius(&packed) {
                return Err(BatchOverwriteRefusal::StreamOriginChanged);
            }
            first_segment += run.count;
            let (payload, offset) = if accelerated {
                // On this tier the stream's buffer **is** its pulled segment's
                // geometry buffer (64-byte `PulledLine` records), so the write
                // offset is the stream-relative record index. The whole-scene
                // mapping still has to resolve exactly: it proves which segment
                // covers this stream and that the segment's record count agrees
                // with the streams it spans, so the mirror and the pulled records
                // can never disagree.
                let chunk = match self.scene.pulled_lines.as_ref() {
                    Some(pulled) => {
                        let (segment, _) = self
                            .pulled_stream_record_base(run.stream)
                            .ok_or(BatchOverwriteRefusal::PulledNotUpdatable)?;
                        let covered = stream
                            .base
                            .checked_add(run.offset)
                            .and_then(|first| first.checked_add(run.count))
                            .ok_or(BatchOverwriteRefusal::PulledNotUpdatable)?;
                        if covered > pulled.segments[segment].instance_count {
                            return Err(BatchOverwriteRefusal::PulledNotUpdatable);
                        }
                        run.stream
                    }
                    // The class fell back to real per-stream storage; its records
                    // were built with chunk base 0 (see `build_line_fallback`).
                    None => 0,
                };
                let first_record = stream
                    .base
                    .checked_add(run.offset)
                    .ok_or(BatchOverwriteRefusal::PulledNotUpdatable)?;
                let records = build_pulled_lines(&[packed.as_slice()], chunk);
                (
                    pulled_line_bytes(&records),
                    u64::from(first_record) * u64::from(PULLED_LINE_STRIDE),
                )
            } else {
                (
                    line_instance_bytes(&packed),
                    u64::from(stream.base + run.offset) * u64::from(LINE_INSTANCE_STRIDE),
                )
            };
            // The payload must be exactly one record per instance and fit the
            // existing buffer at that offset; anything else is a mapping we cannot
            // prove, so it is refused rather than written.
            if payload.len() != run.count as usize * stride as usize {
                return Err(BatchOverwriteRefusal::PulledNotUpdatable);
            }
            let needed = offset
                .checked_add(payload.len() as u64)
                .ok_or(BatchOverwriteRefusal::PulledNotUpdatable)?;
            if stream.buffer.size() < needed {
                return Err(BatchOverwriteRefusal::PulledNotUpdatable);
            }
            writes.push((stream.buffer.clone(), offset, payload));
            if accelerated {
                let start = run.offset as usize;
                let end = start
                    .checked_add(packed.len())
                    .ok_or(BatchOverwriteRefusal::PulledNotUpdatable)?;
                if end > stream.pulled_instances.len() {
                    return Err(BatchOverwriteRefusal::PulledNotUpdatable);
                }
                mirrors.push((run.stream, run.offset, packed));
            }
            if let Some(aabb) = batch_world_line_aabb(batch) {
                aabbs.push((run.stream, aabb));
            }
        }
        Ok(OverwritePlan {
            writes,
            mirrors,
            aabbs,
            arc_aabbs: Vec::new(),
        })
    }
}
