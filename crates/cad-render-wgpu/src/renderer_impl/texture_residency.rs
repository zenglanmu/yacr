//! Per-frame texture residency (ADR-0114 P1).
//!
//! [`Renderer::upload_mesh_textures`](crate::Renderer::upload_mesh_textures)
//! chooses a **budget-safe** initial mip level per texture before anything is
//! allocated. This module refines that choice from the real view: the highest
//! screen-area textures keep (or regain) level 0, distant ones stay coarse, and
//! the decision is executed by recreating a texture from its retained decoded
//! source. A skipped level is never written back as a permanent level-0
//! replacement.
//!
//! The work is bounded: a frame rebuilds at most
//! [`MAX_TEXTURE_REBUILDS_PER_FRAME`] textures. The remaining changes stay
//! queued (`pending_texture_rebuilds`) and are applied on later frames; a busy
//! view never blocks the frame on a full texture upload.

use super::*;
use crate::texture_residency::{
    chain_bytes_at_skip, mesh_texture_budget_bytes, plan_residency, screen_area_px,
    ResidencyChoice, ResidencyEntry,
};

/// Texture rebuilds one frame may perform. Drops/fallbacks only free memory and
/// are not counted; every level rebuild (sharper or coarser) is.
pub(crate) const MAX_TEXTURE_REBUILDS_PER_FRAME: usize = 4;

/// One planned residency change for a resident texture.
struct Rebuild {
    key: ResourceKey,
    colour: bool,
    from: u32,
    /// `None` means the texture is dropped and draws untextured.
    to: Option<u32>,
}

impl Renderer {
    /// The latest render-residency counters (ADR-0114 P0).
    ///
    /// Diagnostics only; reading it never re-plans or touches the GPU.
    pub fn residency_stats(&self) -> RenderResidencyStats {
        self.scene.residency.stats.clone()
    }

    /// Recompute the texture half of [`RenderResidencyStats`] from the resident
    /// maps. Cheap (one pass over resident textures), called on upload and after
    /// a residency change — never per frame otherwise.
    pub(crate) fn refresh_residency_stats(&mut self) {
        let previous = &self.scene.residency.stats;
        let mut stats = RenderResidencyStats {
            texture_budget_bytes: self.scene.residency.texture_budget_bytes,
            texture_fallbacks: self.scene.residency.fallback_keys.len() as u64,
            pending_texture_rebuilds: self.scene.residency.pending_rebuilds,
            // Edge/cluster counters are produced by the frame path; keep them.
            edge_segments_total: previous.edge_segments_total,
            edge_segments_skipped: previous.edge_segments_skipped,
            edge_pixels_skipped: previous.edge_pixels_skipped,
            mesh_clusters_total: previous.mesh_clusters_total,
            mesh_clusters_selected: previous.mesh_clusters_selected,
            mesh_cluster_error_px: previous.mesh_cluster_error_px,
            mesh_triangles_selected: previous.mesh_triangles_selected,
            mesh_cluster_culling: self.pipelines.mesh_cluster_cull_pipeline.is_some(),
            texture_decode_count: self.scene.residency.decode_count,
            texture_decode_bytes: self.scene.residency.decode_bytes,
            mesh_chunk_triangles_selected: previous.mesh_chunk_triangles_selected,
            mesh_chunk_clusters_total: previous.mesh_chunk_clusters_total,
            mesh_chunk_clusters_selected: previous.mesh_chunk_clusters_selected,
            mesh_chunk_cluster_error_px: previous.mesh_chunk_cluster_error_px,
            ..RenderResidencyStats::default()
        };
        for texture in self
            .scene
            .mesh_textures
            .values()
            .chain(self.pipelines.pbr_data_textures.values())
        {
            stats.texture_keys_resident += 1;
            stats.texture_bytes_resident = stats
                .texture_bytes_resident
                .saturating_add(gpu_memory::texture_bytes(&texture.texture));
            if texture.mip_skip > 0 {
                stats.texture_keys_downgraded += 1;
            }
            stats.texture_mip_skip_sum += u64::from(texture.mip_skip);
        }
        self.scene.residency.stats = stats;
    }

