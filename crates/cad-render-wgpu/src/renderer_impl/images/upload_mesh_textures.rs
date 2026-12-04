#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// Resolve and upload the mesh material textures of a scene (ADR-0038
    /// D9/D10, ADR-0039 D6).
    ///
    /// `keys` is the deduplicated texture-key set the resident batches reference
    /// (`cad_scene::mesh_texture_keys` / `SceneCache::mesh_texture_keys`), which
    /// includes the base-colour key **and** the four PBR slots. Each key is
    /// resolved through the **same** decoded-image cache the raster images use and
    /// uploaded with the image pipeline's texture layout
    /// ([`Self::image_texture_layout`]), so mesh textures and image quads share one
    /// allocation/decode path.
    ///
    /// Unlike a raster image quad, every mesh texture is uploaded with a
    /// **CPU-generated mip chain** (`texture_mip::generate_mip_levels`, one
    /// `write_texture` per level) and is sampled by the dedicated
    /// `mesh_sampler` (trilinear mip filtering, 16× anisotropy). Without it
    /// a 2048² albedo minified onto a few hundred pixels sampled level 0 alone and
    /// aliased into striations.
    ///
    /// Texel format follows the key's **role**, read from the resident batches:
    ///
    /// * base colour and emissive are colour → `Rgba8UnormSrgb` (linear on sample),
    ///   mips averaged in **linear light** and re-encoded;
    /// * metallic-roughness, normal and occlusion are data → `Rgba8Unorm`. Decoding
    ///   a normal map through sRGB would break the tangent-space normal. Its mips
    ///   are averaged and then **renormalised**; the two scalar maps get a plain
    ///   box average.
    ///
    /// A key used in both roles is uploaded once per role (two textures); that is
    /// rare and keeps each sample correct rather than picking one convention. A
    /// key used as both a normal map and a scalar map gets the `Linear` mip rule
    /// (renormalising a scalar map would corrupt it).
    ///
    /// The budget request and [`ImageUploadReport::bytes`] both count the **whole**
    /// chain, so a mip-chained upload is ~1/3 larger than level 0 and a budget
    /// refusal cannot be dodged by ignoring the extra levels.
    ///
    /// After the residency update, one bind group is created per distinct
    /// five-slot channel set referenced by a resident PBR batch
    /// ([`Self::pbr_bind_groups`]). A slot whose key is unresolved binds its
    /// **identity** texture (channel disabled) and is named in
    /// [`ImageUploadReport::unresolved`]; it is reported again at draw time through
    /// [`Renderer::mesh_texture_fallbacks`]. A batch whose channel set has not been
    /// resolved yet draws with the all-identity bind group.
    ///
    /// This is a texture-residency call only: it creates no draw item and no pick
    /// key (a mesh texture is never pickable on its own — picking resolves the
    /// batch), so it does not touch the pick table, the draw plan or pacing.
    pub fn upload_mesh_textures(
        &mut self,
        keys: &[ResourceKey],
        cache: &DecodedImageCache,
    ) -> CadResult<ImageUploadReport> {
        let device = self
            .gpu
            .device
            .as_ref()
            .ok_or_else(|| CadError::GpuFailure("renderer not initialized".into()))?
            .clone();
        let queue = self
            .gpu
            .queue
            .as_ref()
            .ok_or_else(|| CadError::GpuFailure("renderer not initialized".into()))?
            .clone();
        let texture_layout = self
            .pipelines
            .image_texture_layout
            .as_ref()
            .ok_or_else(|| CadError::GpuFailure("renderer not initialized".into()))?
            .clone();
        // The **mesh** sampler, not the raster-image one: mesh material channels
        // are uploaded with a CPU-generated mip chain, so they need trilinear mip
        // filtering (and anisotropy). `image_sampler` keeps its one-level,
        // `Nearest`-mip behaviour so CAD raster image quads are unchanged.
        let sampler = self
            .pipelines
            .mesh_sampler
            .as_ref()
            .ok_or_else(|| CadError::GpuFailure("renderer not initialized".into()))?
            .clone();

        self.clear_gpu_memory_refusal();
        let mut report = ImageUploadReport::default();
        // Which role each key plays, derived from the resident batches (the scene
        // already sanitised the keys, so a key is only here if a batch declares it).
        let mut colour_role: std::collections::HashSet<ResourceKey> =
            std::collections::HashSet::new();
        let mut data_role: std::collections::HashSet<ResourceKey> =
            std::collections::HashSet::new();
        // The mip filtering rule of each **data** key. A normal map needs
        // renormalisation; metallic-roughness and occlusion are plain linear
        // averages. A key used in both roles gets `Linear`: renormalising a
        // scalar map would corrupt it, and the shared-key case is already
        // ambiguous data rather than a supported configuration.
        let mut data_mip_role: HashMap<ResourceKey, MipRole> = HashMap::new();
        for batch in &self.scene.batches {
            if let Some(key) = &batch.texture {
                colour_role.insert(key.clone());
            }
            if let Some(pbr) = &batch.pbr {
                if let Some(key) = &pbr.emissive_texture {
                    colour_role.insert(key.clone());
                }
                if let Some(key) = &pbr.normal {
                    data_mip_role.entry(key.clone()).or_insert(MipRole::Normal);
                }
                for key in [&pbr.metallic_roughness, &pbr.occlusion]
                    .into_iter()
                    .flatten()
                {
                    data_mip_role.insert(key.clone(), MipRole::Linear);
                }
                for key in [&pbr.metallic_roughness, &pbr.normal, &pbr.occlusion]
                    .into_iter()
                    .flatten()
                {
                    data_role.insert(key.clone());
                }
            }
        }
        let mut live_colour: std::collections::HashSet<ResourceKey> =
            std::collections::HashSet::new();
        let mut live_data: std::collections::HashSet<ResourceKey> =
            std::collections::HashSet::new();
        // A key with no batch role can only come from the caller's list; treat it
        // as a base-colour key (the pre-ADR-0039 contract).
        let mut unresolved: std::collections::BTreeSet<ResourceKey> =
            std::collections::BTreeSet::new();
        // Resolve once so the budget plan and the upload loop see the same
        // decoded bytes (the cache cannot change between the two).
        type ResolvedTexture = (Arc<DecodedImage>, Option<Arc<[u8]>>);
        let sources = self.scene.texture_sources.clone();
        let mut resolved: HashMap<ResourceKey, ResolvedTexture> = HashMap::new();
        let mut decoded_source_bytes = 0u64;
        let mut decoded_source_count = 0u64;
        for key in keys {
            let source = sources.as_ref().and_then(|map| map.get(key).cloned());
            let decoded = cache.get(key).or_else(|| {
                let bytes = source.as_deref()?;
                match crate::texture_source::decode_texture_source(bytes) {
                    Ok(decoded) => {
                        decoded_source_count += 1;
                        decoded_source_bytes += decoded.byte_len() as u64;
                        Some(decoded)
                    }
                    Err(_) => None,
                }
            });
            let Some(decoded) = decoded else {
                unresolved.insert(key.clone());
                continue;
            };
            let expected = decoded.width as usize * decoded.height as usize * 4;
            if decoded.width == 0 || decoded.height == 0 || decoded.rgba.len() != expected {
                unresolved.insert(key.clone());
                continue;
            }
            resolved.insert(key.clone(), (decoded, source));
        }
        // ADR-0114 P1: decide every texture's resident mip level **before** any
        // allocation, from the renderer's own budget. Geometry and raster image
        // textures are reserved first; the remainder bounds the mesh texture set.
        let current_mesh_bytes: u64 = self
            .scene
            .mesh_textures
            .values()
            .chain(self.pipelines.pbr_data_textures.values())
            .map(|texture| gpu_memory::texture_bytes(&texture.texture))
            .sum();
        let memory = self.gpu_memory_report();
        let non_mesh_bytes = memory.total_bytes.saturating_sub(current_mesh_bytes);
        let texture_budget = crate::texture_residency::mesh_texture_budget_bytes(
            memory.budget_bytes,
            non_mesh_bytes,
        );
        let mut entries = Vec::new();
        let mut entry_meta: Vec<(ResourceKey, bool)> = Vec::new();
        for (key, (decoded, _source)) in &resolved {
            let wants_colour = colour_role.contains(key) || !data_role.contains(key);
            let wants_data = data_role.contains(key);
            // At upload no camera is known, so texel count is the priority
            // proxy; the first rendered frame refines it by screen area.
            let priority = f64::from(decoded.width) * f64::from(decoded.height);
            if wants_colour {
                entries.push(crate::texture_residency::ResidencyEntry {
                    key: key.clone(),
                    colour: true,
                    width: decoded.width,
                    height: decoded.height,
                    priority,
                });
                entry_meta.push((key.clone(), true));
                if std::env::var_os("YACR_RESIDENCY_TRACE").is_some() {
                    eprintln!(
                        "residency-entry: key={} colour=true {}x{} chain={}",
                        key.as_str(),
                        decoded.width,
                        decoded.height,
                        crate::texture_residency::chain_bytes_at_skip(
                            decoded.width,
                            decoded.height,
                            0
                        )
                    );
                }
            }
            if wants_data {
                entries.push(crate::texture_residency::ResidencyEntry {
                    key: key.clone(),
                    colour: false,
                    width: decoded.width,
                    height: decoded.height,
                    priority,
                });
                entry_meta.push((key.clone(), false));
            }
        }
        let plan = crate::texture_residency::plan_residency(&entries, texture_budget);
        if std::env::var_os("YACR_RESIDENCY_TRACE").is_some() {
            eprintln!(
                "residency-plan: budget={texture_budget:?} total={} current_mesh={current_mesh_bytes} non_mesh={non_mesh_bytes} entries={} plan_bytes={} downgraded={} fallbacks={}",
                memory.total_bytes,
                entries.len(),
                plan.bytes,
                plan.downgraded,
                plan.fallbacks
            );
        }
        let mut skips: HashMap<(ResourceKey, bool), crate::texture_residency::ResidencyChoice> =
            HashMap::new();
        for (meta, choice) in entry_meta.iter().zip(plan.choices.iter()) {
            skips.insert(meta.clone(), *choice);
        }
        let mut uploaded_any = 0usize;
        for key in keys {
            let wants_colour = colour_role.contains(key) || !data_role.contains(key);
            let wants_data = data_role.contains(key);
            let Some((decoded, source)) = resolved.get(key).cloned() else {
                continue;
            };
            if wants_colour {
                let choice = skips
                    .get(&(key.clone(), true))
                    .copied()
                    .unwrap_or(crate::texture_residency::ResidencyChoice::Level(0));
                if let crate::texture_residency::ResidencyChoice::Level(skip) = choice {
                    let reusable = self.scene.mesh_textures.get(key).is_some_and(|existing| {
                        existing.mip_skip == skip && existing.same_bytes(&decoded, source.as_ref())
                    });
                    if !reusable {
                        let requested = crate::texture_residency::chain_bytes_at_skip(
                            decoded.width,
                            decoded.height,
                            skip,
                        );
                        self.admit_gpu_memory(&[(GpuMemoryCategory::ImageTexture, requested)])?;
                        let created = Self::build_texture_with_format(
                            &device,
                            &queue,
                            &texture_layout,
                            &sampler,
                            &decoded,
                            &self.gpu.gpu_memory,
                            wgpu::TextureFormat::Rgba8UnormSrgb,
                            Some(MipRole::SrgbColour),
                            skip,
                        )
                        .map_err(|error| self.image_allocation_error(key, error))?;
                        report.bytes += created.upload_bytes as u64;
                        if std::env::var_os("YACR_RESIDENCY_TRACE").is_some() {
                            eprintln!(
                                "residency-upload: key={} colour=true skip={skip} requested={requested} actual={}",
                                key.as_str(),
                                gpu_memory::texture_bytes(&created.texture)
                            );
                        }
                        let mut created = created;
                        created.source = source.clone();
                        if source.is_some()
                            && decoded.byte_len()
                                > crate::texture_source::MAX_RETAINED_DECODED_BYTES
                        {
                            created.decoded = None;
                        }
                        self.scene.mesh_textures.insert(key.clone(), created);
                    }
                    live_colour.insert(key.clone());
                    uploaded_any += 1;
                }
            }
            if wants_data {
                let choice = skips
                    .get(&(key.clone(), false))
                    .copied()
                    .unwrap_or(crate::texture_residency::ResidencyChoice::Level(0));
                if let crate::texture_residency::ResidencyChoice::Level(skip) = choice {
                    let reusable =
                        self.pipelines
                            .pbr_data_textures
                            .get(key)
                            .is_some_and(|existing| {
                                existing.mip_skip == skip
                                    && existing.same_bytes(&decoded, source.as_ref())
                            });
                    if !reusable {
                        let role = data_mip_role.get(key).copied().unwrap_or(MipRole::Linear);
                        let requested = crate::texture_residency::chain_bytes_at_skip(
                            decoded.width,
                            decoded.height,
                            skip,
                        );
                        self.admit_gpu_memory(&[(GpuMemoryCategory::ImageTexture, requested)])?;
                        let created = Self::build_texture_with_format(
                            &device,
                            &queue,
                            &texture_layout,
                            &sampler,
                            &decoded,
                            &self.gpu.gpu_memory,
                            wgpu::TextureFormat::Rgba8Unorm,
                            Some(role),
                            skip,
                        )
                        .map_err(|error| self.image_allocation_error(key, error))?;
                        report.bytes += created.upload_bytes as u64;
                        let mut created = created;
                        created.source = source.clone();
                        if source.is_some()
                            && decoded.byte_len()
                                > crate::texture_source::MAX_RETAINED_DECODED_BYTES
                        {
                            created.decoded = None;
                        }
                        self.pipelines
                            .pbr_data_textures
                            .insert(key.clone(), created);
                    }
                    live_data.insert(key.clone());
                    uploaded_any += 1;
                }
            }
        }
        self.scene.residency.decode_bytes = self
            .scene
            .residency
            .decode_bytes
            .saturating_add(decoded_source_bytes);
        self.scene.residency.decode_count = self
            .scene
            .residency
            .decode_count
            .saturating_add(decoded_source_count);
        self.scene.residency.fallback_keys = entry_meta
            .iter()
            .zip(plan.choices.iter())
            .filter(|(_, choice)| {
                matches!(choice, crate::texture_residency::ResidencyChoice::Fallback)
            })
            .map(|((key, _), _)| key.clone())
            .collect();
        self.scene.residency.texture_budget_bytes = texture_budget;
        self.scene.residency.last_view = None;
        self.refresh_residency_stats();
        report.unresolved = unresolved.into_iter().collect();
        report.uploaded = uploaded_any;
        // Prune textures no batch references any more: the maps track the resident
        // set, not history.
        self.scene
            .mesh_textures
            .retain(|key, _| live_colour.contains(key));
        self.pipelines
            .pbr_data_textures
            .retain(|key, _| live_data.contains(key));

        // Rebuild one group-2 bind group per distinct PBR channel set. A missing
        // slot binds its identity texture (channel disabled), never a placeholder.
        self.rebuild_pbr_bind_groups(&device, &sampler);
        Ok(report)
    }

    /// Rebuild every PBR group-2 bind group from the current resident maps.
    ///
    /// Shared by the upload path and the per-frame residency rebuild
    /// (ADR-0114 P1): a residency change replaces a texture handle, so any bind
    /// group that sampled the old view must be recreated.
    pub(crate) fn rebuild_pbr_bind_groups(
        &mut self,
        device: &wgpu::Device,
        sampler: &wgpu::Sampler,
    ) {
        let mut groups = std::collections::BTreeMap::new();
        if let (Some(layout), Some(identities), Some(_)) = (
            self.pipelines.pbr_texture_layout.as_ref(),
            self.pipelines.pbr_identities.as_ref(),
            self.pipelines.pbr_identity_bind_group.as_ref(),
        ) {
            for batch in &self.scene.batches {
                if batch.pbr.is_none() {
                    continue;
                }
                let set = PbrTextureSet::of(batch);
                if groups.contains_key(&set) {
                    continue;
                }
                let bind_group = Self::build_pbr_bind_group(
                    device,
                    layout,
                    sampler,
                    &set,
                    identities,
                    &self.scene.mesh_textures,
                    &self.pipelines.pbr_data_textures,
                );
                groups.insert(set, bind_group);
            }
        }
        self.pipelines.pbr_bind_groups = groups;
    }

    /// Whether an existing texture came from the same decoded/source bytes.
    fn _same_texture_placeholder() {}

    /// One group-2 bind group for a PBR channel set.
    ///
    /// Colour slots (`base`, `emissive`) resolve through the sRGB mesh textures,
    /// data slots (`metallic_roughness`, `normal`, `occlusion`) through the linear
    /// PBR data textures. A missing key falls back to the stored identity view for
    /// that slot, so the channel contributes exactly 1 (or "no perturbation").
    #[allow(clippy::too_many_arguments)]
    fn build_pbr_bind_group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        set: &PbrTextureSet,
        identities: &PbrIdentities,
        colour: &HashMap<ResourceKey, GpuTexture>,
        data: &HashMap<ResourceKey, GpuTexture>,
    ) -> wgpu::BindGroup {
        // A fresh view per bound texture: `GpuTexture` keeps its single-texture
        // bind group, not a view, and composing one view per slot on a base change
        // is cheaper than threading a second handle through the upload struct.
        let view_of = |texture: &GpuTexture| {
            texture
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let colour_view = |key: &Option<ResourceKey>, identity: &wgpu::TextureView| {
            key.as_ref()
                .and_then(|key| colour.get(key))
                .map_or_else(|| identity.clone(), view_of)
        };
        let data_view = |key: &Option<ResourceKey>, identity: &wgpu::TextureView| {
            key.as_ref()
                .and_then(|key| data.get(key))
                .map_or_else(|| identity.clone(), view_of)
        };
        let views = [
            colour_view(&set.base, &identities.white),
            data_view(&set.metallic_roughness, &identities.white),
            data_view(&set.normal, &identities.flat_normal),
            colour_view(&set.emissive, &identities.black),
            data_view(&set.occlusion, &identities.white),
        ];
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cad-pbr-texture-bind"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&views[2]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&views[3]),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&views[4]),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// Monotonic count of PBR batches whose tangent frame could not be generated
    /// from degenerate UVs (ADR-0039 D6).
    ///
    /// Such a batch still draws (scalar factors are valid), but its normal-map
    /// channel is **disabled** rather than evaluated against an invented tangent.
    /// A non-zero value is the [`codes::RENDER_PBR_TANGENT_UNAVAILABLE`]
    /// (`render.pbr.tangent_unavailable`) evidence; the counter only ever
    /// increases and is never reset by a camera or scene change.
    pub fn pbr_tangent_unavailable(&self) -> u64 {
        self.pipelines
            .pbr_tangent_unavailable
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Texture keys a drawn batch wanted but could not sample in the last frame.
    ///
    /// Empty in the normal case. A non-empty list means those batches were drawn
    /// with the untextured pipeline (batch/vertex colour) because the key was not
    /// resident — a decode failure, a refused upload, or an upload that has not
    /// run yet. The renderer never binds a placeholder texture, so this is the
    /// only way that degradation is observable.
    pub fn mesh_texture_fallbacks(&self) -> &[ResourceKey] {
        &self.scene.mesh_texture_fallbacks
    }

    /// The sampler bound at group 2 of the PBR and textured-mesh pipelines:
    /// trilinear mip filtering with 16× anisotropy.
    ///
    /// Crate-visible so the GPU contract in `mesh_pbr_gpu_tests` can sample a
    /// minified texture with the **same** sampler the production bind groups use
    /// (a test-local sampler would not prove anything about the product path).
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn mesh_sampler(&self) -> Option<&wgpu::Sampler> {
        self.pipelines.mesh_sampler.as_ref()
    }

    /// Turn one failed image allocation into the crate's `CadError` **and** the
    /// recorded explicit refusal.
    ///
    /// A device out-of-memory report is classified as
    /// [`GpuMemoryRefusalOrigin::DeviceOutOfMemory`](crate::GpuMemoryRefusalOrigin)
    /// (never a generic failure string); any other captured error is reported with
    /// its own message. The image set is unchanged either way.
    pub(crate) fn image_allocation_error(
        &self,
        resource: &ResourceKey,
        error: PulledAllocationError,
    ) -> CadError {
        match error {
            PulledAllocationError::OutOfMemory(message) => {
                let refusal = self.gpu.gpu_memory.device_out_of_memory(
                    GpuMemoryCategory::ImageTexture,
                    0,
                    message,
                );
                CadError::GpuFailure(refusal.message().to_string())
            }
            PulledAllocationError::Other(message) => CadError::GpuFailure(format!(
                "uploading image {} failed: {message}",
                resource.as_str()
            )),
        }
    }

    /// Upload one decoded RGBA image into a device texture and bind it to the
    /// shared sampler. The returned texture is cached per resource key and
    /// shared by every quad that references it.
    ///
    /// This is the **raster image quad** path: an `Rgba8UnormSrgb` texture with
    /// no mip chain (`mip_level_count: 1`), sampled by the renderer's
    /// `image_sampler`. Mesh material channels take
    /// [`Self::build_texture_with_format`] with a [`MipRole`].
    ///
    /// Fallible: the texture (and its bind group) are created inside the crate's
    /// allocation guard, so a driver refusal is classified instead of reaching
    /// wgpu's default handler, which aborts the process on an invalid handle.
    pub(super) fn build_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        decoded: &Arc<DecodedImage>,
        ledger: &Arc<GpuMemoryLedger>,
    ) -> Result<GpuTexture, PulledAllocationError> {
        Self::build_texture_with_format(
            device,
            queue,
            texture_layout,
            sampler,
            decoded,
            ledger,
            wgpu::TextureFormat::Rgba8UnormSrgb,
            None,
            0,
        )
    }
}
