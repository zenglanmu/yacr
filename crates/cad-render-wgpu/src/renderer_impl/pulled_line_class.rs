use super::pulled_build_ctx::PulledBuildCtx;
use super::*;

impl Renderer {
    /// Build (or reuse) the accelerated whole-scene line storage. Aborts on the
    /// first failed allocation, leaving the partially built class to be dropped
    /// by the caller.
    pub(super) fn build_pulled_line_class(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        line_layout: &wgpu::BindGroupLayout,
        ctx: &mut PulledBuildCtx,
    ) -> Result<(), PulledAllocationError> {
        if !self.scene.instance_streams.is_empty() {
            let table_bytes = vec![0u8; self.scene.instance_streams.len() * 16];
            let max_elems = (ctx.limit / u64::from(PULLED_LINE_STRIDE)).max(1) as usize;
            // Test hook: shrink the per-segment element cap so the multi-segment
            // path can be exercised on a small scene without allocating a real
            // binding-sized stream.
            let segment_elems = self
                .scene
                .pulled_line_segment_elems_override
                .unwrap_or(max_elems)
                .max(1);
            // A single stream larger than a binding cannot be segmented without
            // splitting one of its runs across two buffers (per-run segment
            // mapping is not implemented), so the class falls back to the
            // universal per-run path rather than emit an oversized binding that
            // would fail validation.
            let oversized = self
                .scene
                .instance_streams
                .iter()
                .any(|stream| stream.pulled_instances.len() > segment_elems);
            if !oversized && table_bytes.len() as u64 <= ctx.limit {
                let chunk_table = Self::try_storage_buffer(device, Some(queue), &table_bytes)?;
                let table_charge = self.gpu_charge(GpuMemoryCategory::Stream, chunk_table.size());
                // Segment boundaries fall on whole streams, so a run never
                // straddles two buffers. The segment buffer is the per-run
                // instance vertex buffer too, so the accelerated tier keeps one
                // copy of the line geometry.
                let counts: Vec<usize> = self
                    .scene
                    .instance_streams
                    .iter()
                    .map(|stream| stream.pulled_instances.len())
                    .collect();
                // A segment never straddles the retained base boundary, so the
                // base ranges (and therefore the retained geometry buffers) are
                // identical across suffix commits.
                let line_boundary = ctx
                    .reuse_line_boundary
                    .filter(|b| *b > 0 && *b <= counts.len());
                let ranges = Self::forced_boundary_ranges(&counts, segment_elems, line_boundary);
                // Base ranges are exactly those ending at or before the boundary.
                let base_range_count = Self::base_range_count(&ranges, line_boundary);
                // The recomputed base ranges must match the ctx.checkpoint's recorded
                // ranges exactly (boundary stability).
                let ranges_match = ctx.checkpoint.as_ref().is_some_and(|checkpoint| {
                    checkpoint.line_base_ranges.len() == base_range_count
                        && checkpoint.line_base_ranges.as_slice() == &ranges[..base_range_count]
                });
                // Verify the reuse plan against the recomputed ranges; any doubt
                // falls back to a full rebuild (never a skip).
                if !ctx.reusable_line_segments.is_empty()
                    && (!ranges_match
                        || base_range_count != ctx.reusable_line_segments.len()
                        || ctx.reusable_line_segments.iter().zip(ranges.iter()).any(
                            |(segment, (a, b))| {
                                let expected: u32 = self.scene.instance_streams[*a..*b]
                                    .iter()
                                    .map(|stream| stream.instance_count)
                                    .sum();
                                segment.instance_count != expected
                            },
                        ))
                {
                    ctx.reusable_line_segments.clear();
                    ctx.reuse_failed = true;
                }
                let mut reuse_line = std::mem::take(&mut ctx.reusable_line_segments).into_iter();
                let base_range_count = if ctx.reuse_failed {
                    0
                } else {
                    base_range_count
                };
                let mut segments = Vec::new();
                for (index, (a, b)) in ranges.iter().copied().enumerate() {
                    if index < base_range_count {
                        if let Some(mut segment) = reuse_line.next() {
                            // Reuse the retained base geometry buffer; only the
                            // chunk table binding changed, so just recreate the
                            // bind group.
                            segment.bind_group = Self::guarded_bind_group(
                                device,
                                &wgpu::BindGroupDescriptor {
                                    label: Some("cad-pulled-line-storage-bind"),
                                    layout: line_layout,
                                    entries: &[
                                        wgpu::BindGroupEntry {
                                            binding: 0,
                                            resource: segment.geometry_buffer.as_entire_binding(),
                                        },
                                        wgpu::BindGroupEntry {
                                            binding: 1,
                                            resource: chunk_table.as_entire_binding(),
                                        },
                                    ],
                                },
                            )?;
                            let mut base = 0u32;
                            for stream in self.scene.instance_streams[a..b].iter_mut() {
                                stream.base = base;
                                base += stream.instance_count;
                                // The segment owns the allocation (and therefore
                                // its charge): the stream's own prepare-time
                                // placeholder charge is released here.
                                stream.buffer = segment.geometry_buffer.clone();
                                stream.buffer_charge = None;
                            }
                            ctx.line_base_ranges.push((a, b));
                            segments.push(segment);
                            continue;
                        }
                    }
                    let streams: Vec<&[LineInstance]> = self.scene.instance_streams[a..b]
                        .iter()
                        .map(|stream| stream.pulled_instances.as_slice())
                        .collect();
                    let records = build_pulled_lines(&streams, a as u32);
                    // Every resident stream is non-empty by construction, so a
                    // segment always holds at least one record. Assert that
                    // instead of silently skipping a segment, which would leave
                    // its streams pointing at the prepare-time placeholder.
                    debug_assert!(
                        !records.is_empty(),
                        "a pulled line segment must hold at least one instance"
                    );
                    let bytes = pulled_line_bytes(&records);
                    let buffer = Self::try_vertex_storage_buffer(device, Some(queue), &bytes)?;
                    let bind_group = Self::guarded_bind_group(
                        device,
                        &wgpu::BindGroupDescriptor {
                            label: Some("cad-pulled-line-storage-bind"),
                            layout: line_layout,
                            entries: &[
                                wgpu::BindGroupEntry {
                                    binding: 0,
                                    resource: buffer.as_entire_binding(),
                                },
                                wgpu::BindGroupEntry {
                                    binding: 1,
                                    resource: chunk_table.as_entire_binding(),
                                },
                            ],
                        },
                    )?;
                    let buffer_charge = self.gpu_charge(GpuMemoryCategory::Stream, buffer.size());
                    // Point each stream in the segment at the shared buffer. The
                    // segment owns the allocation and its charge, so the
                    // stream's own charge is dropped (never double-counted).
                    let mut base = 0u32;
                    for stream in self.scene.instance_streams[a..b].iter_mut() {
                        stream.base = base;
                        base += stream.instance_count;
                        stream.buffer = buffer.clone();
                        stream.buffer_charge = None;
                    }
                    segments.push(PulledLineSegment {
                        bind_group,
                        instance_count: records.len() as u32,
                        geometry_buffer: buffer,
                        buffer_charge,
                    });
                }
                if !segments.is_empty() {
                    ctx.table_bytes_uploaded += table_bytes.len() as u64;
                    self.scene.pulled_lines = Some(PulledLines {
                        segments,
                        chunk_table,
                        table_charge,
                    });
                    // A full warm-up that survives a prefix records the base
                    // ranges it just built (a reuse records them per range above).
                    if ctx.establish.is_some() {
                        ctx.line_base_ranges = ranges[..base_range_count].to_vec();
                    }
                }
            } else {
                // The class cannot be segmented below the binding limit (a single
                // stream, or the chunk table itself, is larger than one binding).
                // Reported explicitly; never built oversized.
                let largest_stream = self
                    .scene
                    .instance_streams
                    .iter()
                    .filter(|stream| stream.pulled_instances.len() > segment_elems)
                    .map(|stream| {
                        stream.pulled_instances.len() as u64
                            * std::mem::size_of::<PulledLine>() as u64
                    })
                    .max()
                    .unwrap_or(0);
                ctx.unsegmentable = Some((largest_stream.max(table_bytes.len() as u64), ctx.limit));
            }
            if self.scene.pulled_lines.is_none() {
                // The whole-scene pulled line class could not be built: give
                // every stream a real `VERTEX | STORAGE` buffer (64-byte pulled
                // layout, matching the accelerated line pipeline) so the
                // universal per-run fallback draws actual geometry rather than
                // the prepare-time placeholder.
                self.build_line_fallback(device, queue)?;
            }
        }

        Ok(())
    }
}
