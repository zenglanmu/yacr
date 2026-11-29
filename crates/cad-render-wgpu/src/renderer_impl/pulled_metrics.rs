use super::*;

impl Renderer {
    /// Bytes the currently resident pulled classes hold (their geometry/tables).
    ///
    /// The next rebuild replaces these charges, so the application budget may net
    /// them out when asking how much the pulled copy can still claim: the account
    /// in `rebuild_pulled` subtracts this from the ledger's resident total before
    /// comparing against the cap. Both classes are counted from the real buffers,
    /// so a reused base segment and a rebuilt one are treated identically.
    pub(super) fn retained_pulled_bytes(&self) -> u64 {
        let lines = self.scene.pulled_lines.as_ref().map_or(0, |pulled| {
            pulled
                .segments
                .iter()
                .map(|segment| segment.geometry_buffer.size())
                .sum::<u64>()
                + pulled.chunk_table.size()
        });
        let mesh = self.scene.pulled_mesh.as_ref().map_or(0, |pulled| {
            pulled
                .segments
                .iter()
                .map(|segment| segment.vertex_buffer.size() + segment.index_buffer.size())
                .sum::<u64>()
                + pulled.chunk_table.size()
        });
        lines.saturating_add(mesh)
    }

    /// Exact bytes one pulled rebuild would allocate for the resident scene.
    ///
    /// Collected from the real resident classes and reduced by
    /// [`pulled_payload_bytes`]; it is the requirement the pre-flight capacity
    /// gate compares against `pulled_budget_bytes`.
    pub(super) fn pulled_required_bytes(&self) -> u64 {
        let line_instances: Vec<usize> = self
            .scene
            .instance_streams
            .iter()
            .map(|stream| stream.pulled_instances.len())
            .collect();
        let mesh_vertices: Vec<usize> = self
            .scene
            .mesh_chunks
            .iter()
            .map(|chunk| chunk.pulled_vertices.len())
            .collect();
        let mesh_indices: Vec<usize> = self
            .scene
            .mesh_chunks
            .iter()
            .map(|chunk| chunk.pulled_indices.len())
            .collect();
        pulled_payload_bytes(&line_instances, &mesh_vertices, &mesh_indices)
    }

    /// The memory budget the whole pulled organisation of one rebuild may claim.
    ///
    /// `pulled_memory_budget_override` (test hook) wins; otherwise the budget is
    /// [`pulled_budget_for`] of the live device limits.
    pub(super) fn pulled_budget_bytes(&self, limits: &wgpu::Limits) -> u64 {
        self.scene
            .pulled_memory_budget_override
            .unwrap_or_else(|| pulled_budget_for(limits))
    }

    /// The test-only injected out-of-memory message, if any (production builds
    /// always return `None`).
    pub(super) fn injected_pulled_oom(&self) -> Option<&'static str> {
        #[cfg(test)]
        {
            self.scene.pulled_oom_injection
        }
        #[cfg(not(test))]
        {
            None
        }
    }

    /// Record a retained-prefix checkpoint after a full rebuild that kept a base
    /// prefix. Only established when the prefix actually references resources and
    /// both classes produced reusable base segments.
    pub(super) fn establish_pulled_prefix(
        &mut self,
        prefix: usize,
        line_base_ranges: Vec<(usize, usize)>,
        mesh_base_ranges: Vec<(usize, usize)>,
    ) {
        let prefix = prefix.min(self.scene.batches.len());
        let Some(instance_streams) = Self::owned_prefix_count(
            &Self::instanced_sequence(&self.scene.batches[..prefix]),
            &Self::instanced_sequence(&self.scene.batches[prefix..]),
            self.scene.instance_streams.len(),
        ) else {
            self.invalidate_pulled_prefix();
            return;
        };
        let Some(mesh_chunks) = Self::owned_prefix_count(
            &Self::mesh_sequence(&self.scene.batches[..prefix]),
            &Self::mesh_sequence(&self.scene.batches[prefix..]),
            self.scene.mesh_chunks.len(),
        ) else {
            self.invalidate_pulled_prefix();
            return;
        };
        let Some(arc_streams) = Self::owned_prefix_count(
            &Self::arc_sequence(&self.scene.batches[..prefix]),
            &Self::arc_sequence(&self.scene.batches[prefix..]),
            self.scene.arc_streams.len(),
        ) else {
            self.invalidate_pulled_prefix();
            return;
        };
        // At least one *pulled* class must own a retained prefix (arcs have no
        // pulled variant).
        if instance_streams == 0 && mesh_chunks == 0 {
            self.invalidate_pulled_prefix();
            return;
        }
        // A class that fell back to the universal path (no pulled segments) cannot
        // be reused, so a checkpoint with base content but no base segments is
        // refused outright.
        if (instance_streams > 0 && line_base_ranges.is_empty())
            || (mesh_chunks > 0 && mesh_base_ranges.is_empty())
        {
            self.invalidate_pulled_prefix();
            return;
        }
        self.state.pulled_prefix_rebuilds += 1;
        self.scene.pulled_prefix_checkpoint = Some(PulledPrefixCheckpoint {
            device_generation: self.state.device_generation,
            cache_epoch: self.scene.pulled_cache_epoch,
            retained_batches: prefix,
            instance_streams,
            mesh_chunks,
            arc_streams,
            line_segments: line_base_ranges.len(),
            mesh_segments: mesh_base_ranges.len(),
            line_base_ranges,
            mesh_base_ranges,
        });
    }

    /// Diagnostics: suffix commits that reused the retained pulled base.
    pub fn pulled_prefix_reuses(&self) -> u64 {
        self.state.pulled_prefix_reuses
    }

    /// Diagnostics: full pulled rebuilds that (re)established a checkpoint.
    pub fn pulled_prefix_rebuilds(&self) -> u64 {
        self.state.pulled_prefix_rebuilds
    }
}
