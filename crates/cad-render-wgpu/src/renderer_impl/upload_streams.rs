use super::*;

impl Renderer {
    /// Build the accelerated/universal instanced line streams for the converted
    /// batches, or the empty set when nothing converts.
    #[allow(clippy::type_complexity)]
    pub(super) fn build_instance_streams(
        &self,
        device: &wgpu::Device,
        batches: &[cad_scene::RenderBatch],
        line_converted: &[ConvertedLine],
        keys: &[u32],
        max_buffer_size: u64,
        accelerated: bool,
    ) -> CadResult<(Vec<InstanceStream>, Vec<Option<Vec<InstanceRun>>>)> {
        // --- instanced line streams -----------------------------------------
        //
        // Convert eligible opaque `LineList` batches (and the edge overlays of
        // merged meshes) into static instance streams here, at upload. Each
        // stream is a spatially bounded chunk with its own `f64` origin (see
        // `build_instance_chunks`); segments are packed in original batch order,
        // so no re-sorting happens here. The per-instance pick key is
        // first-class (see `LineInstance`); this slice does not yet consume the
        // flags.
        let mut instance_streams: Vec<InstanceStream> = Vec::new();
        let mut batch_runs: Vec<Option<Vec<InstanceRun>>> = vec![None; batches.len()];
        if !line_converted.is_empty() {
            let (chunks, runs) = build_instance_chunks(
                batches,
                line_converted,
                keys,
                self.scene.max_instances_per_stream,
                MAX_STREAM_RADIUS,
            );
            batch_runs = runs;
            for chunk in chunks {
                // Each chunk is non-empty and within the cap, so its buffer is
                // non-zero and legal; guard the device limit defensively.
                let bytes = line_instance_bytes(&chunk.instances);
                if bytes.len() as u64 > max_buffer_size {
                    return Err(CadError::InvalidInput(
                        "invalid or over-limit GPU batch".into(),
                    ));
                }
                // Budget gate **before** the allocation: a refused staging request
                // costs no partial scene and the resident scene keeps rendering (see
                // `gpu_memory`).
                let allocated = if accelerated { 4 } else { bytes.len() as u64 };
                self.admit_gpu_memory(&[(GpuMemoryCategory::Instance, allocated)])?;
                // On the accelerated tier the instance buffers are the
                // whole-scene `VERTEX | STORAGE` segments, rebuilt by
                // `rebuild_pulled` at commit (they must span every resident
                // stream, including a kept prefix). A placeholder keeps the
                // `InstanceStream` shape valid until then; nothing draws between
                // prepare and commit.
                let buffer = if accelerated {
                    Self::vertex_buffer(device, self.gpu.queue.as_ref(), &[0u8; 4])
                } else {
                    Self::vertex_buffer(device, self.gpu.queue.as_ref(), &bytes)
                };
                let buffer_charge =
                    Some(self.gpu_charge(GpuMemoryCategory::Instance, buffer.size()));
                instance_streams.push(InstanceStream {
                    buffer,
                    instance_count: chunk.instances.len() as u32,
                    origin: chunk.origin,
                    aabb: chunk.aabb,
                    base: 0,
                    // Keep the packed instances so the accelerated tier's
                    // whole-scene pulled buffer can be rebuilt on every commit
                    // (including an overlay append that keeps a prefix). The
                    // universal tier keeps no CPU copy.
                    pulled_instances: if accelerated {
                        chunk.instances
                    } else {
                        Vec::new()
                    },
                    buffer_charge,
                });
            }
        }

        Ok((instance_streams, batch_runs))
    }

