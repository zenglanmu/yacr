#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// [`Self::build_texture`] with an explicit texel format and mip role.
    ///
    /// Base-colour and emissive maps are colour and use `Rgba8UnormSrgb`; the
    /// metallic-roughness, normal and occlusion maps are linear data and use
    /// `Rgba8Unorm` (ADR-0039 D6) — sRGB-decoding a normal map would corrupt it.
    ///
    /// `mip_role` decides the CPU mip filtering rule ([`MipRole`]); `None`
    /// creates a one-level texture. When it is `Some`, the texture is created
    /// with the full chain and **every** level is written, so the sampler can
    /// select any of them.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_texture_with_format(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture_layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        decoded: &Arc<DecodedImage>,
        ledger: &Arc<GpuMemoryLedger>,
        format: wgpu::TextureFormat,
        mip_role: Option<MipRole>,
        mip_skip: u32,
    ) -> Result<GpuTexture, PulledAllocationError> {
        // Levels 1..end, generated here on the CPU: the bytes are already
        // decoded, the result is deterministic and no backend-specific render
        // pass (or per-backend variance) is involved.
        let levels = mip_role.map_or_else(Vec::new, |role| {
            generate_mip_levels(decoded.rgba.as_ref(), decoded.width, decoded.height, role)
        });
        // ADR-0114 P1: a residency level of `s` starts the chain at the `s`-th
        // generated mip. The skipped levels are simply not uploaded; the decoded
        // source stays in `GpuTexture::decoded`, so the texture can be rebuilt at
        // a sharper level later. A raster image (no mip chain) cannot skip.
        let skip = if mip_role.is_some() {
            mip_skip.min(levels.len() as u32)
        } else {
            0
        };
        let (base_width, base_height, base_rgba) = if skip == 0 {
            (decoded.width, decoded.height, decoded.rgba.as_ref())
        } else {
            let level = &levels[skip as usize - 1];
            (level.width, level.height, level.rgba.as_slice())
        };
        let chain = &levels[skip as usize..];
        // Level 0 (of the resident chain) plus every remaining generated level.
        let mip_levels = 1 + chain.len() as u32;
        if mip_role.is_some() {
            debug_assert_eq!(
                mip_levels,
                mip_level_count(base_width, base_height),
                "a skipped chain must still cover its own base"
            );
        }
        let texture = allocation_guard(device, || {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("cad-image-texture"),
                size: wgpu::Extent3d {
                    width: base_width,
                    height: base_height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: mip_levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        })?;
        // One `write_texture` per level, each with that level's own size and
        // 256-byte-padded row stride (level 0 included).
        let mut upload_bytes =
            write_texture_level(queue, &texture, 0, base_width, base_height, base_rgba);
        for (index, level) in chain.iter().enumerate() {
            upload_bytes += write_texture_level(
                queue,
                &texture,
                index as u32 + 1,
                level.width,
                level.height,
                &level.rgba,
            );
        }
        // `TextureViewDescriptor::default()` spans **every** mip level
        // (`base_mip_level: 0`, `mip_level_count: None`), so each bind group below
        // exposes the whole chain to the sampler.
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = allocation_guard(device, || {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cad-image-texture-bind"),
                layout: texture_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            })
        })?;
        let texture_charge = ledger.charge(
            GpuMemoryCategory::ImageTexture,
            gpu_memory::texture_bytes(&texture),
        );
        Ok(GpuTexture {
            texture,
            bind_group,
            // Every resident level's padded bytes: a mip-chained texture reports
            // (and is charged) more than level 0 alone.
            upload_bytes,
            mip_skip: skip,
            mip_role,
            decoded: Some(Arc::clone(decoded)),
            source: None,
            width: decoded.width,
            height: decoded.height,
            texture_charge,
        })
    }
}
