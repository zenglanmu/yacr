// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::upload::batch_world_z_range;
use super::*;

impl Renderer {
    /// Pack the per-batch GPU buffers for a validated batch slice and report the
    /// exact uploaded bytes plus the odd-vertex drop count.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn stage_batches(
        &self,
        device: &wgpu::Device,
        batches: &[cad_scene::RenderBatch],
        keys: &[u32],
        mut batch_runs: Vec<Option<Vec<InstanceRun>>>,
        mut batch_mesh_runs: Vec<Option<Vec<MeshRun>>>,
        mut batch_arc_runs: Vec<Option<Vec<ArcRun>>>,
        accelerated: bool,
    ) -> CadResult<(Vec<GpuBatch>, u64, u64)> {
        let mut staged = Vec::with_capacity(batches.len());
        let mut uploaded_bytes = 0;
        let mut line_odd_vertex_skips = 0u64;
        for (index, batch) in batches.iter().enumerate() {
            let run = batch_runs[index].take();
            let mesh_run = batch_mesh_runs[index].take();
            let arc_run = batch_arc_runs[index].take();
            let instanced = run.is_some();
            let merged = mesh_run.is_some();
            let arc_instanced = arc_run.is_some();
            // A trailing unpaired position is dropped by every path (a segment
            // needs two endpoints): a `Lines`/`MeshEdges` vertex, or a mesh
            // wireframe position in `batch.edges`. Count it so the drop is
            // reported, never silent.
            match batch.topology {
                RenderTopology::Lines | RenderTopology::MeshEdges => {
                    line_odd_vertex_skips += (batch.vertices.len() % 2) as u64;
                }
                RenderTopology::Mesh => {
                    line_odd_vertex_skips += (batch.edges.len() % 2) as u64;
                }
                RenderTopology::Conics => {}
            }
            // A converted batch owns no per-batch buffers: skip packing its
            // geometry entirely (its bytes live in the shared stream/chunk).
            // `line_quads` holds the pre-expanded anti-aliased line quads for a
            // legacy `Lines`/`MeshEdges` batch or a non-merged mesh's wireframe
            // overlay (empty for a converted batch).
            let (vertices, indices, normals, colors, uvs, tangents, line_quads) =
                if instanced || merged || arc_instanced {
                    Default::default()
                } else {
                    match batch.topology {
                        RenderTopology::Mesh => {
                            let verts = pack_positions(&batch.vertices);
                            let idx: Vec<u32> = batch
                                .indices
                                .iter()
                                .flat_map(|t| [t[0], t[1], t[2]])
                                .collect();
                            let normals = geometry::repaired_normals(batch);
                            // Always bound (white when the batch has no per-vertex
                            // colours), so the mesh pipeline's `@location(2)` is valid.
                            let colors = geometry::repaired_colors(batch);
                            // UV0 is uploaded when a channel actually samples it: the
                            // base-colour texture (ADR-0038 D9) or any surviving PBR
                            // map (ADR-0039 D6). An untextured, non-PBR batch keeps
                            // the three-buffer layout of the existing mesh pipelines.
                            let samples_uv = batch.texture.is_some()
                                || batch.pbr.as_ref().is_some_and(|pbr| pbr.has_textures());
                            let uvs = if samples_uv {
                                pack_uvs(&batch.uvs)
                            } else {
                                Vec::new()
                            };
                            // Tangents are **generated** at pack time, only for a PBR
                            // material whose normal map needs a frame. Degenerate UVs
                            // yield no frame: the channel is disabled and the event is
                            // counted (never a fabricated tangent).
                            let tangent_frame = batch.pbr.as_ref().and_then(|pbr| {
                                if !pbr.needs_tangents()
                                    || batch.uvs.is_empty()
                                    || batch.uvs.len() != batch.vertices.len()
                                {
                                    return None;
                                }
                                match generate_tangents(
                                    &batch.vertices,
                                    &normals,
                                    &batch.uvs,
                                    &batch.indices,
                                ) {
                                    Some(tangents) => Some(tangents),
                                    None => {
                                        self.pipelines
                                            .pbr_tangent_unavailable
                                            .fetch_add(1, Ordering::Relaxed);
                                        None
                                    }
                                }
                            });
                            let tangents = tangent_frame
                                .as_deref()
                                .map_or_else(Vec::new, pack_tangents);
                            // The wireframe overlay draws the batch's `edges`
                            // positions directly (stored body edges or the
                            // legacy triangle-derived overlay); no triangle
                            // index list re-derivation happens here.
                            let mut quads = Vec::new();
                            if !batch.edges.is_empty() {
                                expand_line_quads(&mut quads, batch, true);
                            }
                            (
                                verts,
                                idx,
                                pack_positions(&normals),
                                pack_positions(&colors),
                                uvs,
                                tangents,
                                line_quad_bytes(&quads),
                            )
                        }
                        // Line geometry is expanded into anti-aliased quads; no
                        // legacy position/index buffer is kept.
                        RenderTopology::MeshEdges | RenderTopology::Lines => {
                            let mut quads = Vec::new();
                            expand_line_quads(&mut quads, batch, false);
                            (
                                Vec::new(),
                                Vec::new(),
                                Vec::new(),
                                Vec::new(),
                                Vec::new(),
                                Vec::new(),
                                line_quad_bytes(&quads),
                            )
                        }
                        // A conic batch's geometry lives in the SDF instance streams
                        // (`arc_instanced` is always true here); it owns no per-batch
                        // buffers.
                        RenderTopology::Conics => Default::default(),
                    }
                };

            // Budget gate for this batch's own buffers, **before** any of them is
            // created. A converted batch owns none (its bytes are charged on the
            // shared stream/chunk), so its request is zero and always admitted.
            self.admit_gpu_memory(&[
                (
                    GpuMemoryCategory::Vertex,
                    (vertices.len()
                        + normals.len()
                        + colors.len()
                        + uvs.len()
                        + tangents.len()
                        + line_quads.len()) as u64,
                ),
                (GpuMemoryCategory::Index, (indices.len() * 4) as u64),
            ])?;
            // A converted batch owns no per-batch vertex buffer; its exact upload
            // charge is the instance/merged/conic bytes it contributed (never the
            // legacy vertex bytes).
            let vertex_buffer = if instanced || merged || arc_instanced || vertices.is_empty() {
                None
            } else {
                Some(Self::vertex_buffer(
                    device,
                    self.gpu.queue.as_ref(),
                    &vertices,
                ))
            };
            let is_mesh = batch.topology == RenderTopology::Mesh;
            // A merged mesh batch owns no per-batch index buffer, but its
            // triangle-index count must still drive the frame triangle budget,
            // so it is summed from the batch's merged runs.
            let triangle_index_count = if merged {
                mesh_run
                    .as_ref()
                    .map_or(0, |run| run.iter().map(|piece| piece.index_count).sum())
            } else {
                indices.len() as u32
            };
            let index_buffer = if indices.is_empty() {
                None
            } else {
                Some(Self::index_buffer(
                    device,
                    self.gpu.queue.as_ref(),
                    &indices,
                ))
            };
            let line_quad_count = (line_quads.len() / LINE_QUAD_STRIDE as usize) as u32;
            let line_quad_buffer = if line_quads.is_empty() {
                None
            } else {
                Some(Self::vertex_buffer(
                    device,
                    self.gpu.queue.as_ref(),
                    &line_quads,
                ))
            };
            let normal_buffer = if is_mesh && !merged {
                Some(Self::vertex_buffer(
                    device,
                    self.gpu.queue.as_ref(),
                    &normals,
                ))
            } else {
                None
            };
            let color_buffer = if is_mesh && !merged {
                Some(Self::vertex_buffer(
                    device,
                    self.gpu.queue.as_ref(),
                    &colors,
                ))
            } else {
                None
            };
            // UV0 (slot 3) exists only for a textured mesh batch; an untextured
            // batch creates no buffer, so its upload and draw state are unchanged.
            let uv_buffer = if is_mesh && !merged && !uvs.is_empty() {
                Some(Self::vertex_buffer(device, self.gpu.queue.as_ref(), &uvs))
            } else {
                None
            };
            // Tangent (slot 4) exists only for a PBR material whose normal map
            // needed a frame; a batch without one binds no slot 4 (the `flat`
            // pipeline declares none), so no tangent is ever fabricated.
            let tangent_buffer = if is_mesh && !merged && !tangents.is_empty() {
                Some(Self::vertex_buffer(
                    device,
                    self.gpu.queue.as_ref(),
                    &tangents,
                ))
            } else {
                None
            };
            // Charge exactly what the created handles hold (never the packed CPU
            // bytes: a buffer is rounded up by the backend, and the handle is the
            // only truth). `None` when the batch owns no buffer of that kind.
            let charged_vertex_bytes = [
                &vertex_buffer,
                &normal_buffer,
                &color_buffer,
                &uv_buffer,
                &tangent_buffer,
                &line_quad_buffer,
            ]
            .into_iter()
            .flatten()
            .map(wgpu::Buffer::size)
            .sum::<u64>();
            let charged_index_bytes = index_buffer.as_ref().map_or(0, wgpu::Buffer::size);
            let vertex_charge = (charged_vertex_bytes > 0)
                .then(|| self.gpu_charge(GpuMemoryCategory::Vertex, charged_vertex_bytes));
            let index_charge = (charged_index_bytes > 0)
                .then(|| self.gpu_charge(GpuMemoryCategory::Index, charged_index_bytes));

            // ADR-0114 P3: build simplified cluster levels for an eligible large
            // untextured mesh. The original buffers above stay resident for
            // picking and level 0; these are render-only copies.
            let lod_cpu = if is_mesh
                && !instanced
                && !merged
                && !arc_instanced
                && plan::mesh_lod_eligible(batch)
            {
                crate::mesh_lod::build_levels(&batch.vertices, &batch.indices)
            } else {
                None
            };
            let mut lod_upload_bytes = 0usize;
            let lod = if let Some(levels) = lod_cpu {
                // Cluster/indirect buffers are small but real device memory;
                // admit them with the rest before any of them is created.
                if self.pipelines.mesh_cluster_cull_layout.is_some()
                    && self.pipelines.mesh_cluster_planes.is_some()
                {
                    let culling_bytes: u64 = levels
                        .iter()
                        .filter(|level| !level.cluster_bounds.is_empty())
                        .map(|level| (level.cluster_bounds.len() as u64) * (32 + 20) + 4)
                        .sum();
                    if culling_bytes > 0 {
                        self.admit_gpu_memory(&[(GpuMemoryCategory::Other, culling_bytes)])?;
                    }
                }
                let vertex_request: u64 = levels
                    .iter()
                    .map(|level| (level.positions.len() * 3 * 12) as u64)
                    .sum();
                let index_request: u64 = levels
                    .iter()
                    .map(|level| (level.indices.len() * 3 * 4) as u64)
                    .sum();
                self.admit_gpu_memory(&[
                    (GpuMemoryCategory::Vertex, vertex_request),
                    (GpuMemoryCategory::Index, index_request),
                ])?;
                let original_clusters = crate::mesh_lod::cluster_count(batch.indices.len());
                let levels = levels
                    .into_iter()
                    .map(|level| {
                        let white = vec![[1.0f32; 3]; level.positions.len()];
                        let positions = pack_positions(&level.positions);
                        let normals = pack_positions(&level.normals);
                        let colors = pack_positions(&white);
                        let indices: Vec<u32> = level
                            .indices
                            .iter()
                            .flat_map(|t| [t[0], t[1], t[2]])
                            .collect();
                        let vertices =
                            Self::vertex_buffer(device, self.gpu.queue.as_ref(), &positions);
                        let normals_buffer =
                            Self::vertex_buffer(device, self.gpu.queue.as_ref(), &normals);
                        let colors_buffer =
                            Self::vertex_buffer(device, self.gpu.queue.as_ref(), &colors);
                        let index_buffer =
                            Self::index_buffer(device, self.gpu.queue.as_ref(), &indices);
                        let vertex_bytes =
                            vertices.size() + normals_buffer.size() + colors_buffer.size();
                        let index_bytes = index_buffer.size();
                        lod_upload_bytes += vertex_bytes as usize + index_bytes as usize;
                        let (
                            cluster_buffer,
                            indirect_args,
                            indirect_count,
                            cluster_bind_group,
                            max_clusters,
                            cluster_charge,
                        ) = if let (Some(layout), Some(planes), Some(queue)) = (
                            self.pipelines.mesh_cluster_cull_layout.as_ref(),
                            self.pipelines.mesh_cluster_planes.as_ref(),
                            self.gpu.queue.as_ref(),
                        ) {
                            let max_clusters = level.cluster_bounds.len() as u32;
                            if max_clusters == 0 {
                                (None, None, None, None, 0, None)
                            } else {
                                let packed = crate::mesh_lod::pack_clusters(
                                    &level.cluster_bounds,
                                    [
                                        batch.local_origin.x as f32,
                                        batch.local_origin.y as f32,
                                        batch.local_origin.z as f32,
                                    ],
                                );
                                let cluster_buffer =
                                    device.create_buffer(&wgpu::BufferDescriptor {
                                        label: Some("cad-mesh-lod-clusters"),
                                        size: packed.len() as u64,
                                        usage: wgpu::BufferUsages::STORAGE
                                            | wgpu::BufferUsages::COPY_DST,
                                        mapped_at_creation: false,
                                    });
                                queue.write_buffer(&cluster_buffer, 0, &packed);
                                let indirect_args = device.create_buffer(&wgpu::BufferDescriptor {
                                    label: Some("cad-mesh-lod-indirect-args"),
                                    size: u64::from(max_clusters) * 20,
                                    usage: wgpu::BufferUsages::STORAGE
                                        | wgpu::BufferUsages::INDIRECT
                                        | wgpu::BufferUsages::COPY_DST,
                                    mapped_at_creation: false,
                                });
                                let indirect_count =
                                    device.create_buffer(&wgpu::BufferDescriptor {
                                        label: Some("cad-mesh-lod-indirect-count"),
                                        size: 4,
                                        usage: wgpu::BufferUsages::STORAGE
                                            | wgpu::BufferUsages::INDIRECT
                                            | wgpu::BufferUsages::COPY_DST,
                                        mapped_at_creation: false,
                                    });
                                queue.write_buffer(&indirect_count, 0, &0u32.to_ne_bytes());
                                let cluster_bind_group =
                                    device.create_bind_group(&wgpu::BindGroupDescriptor {
                                        label: Some("cad-mesh-lod-cluster-bind"),
                                        layout,
                                        entries: &[
                                            wgpu::BindGroupEntry {
                                                binding: 0,
                                                resource: cluster_buffer.as_entire_binding(),
                                            },
                                            wgpu::BindGroupEntry {
                                                binding: 1,
                                                resource: indirect_args.as_entire_binding(),
                                            },
                                            wgpu::BindGroupEntry {
                                                binding: 2,
                                                resource: indirect_count.as_entire_binding(),
                                            },
                                            wgpu::BindGroupEntry {
                                                binding: 3,
                                                resource: planes.as_entire_binding(),
                                            },
                                        ],
                                    });
                                let bytes = cluster_buffer.size()
                                    + indirect_args.size()
                                    + indirect_count.size();
                                (
                                    Some(cluster_buffer),
                                    Some(indirect_args),
                                    Some(indirect_count),
                                    Some(cluster_bind_group),
                                    max_clusters,
                                    Some(self.gpu_charge(GpuMemoryCategory::Other, bytes)),
                                )
                            }
                        } else {
                            (None, None, None, None, 0, None)
                        };
                        GpuMeshLodLevel {
                            vertices,
                            normals: normals_buffer,
                            colors: colors_buffer,
                            indices: index_buffer,
                            index_count: indices.len() as u32,
                            triangles: level.triangles(),
                            error_world: level.error_world,
                            clusters: level.clusters,
                            vertex_charge: self.gpu_charge(GpuMemoryCategory::Vertex, vertex_bytes),
                            index_charge: self.gpu_charge(GpuMemoryCategory::Index, index_bytes),
                            cluster_buffer,
                            indirect_args,
                            indirect_count,
                            cluster_bind_group,
                            max_clusters,
                            cluster_charge,
                        }
                    })
                    .collect();
                Some(GpuMeshLod {
                    levels,
                    original_clusters,
                })
            } else {
                None
            };

            // The exact bytes this batch uploads: its instance-stream share
            // (56 B per segment; 64 B on the accelerated tier, whose segment
            // buffer is also the pulled storage) and/or its merged-chunk share
            // (44 B per stored vertex + 4 B per triangle index), otherwise
            // positions/normals/colours 12 B per vertex, triangle indices 4 B each
            // and anti-aliased line quads 32 B per vertex. Kept in lockstep with
            // `GpuBatch::upload_size_bytes`, which the frame budget charges.
            //
            // On the accelerated tier the merged mesh also contributes to the
            // whole-scene pulled storage buffers (64 B per merged vertex, 4 B per
            // rebased index), charged here so the budget contract stays honest
            // rather than hiding the second copy.
            let line_stride = if accelerated {
                PULLED_LINE_STRIDE as usize
            } else {
                LINE_INSTANCE_STRIDE as usize
            };
            let line_bytes = run.as_ref().map_or(0, |run| {
                run.iter()
                    .map(|piece| piece.count as usize * line_stride)
                    .sum()
            });
            let mesh_bytes = mesh_run.as_ref().map_or(0, |run| {
                run.iter()
                    .map(|piece| {
                        piece.vertex_count as usize * MESH_VERTEX_STRIDE as usize
                            + piece.index_count as usize * 4
                    })
                    .sum()
            });
            let pulled_bytes = if accelerated && merged {
                mesh_run.as_ref().map_or(0, |run| {
                    run.iter()
                        .map(|piece| {
                            piece.vertex_count as usize * PULLED_MESH_VERTEX_STRIDE as usize
                                + piece.index_count as usize * 4
                        })
                        .sum::<usize>()
                })
            } else {
                0
            };
            let arc_bytes = arc_run.as_ref().map_or(0, |run| {
                run.iter()
                    .map(|piece| piece.count as usize * ARC_INSTANCE_STRIDE as usize)
                    .sum()
            });
            let bytes = if instanced || merged || arc_instanced {
                line_bytes + mesh_bytes + pulled_bytes + arc_bytes
            } else {
                normals.len()
                    + vertices.len()
                    + colors.len()
                    + uvs.len()
                    + tangents.len()
                    + indices.len() * 4
                    + line_quads.len()
                    + lod_upload_bytes
            };
            uploaded_bytes += bytes as u64;
            staged.push(GpuBatch {
                vertices: vertex_buffer,
                vertex_count: batch.vertices.len() as u32,
                normals: normal_buffer,
                colors: color_buffer,
                uvs: uv_buffer,
                texture: batch.texture.clone(),
                // A PBR batch owns a per-batch draw on every tier (never merged or
                // pulled); a scalar-only material without tangents draws through the
                // `flat` pipeline (no UV/tangent buffers bound).
                pbr: batch.pbr.clone(),
                tangents: tangent_buffer,
                has_tangents: is_mesh && !merged && !tangents.is_empty(),
                topology: batch.topology,
                text_glyph: batch.is_text_glyph(),
                indices: index_buffer,
                index_count: triangle_index_count,
                line_quads: line_quad_buffer,
                line_quad_count,
                mirrored: batch.mirrored,
                alpha: batch.alpha,
                color: batch.color,
                lineweight: batch.lineweight,
                draw_order: batch.draw_order,
                centroid: batch.centroid(),
                origin: [
                    batch.local_origin.x as f32,
                    batch.local_origin.y as f32,
                    batch.local_origin.z as f32,
                ],
                instanced: run.unwrap_or_default(),
                mesh_runs: mesh_run.unwrap_or_default(),
                arc_runs: arc_run.unwrap_or_default(),
                upload_bytes: bytes,
                pick_key: keys[index],
                z_range: batch_world_z_range(batch),
                aabb: if (is_mesh && !merged) || instanced {
                    let (min, max) = plan::batch_world_aabb(batch);
                    // A converted line/mesh-edge batch has no per-batch vertex
                    // buffer, but its source vertices are still resident in the
                    // `RenderBatch` here. Keep the real box: the edge-LOD pass
                    // hides a batch only from its projected extent, so a zeroed
                    // box would hide every large converted line class.
                    if min[0] <= max[0] {
                        WorldAabb { min, max }
                    } else {
                        WorldAabb {
                            min: [0.0; 3],
                            max: [0.0; 3],
                        }
                    }
                } else {
                    WorldAabb {
                        min: [0.0; 3],
                        max: [0.0; 3],
                    }
                },
                sources: batch.sources.clone(),
                vertex_charge,
                index_charge,
                lod,
            });
        }
        Ok((staged, line_odd_vertex_skips, uploaded_bytes))
    }
}
