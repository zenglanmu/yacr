impl Renderer {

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
