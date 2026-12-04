//! Native GPU cluster culling for LOD meshes (ADR-0114 P4).
//!
//! A compute pass frustum-tests each selected LOD level's cluster spheres and
//! writes one `DrawIndexedIndirectArgs` per visible cluster. The render pass then
//! issues a single `multi_draw_indexed_indirect_count` for that level, so the CPU
//! never reads a visibility result back and no cluster list is repacked per frame.
//!
//! The path is **native only** and requires `MULTI_DRAW_INDIRECT_COUNT`; on wasm
//! / WebGL2 (and any adapter without the feature) the selected level draws whole,
//! which is the documented CPU fallback — never a silently different image.

use super::*;

impl Renderer {
    /// Encode one compute dispatch per LOD batch whose selected level has GPU
    /// culling resources. Cheap no-op when nothing is eligible.
    ///
    /// This is a separate submission before the visible pass: queue order makes
    /// the indirect args/count readable by the draw. Frustum culling only (no HZB
    /// occlusion); the counters and the ADR record that boundary.
    pub(crate) fn encode_mesh_cluster_cull(&self, projection: FrameProjection, cull: &ChunkCull) {
        let Some(device) = self.gpu.device.as_ref() else {
            return;
        };
        let Some(queue) = self.gpu.queue.as_ref() else {
            return;
        };
        let (Some(pipeline), Some(planes)) = (
            self.pipelines.mesh_cluster_cull_pipeline.as_ref(),
            self.pipelines.mesh_cluster_planes.as_ref(),
        ) else {
            return;
        };
        // Queue writes must precede the pass that reads them.
        let mut dispatches: Vec<(wgpu::Buffer, wgpu::Buffer, u32, wgpu::BindGroup)> = Vec::new();
        for (index, batch) in self.scene.batches.iter().enumerate() {
            let level = cull.lod_level(index);
            let Some(level) = level
                .checked_sub(1)
                .and_then(|level| batch.lod.as_ref()?.levels.get(level as usize))
            else {
                continue;
            };
            let (Some(count), Some(bind_group)) = (
                level.indirect_count.clone(),
                level.cluster_bind_group.clone(),
            ) else {
                continue;
            };
            let Some(args) = level.indirect_args.clone() else {
                continue;
            };
            if level.max_clusters == 0 {
                continue;
            }
            queue.write_buffer(&count, 0, &0u32.to_ne_bytes());
            dispatches.push((args, count, level.max_clusters, bind_group));
        }
        if dispatches.is_empty() {
            return;
        }
        let mut plane_bytes = Vec::with_capacity(96);
        for plane in crate::mesh_lod::frustum_planes(projection) {
            for value in plane {
                plane_bytes.extend_from_slice(&value.to_ne_bytes());
            }
        }
        queue.write_buffer(planes, 0, &plane_bytes);
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cad-mesh-cluster-cull-encoder"),
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("cad-mesh-cluster-cull"),
                timestamp_writes: None,
            });
            pass.set_pipeline(pipeline);
            for (_, _, max_clusters, bind_group) in &dispatches {
                pass.set_bind_group(0, bind_group, &[]);
                pass.dispatch_workgroups(max_clusters.div_ceil(64), 1, 1);
            }
        }
        queue.submit(Some(encoder.finish()));
    }
}