    /// Build the merged-mesh chunks for the converted batches, or the empty set
    /// when nothing converts.
    #[allow(clippy::type_complexity)]
    pub(super) fn build_mesh_chunks(
        &self,
        device: &wgpu::Device,
        batches: &[cad_scene::RenderBatch],
        mesh_converted: &[usize],
        keys: &[u32],
        max_buffer_size: u64,
        accelerated: bool,
    ) -> CadResult<(Vec<GpuMeshChunk>, Vec<Option<Vec<MeshRun>>>)> {
        // --- merged mesh chunks ---------------------------------------------
        //
        // Concatenate adjacent same-pipeline opaque `Mesh` batches into one
        // interleaved vertex buffer per chunk and draw each contiguous run as one
        // indexed draw (see `build_mesh_chunks`). The per-batch tint is baked
        // into the per-vertex colour (bit-identical to the legacy per-pixel
        // product only for a constant-colour mesh or a white tint) and a
        // per-vertex `entity_flags` carries the first source's `EntityId` low
        // bits for a later picking phase (the legacy per-batch draw carried no
        // explicit pick key).
        let mut mesh_chunk_buffers: Vec<GpuMeshChunk> = Vec::new();
        let mut batch_mesh_runs: Vec<Option<Vec<MeshRun>>> = vec![None; batches.len()];
        if !mesh_converted.is_empty() {
            let (chunks, runs) = build_mesh_chunks(
                batches,
                mesh_converted,
                keys,
                self.scene.max_vertices_per_mesh_stream,
                MAX_STREAM_RADIUS,
            );
            batch_mesh_runs = runs;
            for chunk in chunks {
                let vertex_bytes = mesh_vertex_bytes(&chunk.vertices);
                let index_bytes: Vec<u8> =
                    chunk.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
                // ADR-0114 P3b: build chunk-level LOD after flat-merging. The
                // clustering key preserves pick key + flags + quantised colour,
                // so LOD never welds two entities together. Original buffers
                // stay resident for picking and level 0.
                let lod_cpu = crate::mesh_lod::build_chunk_levels(&chunk.vertices, &chunk.indices);
                let lod = if let Some(levels) = lod_cpu {
                    let vertex_request: u64 = levels
                        .iter()
                        .map(|level| mesh_vertex_bytes(&level.vertices).len() as u64)
                        .sum();
                    let index_request: u64 = levels
                        .iter()
                        .map(|level| (level.indices.len() * 4) as u64)
                        .sum();
                    self.admit_gpu_memory(&[
                        (GpuMemoryCategory::Vertex, vertex_request),
                        (GpuMemoryCategory::Index, index_request),
                    ])?;
                    let levels = levels
                        .into_iter()
                        .map(|level| {
                            let vertices = mesh_vertex_bytes(&level.vertices);
                            let index_bytes: Vec<u8> =
                                level.indices.iter().flat_map(|i| i.to_le_bytes()).collect();
                            let vertex_buffer =
                                Self::vertex_buffer(device, self.gpu.queue.as_ref(), &vertices);
                            let index_buffer =
                                Self::index_buffer(device, self.gpu.queue.as_ref(), &level.indices);
                            GpuMeshChunkLodLevel {
                                vertex_buffer,
                                index_buffer,
                                index_count: level.indices.len() as u32,
                                triangles: level.triangles(),
                                error_world: level.error_world,
                                clusters: level.clusters,
                                vertex_charge: self
                                    .gpu_charge(GpuMemoryCategory::Vertex, vertices.len() as u64),
                                index_charge: self
                                    .gpu_charge(GpuMemoryCategory::Index, index_bytes.len() as u64),
                            }
                        })
                        .collect();
                    Some(GpuMeshChunkLod {
                        levels,
                        original_clusters: crate::mesh_lod::cluster_count(chunk.indices.len() / 3),
                    })
                } else {
                    None
                };
                if vertex_bytes.len() as u64 > max_buffer_size
                    || index_bytes.len() as u64 > max_buffer_size
                {
                    return Err(CadError::InvalidInput(
                        "invalid or over-limit GPU batch".into(),
                    ));
                }
                self.admit_gpu_memory(&[
                    (GpuMemoryCategory::Vertex, vertex_bytes.len() as u64),
                    (GpuMemoryCategory::Index, index_bytes.len() as u64),
                ])?;
                let vertex_buffer =
                    Self::vertex_buffer(device, self.gpu.queue.as_ref(), &vertex_bytes);
                let index_buffer =
                    Self::index_buffer(device, self.gpu.queue.as_ref(), &chunk.indices);
                let vertex_charge =
                    self.gpu_charge(GpuMemoryCategory::Vertex, vertex_buffer.size());
                let index_charge = self.gpu_charge(GpuMemoryCategory::Index, index_buffer.size());
                mesh_chunk_buffers.push(GpuMeshChunk {
                    vertex_buffer,
                    index_buffer,
                    vertex_count: chunk.vertices.len() as u32,
                    index_count: chunk.indices.len() as u32,
                    origin: chunk.origin,
                    aabb: chunk.aabb,
                    mirrored: chunk.mirrored,
                    // CPU copies for the accelerated whole-scene rebuild (see
                    // `InstanceStream::pulled_instances`).
                    pulled_vertices: if accelerated {
                        chunk.vertices
                    } else {
                        Vec::new()
                    },
                    pulled_indices: if accelerated {
                        chunk.indices
                    } else {
                        Vec::new()
                    },
                    vertex_charge,
                    index_charge,
                    lod,
                });
            }
        }

        Ok((mesh_chunk_buffers, batch_mesh_runs))
    }

    /// Build the SDF conic streams for the converted batches, or the empty set
    /// when nothing converts.
    #[allow(clippy::type_complexity)]
    pub(super) fn build_arc_streams(
        &self,
        device: &wgpu::Device,
        batches: &[cad_scene::RenderBatch],
        arc_converted: &[ConvertedArc],
        keys: &[u32],
        max_buffer_size: u64,
    ) -> CadResult<(Vec<ArcStream>, Vec<Option<Vec<ArcRun>>>, u64)> {
        // --- SDF conic streams (slice B) ------------------------------------
        //
        // Pack eligible circle/arc batches into static SDF instance streams here,
        // at upload (see `build_arc_chunks`). Each stream is a spatially bounded
        // chunk with its own `f64` origin; conics are packed in original batch
        // order, so no re-sorting happens. The per-instance pick key is
        // first-class (see `ArcInstance`). Universal-tier only this round.
        let mut arc_streams: Vec<ArcStream> = Vec::new();
        let mut batch_arc_runs: Vec<Option<Vec<ArcRun>>> = vec![None; batches.len()];
        let mut arc_degenerate_skips = 0u64;
        if !arc_converted.is_empty() {
            let (chunks, runs, skipped) = build_arc_chunks(
                batches,
                arc_converted,
                keys,
                self.scene.max_instances_per_stream,
                MAX_STREAM_RADIUS,
            );
            batch_arc_runs = runs;
            arc_degenerate_skips = skipped;
            for chunk in chunks {
                let bytes = arc_instance_bytes(&chunk.instances);
                if bytes.len() as u64 > max_buffer_size {
                    return Err(CadError::InvalidInput(
                        "invalid or over-limit GPU batch".into(),
                    ));
                }
                self.admit_gpu_memory(&[(GpuMemoryCategory::Instance, bytes.len() as u64)])?;
                let buffer = Self::vertex_buffer(device, self.gpu.queue.as_ref(), &bytes);
                let buffer_charge = self.gpu_charge(GpuMemoryCategory::Instance, buffer.size());
                arc_streams.push(ArcStream {
                    buffer,
                    instance_count: chunk.instances.len() as u32,
                    origin: chunk.origin,
                    aabb: chunk.aabb,
                    base: 0,
                    buffer_charge,
                });
            }
        }

        Ok((arc_streams, batch_arc_runs, arc_degenerate_skips))
    }
}
