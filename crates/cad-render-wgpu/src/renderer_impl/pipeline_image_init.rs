use super::*;

/// Image, textured-mesh and PBR pipeline families plus their sampler/bind-group
/// resources, created as one bundle.
pub(super) struct ImagePipelines {
    pub(super) mesh_pipeline_textured: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_textured_mirrored: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_textured_transparent: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_textured_mirrored_transparent: wgpu::RenderPipeline,
    pub(super) image_pipeline: wgpu::RenderPipeline,
    pub(super) mesh_pbr_pipelines: [wgpu::RenderPipeline; 4],
    pub(super) mesh_pbr_uv_pipelines: [wgpu::RenderPipeline; 4],
    pub(super) mesh_pbr_flat_pipelines: [wgpu::RenderPipeline; 4],
    pub(super) pbr_texture_layout: wgpu::BindGroupLayout,
    pub(super) pbr_identities: PbrIdentities,
    pub(super) pbr_identity_bind_group: wgpu::BindGroup,
    pub(super) image_texture_layout: wgpu::BindGroupLayout,
    pub(super) image_sampler: wgpu::Sampler,
    pub(super) mesh_sampler: wgpu::Sampler,
    pub(super) ui_geometry: Option<GeometryPipelines>,
}

impl Renderer {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn build_image_pipelines(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        flags_layout: &wgpu::BindGroupLayout,
        pipeline_layout: &wgpu::PipelineLayout,
        mesh_pipeline_layout: &wgpu::PipelineLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        accelerated: bool,
    ) -> ImagePipelines {
        let image_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-image"),
            source: wgpu::ShaderSource::Wgsl(IMAGE_SHADER.into()),
        });
        let image_texture_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("cad-image-texture-layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let image_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("cad-image-pipeline-layout"),
                // Flags precede the sampled texture so every geometry pipeline in
                // this crate binds the flags table at the same group index.
                bind_group_layouts: &[
                    Some(layout),
                    Some(flags_layout),
                    Some(&image_texture_layout),
                ],
                immediate_size: 0,
            });
        // The overlay pass draws UI (grid/axes/cursor/previews) at 1× even when
        // the base pass is multisampled, so mask edges and 1 px UI strokes are
        // never resolved. With MSAA off the base set is reused (`None`).
        let ui_geometry = (self.targets.msaa_samples > 1).then(|| {
            Self::create_geometry_pipelines(
                device,
                pipeline_layout,
                mesh_pipeline_layout,
                &image_pipeline_layout,
                self.targets.target_format,
                accelerated,
                1,
            )
        });
        // Textured mesh (ADR-0038 D9): a **separate** pipeline family, so the
        // untextured `mesh` pipelines keep exactly their previous vertex layouts,
        // bind groups and draw state. Group 2 is the image pipeline's texture
        // layout, and the primitive/depth state matches the mesh pair it shadows
        // (see `create_mesh_textured_pipelines`).
        let (
            mesh_pipeline_textured,
            mesh_pipeline_textured_mirrored,
            mesh_pipeline_textured_transparent,
            mesh_pipeline_textured_mirrored_transparent,
        ) = Self::create_mesh_textured_pipelines(
            device,
            layout,
            flags_layout,
            shadow_layout,
            &image_texture_layout,
            self.targets.target_format,
            self.targets.msaa_samples,
        );
        // PBR channel (ADR-0039 D6): another separate family, so the untextured and
        // textured pipelines keep their exact layout/state. Group 2 is the PBR
        // channel layout (five textures + sampler); the identity textures are
        // created once here so an absent channel always has its neutral sample.
        let pbr_texture_layout = Self::create_pbr_texture_layout(device);
        let pbr_identities = Self::create_pbr_identities(device, queue);
        let (mesh_pbr_pipelines, mesh_pbr_uv_pipelines, mesh_pbr_flat_pipelines) =
            Self::create_mesh_pbr_pipelines(
                device,
                layout,
                flags_layout,
                shadow_layout,
                &pbr_texture_layout,
                self.targets.target_format,
                self.targets.msaa_samples,
            );
        let image_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cad-image-pipeline"),
            layout: Some(&image_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &image_shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(image_vertex_layout())],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                // A transformed unit square may be mirrored; culling would drop
                // legitimate images, so image quads are never culled.
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                // Same depth format as the mesh pipeline, `LessEqual` so a
                // coplanar overlay is not rejected by the depth test.
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: self.msaa_state(),
            fragment: Some(wgpu::FragmentState {
                module: &image_shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.targets.target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let image_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cad-image-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            // Image quads upload `mip_level_count: 1`, so the mip filter can
            // never select anything but level 0: CAD raster images keep exactly
            // the sampling they had. (Mesh material channels use
            // `mesh_sampler` below, which does filter mips.)
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        // Mesh material sampler (ADR-0039 D6 + the CPU mip chain): trilinear
        // filtering between the uploaded levels plus 16× anisotropy, so a large
        // albedo on a small screen footprint is filtered rather than
        // point-sampled from level 0. Mips are a genuine quality fix; they were
        // **not** the cause of the striation/smear defect — that was the
        // `ClampToEdge` wrap below, which forced every out-of-range `V` to the
        // texture's last row (see ADR-0044 §7).
        //
        // Wrap is `Repeat` for U and V: glTF 2.0's default sampler wrap is
        // REPEAT (10497), and the importer does not carry `wrapS`/`wrapT`
        // through, so REPEAT is the only honest mode for mesh material
        // textures. A document that declares a different wrap is named by the
        // importer (`import.gltf.sampler_wrap_not_imported`) rather than
        // silently reinterpreted. W stays `ClampToEdge`: a 2-D material texture
        // never samples it. (Khronos `DamagedHelmet` has V ∈ [1, 2] with a
        // default `{}` sampler; clamping there showed one stretched row as
        // 1-D bands, zero-metal and black emissive.)
        //
        // A separate sampler, not a change to `image_sampler`: the latter is
        // shared with CAD raster image quads, whose `ClampToEdge` rendering must
        // not change.
        //
        // Backend limit: wgpu clamps `anisotropy_clamp` to `min(16)` on a device
        // that reports `DownlevelFlags::ANISOTROPIC_FILTERING` (16 is the
        // interface ceiling, so 16 is never reduced there) and substitutes 1 on
        // one that does not (for example WebGL2). The renderer holds a `Device`,
        // not an `Adapter`, so that substitution cannot be observed here; it is a
        // documented backend limit, not a silent fallback in this code.
        let mesh_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cad-mesh-sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 16,
            ..Default::default()
        });
        // All-identity PBR bind group: the fallback for a batch whose channel set
        // has not been resolved (or is entirely absent), so a PBR batch always has
        // a legal group 3 and a disabled channel is a neutral multiply.
        let pbr_identity_bind_group = Self::create_pbr_identity_bind_group(
            device,
            &pbr_texture_layout,
            &pbr_identities,
            &mesh_sampler,
        );

        ImagePipelines {
            mesh_pipeline_textured,
            mesh_pipeline_textured_mirrored,
            mesh_pipeline_textured_transparent,
            mesh_pipeline_textured_mirrored_transparent,
            image_pipeline,
            mesh_pbr_pipelines,
            mesh_pbr_uv_pipelines,
            mesh_pbr_flat_pipelines,
            pbr_texture_layout,
            pbr_identities,
            pbr_identity_bind_group,
            image_texture_layout,
            image_sampler,
            mesh_sampler,
            ui_geometry,
        }
    }
}
