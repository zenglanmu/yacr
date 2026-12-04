use super::*;

/// A device-resident texture for one [`ResourceKey`], shared by every resident
/// image quad that references it.
///
/// [`Renderer`] caches one per key (see [`Renderer::upload_images`]) so `N`
/// entities referencing the same resource allocate a single texture and bind
/// group rather than `N` copies.
pub(crate) struct GpuTexture {
    /// The uploaded texture. Kept alive both for the bind group and so a new
    /// quad can clone a handle into its [`GpuImage`].
    pub(crate) texture: wgpu::Texture,
    /// Group 2 bind group (texture view + shared sampler), shared by every quad
    /// that samples this key.
    pub(crate) bind_group: wgpu::BindGroup,
    /// Padded RGBA bytes actually uploaded: for level 0, `height` rows of
    /// `width * 4` bytes each rounded up to wgpu's 256-byte copy alignment; a
    /// mesh material texture adds one such figure per generated mip level.
    /// Charged once per key against the frame byte budget.
    pub(crate) upload_bytes: usize,
    /// How many top mip levels were skipped at upload (ADR-0114 P1). `0` means
    /// the texture starts at full resolution; `s > 0` means the resident chain
    /// starts at level `s` and is rebuilt from [`Self::decoded`] when the view
    /// needs more detail. A skipped level is **never** written back as level 0.
    pub(crate) mip_skip: u32,
    /// The CPU mip filtering rule this texture was built with, retained so a
    /// residency rebuild regenerates the same (sRGB/normal/linear) chain.
    pub(crate) mip_role: Option<crate::renderer_impl::MipRole>,
    /// The decoded image this texture was uploaded from, when retained. A large
    /// texture with a compressed [`Self::source`] drops this after upload and is
    /// re-decoded on a residency upgrade instead of keeping the whole RGBA.
    pub(crate) decoded: Option<Arc<DecodedImage>>,
    /// Compressed source bytes (ADR-0114 P1b) retained for on-demand decode.
    pub(crate) source: Option<Arc<[u8]>>,
    /// Source dimensions, retained even when `decoded` is dropped.
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// GPU memory charge of `texture` (released with it). A quad that samples this
    /// texture holds a handle clone but no second charge: the allocation is
    /// counted once, where it was created.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) texture_charge: GpuCharge,
}

impl GpuTexture {
    /// Whether this resident texture came from the same bytes as `decoded` /
    /// `source`. Content-addressed document keys make the source `Arc` identity a
    /// stable check; cache-only textures fall back to the decoded `Arc`.
    pub(crate) fn same_bytes(
        &self,
        decoded: &Arc<DecodedImage>,
        source: Option<&Arc<[u8]>>,
    ) -> bool {
        match (self.source.as_ref(), source) {
            (Some(existing), Some(candidate)) => Arc::ptr_eq(existing, candidate),
            _ => self
                .decoded
                .as_ref()
                .is_some_and(|existing| Arc::ptr_eq(existing, decoded)),
        }
    }
}

/// One uploaded raster image: a textured quad plus the bind groups needed to
/// draw it. Owned by [`Renderer`] and rebuilt by [`Renderer::upload_images`].
pub(crate) struct GpuImage {
    /// The resource key this quad samples; quads sharing a key share a texture.
    pub(crate) resource: ResourceKey,
    /// World-space quad vertices (position + uv), indexed by `index_buffer`.
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: wgpu::Buffer,
    pub(crate) index_count: u32,
    pub(crate) vertex_count: u32,
    /// Group 2: the sampled texture and its sampler (shared per resource key).
    pub(crate) texture_bind_group: wgpu::BindGroup,
    /// A handle to the shared texture, kept alive for as long as the texture view
    /// bound in `texture_bind_group` is used.
    pub(crate) _texture: wgpu::Texture,
    /// Padded texture bytes for this quad's resource key, charged to the frame
    /// byte budget once per key (not once per quad).
    pub(crate) texture_bytes: usize,
    /// Constant per-image alpha, already sanitized at upload.
    pub(crate) alpha: f32,
    /// Paint order relative to sibling images (larger is later/on top). Full
    /// interleaving with geometry batches is *not* implemented (see
    /// [`Renderer::upload_images`]).
    pub(crate) draw_order: i64,
    /// Display-only brightness/contrast/fade/monochrome transfer, copied from
    /// the `ImageBatch` and encoded into the per-image uniform at draw time.
    pub(crate) adjust: ImageAdjust,
    /// Exact bytes this quad uploads (vertex + index buffers).
    pub(crate) upload_bytes: usize,
    /// This image's renderer pick key (see [`PickTable`]).
    pub(crate) pick_key: u32,
    /// The full identities this quad can belong to (an `ImageBatch` carries its
    /// own `sources`), preserved for the CPU-side pick table.
    pub(crate) sources: Vec<SelectionRef>,
    /// GPU memory charge of this quad's vertex buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) vertex_charge: GpuCharge,
    /// GPU memory charge of this quad's index buffer.
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) index_charge: GpuCharge,
}