    /// Refine the resident mesh-texture mip levels for the current view.
    ///
    /// Returns `true` when at least one texture was rebuilt or dropped. The
    /// decision is view-dependent, so it is skipped while the camera and device
    /// generation are unchanged. A texture whose source is no longer decodable
    /// cannot exist (the decoded `Arc` is retained by the texture), so every
    /// resident key is rebuildable.
    pub(crate) fn refresh_texture_residency(
        &mut self,
        projection: FrameProjection,
        camera_position: [f32; 3],
        target: &RenderTarget,
    ) -> bool {
        if self.scene.mesh_textures.is_empty() && self.pipelines.pbr_data_textures.is_empty() {
            self.scene.residency.last_view = None;
            return false;
        }
        let signature = view_signature(
            projection,
            camera_position,
            target.width,
            target.height,
            self.state.device_generation,
        );
        if self.scene.residency.last_view == Some(signature)
            && self.scene.residency.pending_rebuilds == 0
        {
            return false;
        }
        self.scene.residency.last_view = Some(signature);

        // Screen-space priority of every key a batch references.
        let mut priorities: HashMap<(ResourceKey, bool), f64> = HashMap::new();
        for batch in &self.scene.batches {
            let area = screen_area_px(projection, batch.aabb);
            if area <= 0.0 {
                continue;
            }
            if let Some(key) = &batch.texture {
                let score = priorities.entry((key.clone(), true)).or_insert(0.0);
                *score = score.max(area);
            }
            if let Some(pbr) = &batch.pbr {
                for key in [&pbr.emissive_texture].into_iter().flatten() {
                    let score = priorities.entry((key.clone(), true)).or_insert(0.0);
                    *score = score.max(area);
                }
                for key in [&pbr.metallic_roughness, &pbr.normal, &pbr.occlusion]
                    .into_iter()
                    .flatten()
                {
                    let score = priorities.entry((key.clone(), false)).or_insert(0.0);
                    *score = score.max(area);
                }
            }
        }

        let mut entries = Vec::new();
        let mut metas: Vec<(ResourceKey, bool)> = Vec::new();
        for (key, texture) in &self.scene.mesh_textures {
            let texels = f64::from(texture.width) * f64::from(texture.height);
            entries.push(ResidencyEntry {
                key: key.clone(),
                colour: true,
                width: texture.width,
                height: texture.height,
                priority: priorities.get(&(key.clone(), true)).copied().unwrap_or(0.0) * texels,
            });
            metas.push((key.clone(), true));
        }
        for (key, texture) in &self.pipelines.pbr_data_textures {
            let texels = f64::from(texture.width) * f64::from(texture.height);
            entries.push(ResidencyEntry {
                key: key.clone(),
                colour: false,
                width: texture.width,
                height: texture.height,
                priority: priorities
                    .get(&(key.clone(), false))
                    .copied()
                    .unwrap_or(0.0)
                    * texels,
            });
            metas.push((key.clone(), false));
        }

        let current_mesh_bytes: u64 = self
            .scene
            .mesh_textures
            .values()
            .chain(self.pipelines.pbr_data_textures.values())
            .map(|texture| gpu_memory::texture_bytes(&texture.texture))
            .sum();
        let memory = self.gpu_memory_report();
        let budget = mesh_texture_budget_bytes(
            memory.budget_bytes,
            memory.total_bytes.saturating_sub(current_mesh_bytes),
        );
        self.scene.residency.texture_budget_bytes = budget;
        let plan = plan_residency(&entries, budget);

        let mut rebuilds: Vec<Rebuild> = Vec::new();
        let mut fallback_keys = self.scene.residency.fallback_keys.clone();
        for (index, choice) in plan.choices.iter().enumerate() {
            let meta = &metas[index];
            let current = if meta.1 {
                self.scene.mesh_textures.get(&meta.0).map(|t| t.mip_skip)
            } else {
                self.pipelines
                    .pbr_data_textures
                    .get(&meta.0)
                    .map(|t| t.mip_skip)
            };
            let Some(from) = current else { continue };
            match *choice {
                ResidencyChoice::Level(to) if to != from => rebuilds.push(Rebuild {
                    key: meta.0.clone(),
                    colour: meta.1,
                    from,
                    to: Some(to),
                }),
                ResidencyChoice::Fallback => {
                    fallback_keys.insert(meta.0.clone());
                    rebuilds.push(Rebuild {
                        key: meta.0.clone(),
                        colour: meta.1,
                        from,
                        to: None,
                    });
                }
                _ => {
                    fallback_keys.remove(&meta.0);
                }
            }
        }
        self.scene.residency.fallback_keys = fallback_keys;
        if rebuilds.is_empty() {
            self.scene.residency.pending_rebuilds = 0;
            self.refresh_residency_stats();
            return false;
        }

        // Free first: drops/fallbacks, then coarser levels, then sharper ones.
        rebuilds.sort_by_key(|rebuild| match rebuild.to {
            None => 0u8,
            Some(to) if to > rebuild.from => 1,
            Some(_) => 2,
        });

        let device = self.gpu.device.clone();
        let queue = self.gpu.queue.clone();
        let texture_layout = self.pipelines.image_texture_layout.clone();
        let sampler = self.pipelines.mesh_sampler.clone();
        let (Some(device), Some(queue), Some(texture_layout), Some(sampler)) =
            (device, queue, texture_layout, sampler)
        else {
            return false;
        };

        let mut resident_bytes = current_mesh_bytes;
        let mut applied = 0usize;
        let mut changed = false;
        let mut deferred = 0u64;
        for rebuild in rebuilds {
            let (format, role, retained, source, old_bytes) = if rebuild.colour {
                let Some(texture) = self.scene.mesh_textures.get(&rebuild.key) else {
                    continue;
                };
                (
                    wgpu::TextureFormat::Rgba8UnormSrgb,
                    texture.mip_role,
                    texture.decoded.clone(),
                    texture.source.clone(),
                    gpu_memory::texture_bytes(&texture.texture),
                )
            } else {
                let Some(texture) = self.pipelines.pbr_data_textures.get(&rebuild.key) else {
                    continue;
                };
                (
                    wgpu::TextureFormat::Rgba8Unorm,
                    texture.mip_role,
                    texture.decoded.clone(),
                    texture.source.clone(),
                    gpu_memory::texture_bytes(&texture.texture),
                )
            };
            // A large texture drops its decoded RGBA after upload; re-decode its
            // compressed source only when this level is actually rebuilt.
            let decoded_from_source = retained.is_none();
            let decoded = match retained {
                Some(decoded) => decoded,
                None => {
                    let Some(source) = source.as_deref() else {
                        deferred += 1;
                        continue;
                    };
                    match crate::texture_source::decode_texture_source(source) {
                        Ok(decoded) => {
                            self.scene.residency.decode_count =
                                self.scene.residency.decode_count.saturating_add(1);
                            self.scene.residency.decode_bytes = self
                                .scene
                                .residency
                                .decode_bytes
                                .saturating_add(decoded.byte_len() as u64);
                            decoded
                        }
                        Err(_) => {
                            deferred += 1;
                            continue;
                        }
                    }
                }
            };
            let Some(to) = rebuild.to else {
                // Reclaim before allocating anything else.
                if rebuild.colour {
                    self.scene.mesh_textures.remove(&rebuild.key);
                } else {
                    self.pipelines.pbr_data_textures.remove(&rebuild.key);
                }
                resident_bytes = resident_bytes.saturating_sub(old_bytes);
                changed = true;
                continue;
            };
            // A level rebuild regenerates the chain from the decoded source, so
            // every one is bounded; the rest is retried on a later frame.
            if applied >= MAX_TEXTURE_REBUILDS_PER_FRAME {
                deferred += 1;
                continue;
            }
            let new_bytes = chain_bytes_at_skip(decoded.width, decoded.height, to);
            let is_upgrade = to < rebuild.from;
            if is_upgrade {
                // Never exceed the target on a sharper rebuild. A deferred
                // upgrade is retried after the cheaper changes freed space.
                if budget.is_some_and(|budget| {
                    resident_bytes
                        .saturating_sub(old_bytes)
                        .saturating_add(new_bytes)
                        > budget
                }) {
                    deferred += 1;
                    continue;
                }
            }
            if rebuild.colour {
                self.scene.mesh_textures.remove(&rebuild.key);
            } else {
                self.pipelines.pbr_data_textures.remove(&rebuild.key);
            }
            match Self::build_texture_with_format(
                &device,
                &queue,
                &texture_layout,
                &sampler,
                &decoded,
                &self.gpu.gpu_memory,
                format,
                role,
                to,
            ) {
                Ok(texture) => {
                    let mut texture = texture;
                    texture.source = source.clone();
                    if decoded_from_source
                        && source.is_some()
                        && decoded.byte_len() > crate::texture_source::MAX_RETAINED_DECODED_BYTES
                    {
                        texture.decoded = None;
                    }
                    let bytes = gpu_memory::texture_bytes(&texture.texture);
                    if rebuild.colour {
                        self.scene
                            .mesh_textures
                            .insert(rebuild.key.clone(), texture);
                    } else {
                        self.pipelines
                            .pbr_data_textures
                            .insert(rebuild.key.clone(), texture);
                    }
                    resident_bytes = resident_bytes
                        .saturating_sub(old_bytes)
                        .saturating_add(bytes);
                    self.scene.residency.fallback_keys.remove(&rebuild.key);
                }
                Err(_) => {
                    resident_bytes = resident_bytes.saturating_sub(old_bytes);
                    self.scene
                        .residency
                        .fallback_keys
                        .insert(rebuild.key.clone());
                }
            }
            applied = applied.saturating_add(1);
            changed = true;
        }
        self.scene.residency.pending_rebuilds = deferred;
        if changed {
            self.rebuild_pbr_bind_groups(&device, &sampler);
        }
        self.refresh_residency_stats();
        changed
    }
}

/// Hash the view facts that can change texture priority.
fn view_signature(
    projection: FrameProjection,
    camera_position: [f32; 3],
    width: u32,
    height: u32,
    device_generation: u64,
) -> u64 {
    let mut hash = device_generation ^ (u64::from(width) << 32) ^ u64::from(height);
    let mut mix = |bits: u64| {
        hash ^= bits
            .wrapping_add(0x9e37_79b9_7f4a_7c15)
            .wrapping_add(hash << 6)
            .wrapping_add(hash >> 2);
    };
    mix(projection.world_per_px().to_bits());
    for value in camera_position {
        mix(u64::from(value.to_bits()));
    }
    hash
}
