use super::pulled_build_ctx::PulledBuildCtx;
use super::*;

impl Renderer {
    /// Build (or reuse) the accelerated whole-scene merged-mesh storage. Aborts on
    /// the first failed allocation, leaving the partially built class to be
    /// dropped by the caller.
    pub(super) fn build_pulled_mesh_class(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mesh_layout: &wgpu::BindGroupLayout,
        ctx: &mut PulledBuildCtx,
    ) -> Result<(), PulledAllocationError> {
        // --- whole-scene merged-mesh storage ------------------------------
        if !self.scene.mesh_chunks.is_empty() {
            let table_bytes = vec![0u8; self.scene.mesh_chunks.len() * 16];
            let max_verts = (ctx.limit / u64::from(PULLED_MESH_VERTEX_STRIDE)).max(1) as usize;
            let max_indices = (ctx.limit / 4).max(1) as usize;
            // A single chunk larger than a binding is not segmentable; leave the
            // class on the universal path rather than emit an invalid binding.
            let oversized = self.scene.mesh_chunks.iter().any(|chunk| {
                chunk.pulled_vertices.len() > max_verts || chunk.pulled_indices.len() > max_indices
            });
            if !oversized && table_bytes.len() as u64 <= ctx.limit {
                let chunk_table = Self::try_storage_buffer(device, Some(queue), &table_bytes)?;
                let table_charge = self.gpu_charge(GpuMemoryCategory::Stream, chunk_table.size());
                // Greedy segmentation over whole chunks (a triangle never spans
                // chunks, so a segment's indices reference only its own
                // vertices), forced to break at the retained base boundary so the
                // base chunk ranges (and their retained buffers) are stable.
                let count = self.scene.mesh_chunks.len();
                let mesh_boundary = ctx.reuse_mesh_boundary.filter(|b| *b > 0 && *b <= count);
                let chunk_vertices_len: Vec<usize> = self
                    .scene
                    .mesh_chunks
                    .iter()
                    .map(|chunk| chunk.pulled_vertices.len())
                    .collect();
                let chunk_indices_len: Vec<usize> = self
                    .scene
                    .mesh_chunks
                    .iter()
                    .map(|chunk| chunk.pulled_indices.len())
                    .collect();
                let ranges = Self::forced_boundary_chunk_ranges(
                    &chunk_vertices_len,
                    &chunk_indices_len,
                    max_verts,
                    max_indices,
                    mesh_boundary,
                );
                let base_range_count = Self::base_range_count(&ranges, mesh_boundary);
                // The recomputed base ranges must match the ctx.checkpoint's recorded
                // ranges exactly (boundary stability).
                let ranges_match = ctx.checkpoint.as_ref().is_some_and(|checkpoint| {
                    checkpoint.mesh_base_ranges.len() == base_range_count
                        && checkpoint.mesh_base_ranges.as_slice() == &ranges[..base_range_count]
                });
                // Verify the reuse plan against the recomputed ranges; any doubt
                // falls back to a full rebuild (never a skip).
                if !ctx.reusable_mesh_segments.is_empty()
                    && (!ranges_match
                        || base_range_count != ctx.reusable_mesh_segments.len()
                        || ctx.reusable_mesh_segments.iter().zip(ranges.iter()).any(
                            |(segment, (a, b))| {
                                let expected_vertices: usize = self.scene.mesh_chunks[*a..*b]
                                    .iter()
                                    .map(|chunk| chunk.pulled_vertices.len())
                                    .sum();
                                segment.vertex_count as usize != expected_vertices
                            },
                        ))
                {
                    ctx.reusable_mesh_segments.clear();
                    ctx.reuse_failed = true;
                }
                let mut reuse_mesh = std::mem::take(&mut ctx.reusable_mesh_segments).into_iter();
                let base_range_count = if ctx.reuse_failed {
                    0
                } else {
                    base_range_count
                };
                let mut segments = Vec::new();
                for (index, (start, end)) in ranges.iter().copied().enumerate() {
                    if index < base_range_count {
                        if let Some(mut segment) = reuse_mesh.next() {
                            // Reuse the retained base vertex/index buffers; only
                            // the chunk table binding changed.
                            segment.bind_group = Self::guarded_bind_group(
                                device,
                                &wgpu::BindGroupDescriptor {
                                    label: Some("cad-pulled-mesh-storage-bind"),
                                    layout: mesh_layout,
                                    entries: &[
                                        wgpu::BindGroupEntry {
                                            binding: 0,
                                            resource: segment.vertex_buffer.as_entire_binding(),
                                        },
                                        wgpu::BindGroupEntry {
                                            binding: 1,
                                            resource: segment.index_buffer.as_entire_binding(),
                                        },
                                        wgpu::BindGroupEntry {
                                            binding: 2,
                                            resource: chunk_table.as_entire_binding(),
                                        },
                                    ],
                                },
                            )?;
                            ctx.mesh_base_ranges.push((start, end));
                            segments.push(segment);
                            continue;
                        }
                    }
                    let mut chunk_vertices: Vec<&[MeshVertex]> = Vec::with_capacity(end - start);
                    let mut chunk_indices: Vec<(&[u32], u32, bool)> =
                        Vec::with_capacity(end - start);
                    for chunk in &self.scene.mesh_chunks[start..end] {
                        chunk_vertices.push(chunk.pulled_vertices.as_slice());
                        chunk_indices.push((
                            chunk.pulled_indices.as_slice(),
                            chunk.vertex_count,
                            chunk.mirrored,
                        ));
                    }
                    let vertices = build_pulled_mesh_vertices(&chunk_vertices, start as u32);
                    let (seg_indices, mirror_split) =
                        build_pulled_mesh_indices_with_bases(&chunk_indices);
                    if !vertices.is_empty() && !seg_indices.is_empty() {
                        let vertex_bytes = pulled_mesh_vertex_bytes(&vertices);
                        let index_bytes: Vec<u8> =
                            seg_indices.iter().flat_map(|i| i.to_le_bytes()).collect();
                        let vertex_buffer =
                            Self::try_storage_buffer(device, Some(queue), &vertex_bytes)?;
                        let index_buffer =
                            Self::try_storage_buffer(device, Some(queue), &index_bytes)?;
                        let vertex_charge =
                            self.gpu_charge(GpuMemoryCategory::Stream, vertex_buffer.size());
                        let index_charge =
                            self.gpu_charge(GpuMemoryCategory::Stream, index_buffer.size());
                        let bind_group = Self::guarded_bind_group(
                            device,
                            &wgpu::BindGroupDescriptor {
                                label: Some("cad-pulled-mesh-storage-bind"),
                                layout: mesh_layout,
                                entries: &[
                                    wgpu::BindGroupEntry {
                                        binding: 0,
                                        resource: vertex_buffer.as_entire_binding(),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 1,
                                        resource: index_buffer.as_entire_binding(),
                                    },
                                    wgpu::BindGroupEntry {
                                        binding: 2,
                                        resource: chunk_table.as_entire_binding(),
                                    },
                                ],
                            },
                        )?;
                        segments.push(PulledMeshSegment {
                            bind_group,
                            vertex_count: vertices.len() as u32,
                            index_count: seg_indices.len() as u32,
                            mirror_split,
                            vertex_buffer,
                            index_buffer,
                            vertex_charge,
                            index_charge,
                        });
                    }
                }
                if !segments.is_empty() {
                    ctx.table_bytes_uploaded += table_bytes.len() as u64;
                    self.scene.pulled_mesh = Some(PulledMesh {
                        segments,
                        chunk_table,
                        table_charge,
                    });
                    // A full warm-up that survives a prefix records the base chunk
                    // ranges it just built (a reuse records them above).
                    if ctx.establish.is_some() {
                        ctx.mesh_base_ranges = ranges[..base_range_count].to_vec();
                    }
                }
            } else {
                // As for the line class: not segmentable below the binding limit.
                let largest_chunk = self
                    .scene
                    .mesh_chunks
                    .iter()
                    .filter(|chunk| {
                        chunk.pulled_vertices.len() > max_verts
                            || chunk.pulled_indices.len() > max_indices
                    })
                    .map(|chunk| {
                        (chunk.pulled_vertices.len() as u64
                            * std::mem::size_of::<PulledMeshVertex>() as u64)
                            .max(chunk.pulled_indices.len() as u64 * 4)
                    })
                    .max()
                    .unwrap_or(0);
                ctx.unsegmentable = Some((largest_chunk.max(table_bytes.len() as u64), ctx.limit));
            }
        }
        Ok(())
    }
}
