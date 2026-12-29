// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::pipeline_image_init::ImagePipelines;
use super::*;

/// Every pipeline/layout/sampler created from one device, returned as a bundle
/// so [`Renderer::initialize_with_device`] can attach them after resetting the
/// previous device generation's resident state.
pub(super) struct DevicePipelines {
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) line_pipeline: wgpu::RenderPipeline,
    pub(super) mesh_cluster_cull_pipeline: Option<wgpu::ComputePipeline>,
    pub(super) mesh_cluster_cull_layout: Option<wgpu::BindGroupLayout>,
    pub(super) mesh_cluster_planes: Option<wgpu::Buffer>,
    pub(super) line_instanced_pipeline: wgpu::RenderPipeline,
    pub(super) arc_pipeline: wgpu::RenderPipeline,
    pub(super) unit_quad_buffer: wgpu::Buffer,
    pub(super) mesh_pipeline: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_mirrored: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_transparent: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_mirrored_transparent: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_merged: wgpu::RenderPipeline,
    pub(super) mesh_pipeline_merged_mirrored: wgpu::RenderPipeline,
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
    pub(super) mask_pipeline: wgpu::RenderPipeline,
    pub(super) mask_frame_pipeline: wgpu::RenderPipeline,
    pub(super) image_texture_layout: wgpu::BindGroupLayout,
    pub(super) image_sampler: wgpu::Sampler,
    pub(super) mesh_sampler: wgpu::Sampler,
    pub(super) ui_geometry: Option<GeometryPipelines>,
    pub(super) shadow_layout: wgpu::BindGroupLayout,
    pub(super) shadow_depth_layout: wgpu::BindGroupLayout,
    pub(super) shadow_depth_bind_group: wgpu::BindGroup,
    pub(super) shadow_sampler: wgpu::Sampler,
    pub(super) shadow_dummy_texture: wgpu::Texture,
    pub(super) shadow_dummy_view: wgpu::TextureView,
    pub(super) shadow_uniform: wgpu::Buffer,
    pub(super) shadow_disabled_bind_group: wgpu::BindGroup,
    pub(super) shadow_slot_size: u32,
    pub(super) shadow_pipeline_batch: wgpu::RenderPipeline,
    pub(super) shadow_pipeline_merged: wgpu::RenderPipeline,
}

impl Renderer {
    pub(super) fn build_device_pipelines(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        flags_layout: &wgpu::BindGroupLayout,
        accelerated: bool,
    ) -> DevicePipelines {
        let line_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-lines"),
            source: wgpu::ShaderSource::Wgsl(LINE_SHADER.into()),
        });
        let line_instanced_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-lines-instanced"),
            source: wgpu::ShaderSource::Wgsl(LINE_INSTANCED_SHADER.into()),
        });
        let mesh_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-mesh"),
            source: wgpu::ShaderSource::Wgsl(MESH_SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cad-camera-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    // One shared uniform buffer is bound with a per-draw dynamic
                    // offset (the batch's slot); see `UniformArena`.
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(u64::from(UNIFORM_STRUCT_BYTES)),
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cad-pipeline-layout"),
            bind_group_layouts: &[Some(&layout), Some(flags_layout)],
            immediate_size: 0,
        });
        // Cast shadows: group 2 of every mesh pipeline. A separate layout keeps
        // the line/arc/image/mask/conic pipelines on their existing two groups
        // and keeps the shadow state out of the pinned 192-byte camera uniform.
        let shadow_layout = Self::create_shadow_layout(device);
        let mesh_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cad-mesh-pipeline-layout"),
            bind_group_layouts: &[Some(&layout), Some(flags_layout), Some(&shadow_layout)],
            immediate_size: 0,
        });
        // Anti-aliased line pipeline: a pre-expanded triangle-list quad per
        // segment (see `shaders/line.wgsl` and
        // `docs/adr/0009-antialiased-line-strokes.md`). Each vertex carries the
        // segment endpoints plus a quad corner.
        let line_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cad-lines-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &line_shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(line_quad_layout())],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: self.msaa_state(),
            fragment: Some(wgpu::FragmentState {
                module: &line_shader,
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
        // Instanced line pipeline: the same primitive/depth/blend state as the
        // line pipeline, but slot 0 is the shared unit segment and slot 1 is the
        // per-instance buffer (`VertexStepMode::Instance`).
        let line_instanced_pipeline =
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("cad-lines-instanced-pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &line_instanced_shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[
                        Some(position_only_layout()),
                        // On the accelerated tier the instance buffer is also the
                        // pulled storage buffer, so it uses the 64-byte stride.
                        Some(if accelerated {
                            line_instance_layout_64()
                        } else {
                            line_instance_layout()
                        }),
                    ],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None,
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: self.msaa_state(),
                fragment: Some(wgpu::FragmentState {
                    module: &line_instanced_shader,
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
        // SDF conic pipeline (slice B): one instance per analytic circle/arc, the
        // shared unit quad expanded to the conic's extent. Same layout/depth/blend
        // state as the line pipeline (the flags table is group 1); the fragment
        // shader computes the signed distance and discards the quad outside the
        // anti-aliased band.
        let arc_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-arcs"),
            source: wgpu::ShaderSource::Wgsl(ARC_SHADER.into()),
        });
        let arc_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cad-arcs-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &arc_shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(position_only_layout()), Some(arc_instance_layout())],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                // The quad may be mirrored by the conic frame; never cull it.
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: self.msaa_state(),
            fragment: Some(wgpu::FragmentState {
                module: &arc_shader,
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
        // One shared unit quad `[0,1]^2` (two triangles) for every SDF conic draw
        // and every anti-aliased instanced line draw (the six corners match
        // `line_pulled.wgsl`'s constant table).
        let unit_quad_buffer = Self::vertex_buffer(
            device,
            Some(queue),
            &pack_positions(&[
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ]),
        );
        let mesh_pipeline = Self::create_mesh_pipeline(
            device,
            &mesh_pipeline_layout,
            &mesh_shader,
            self.targets.target_format,
            wgpu::FrontFace::Ccw,
            true,
            self.targets.msaa_samples,
            "cad-mesh-pipeline",
        );
        let mesh_pipeline_mirrored = Self::create_mesh_pipeline(
            device,
            &mesh_pipeline_layout,
            &mesh_shader,
            self.targets.target_format,
            wgpu::FrontFace::Cw,
            true,
            self.targets.msaa_samples,
            "cad-mesh-pipeline-mirrored",
        );
        // Transparent variants: depth-tested but not depth-written, so the
        // back-to-front pass composites instead of hiding geometry behind it.
        let mesh_pipeline_transparent = Self::create_mesh_pipeline(
            device,
            &mesh_pipeline_layout,
            &mesh_shader,
            self.targets.target_format,
            wgpu::FrontFace::Ccw,
            false,
            self.targets.msaa_samples,
            "cad-mesh-pipeline-transparent",
        );
        let mesh_pipeline_mirrored_transparent = Self::create_mesh_pipeline(
            device,
            &mesh_pipeline_layout,
            &mesh_shader,
            self.targets.target_format,
            wgpu::FrontFace::Cw,
            false,
            self.targets.msaa_samples,
            "cad-mesh-pipeline-mirrored-transparent",
        );
        // Merged-mesh pipelines: the flat-merge layout (one interleaved buffer
        // carrying position/normal/baked colour/entity) and the same shading
        // body. Only opaque chunks are merged, so there is no transparent
        // variant; a merged chunk never spans both mirror states.
        let mesh_merged_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-mesh-merged"),
            source: wgpu::ShaderSource::Wgsl(MESH_MERGED_SHADER.into()),
        });
        let mesh_pipeline_merged = Self::create_mesh_merged_pipeline(
            device,
            &mesh_pipeline_layout,
            &mesh_merged_shader,
            self.targets.target_format,
            wgpu::FrontFace::Ccw,
            self.targets.msaa_samples,
            "cad-mesh-merged-pipeline",
        );
        let mesh_pipeline_merged_mirrored = Self::create_mesh_merged_pipeline(
            device,
            &mesh_pipeline_layout,
            &mesh_merged_shader,
            self.targets.target_format,
            wgpu::FrontFace::Cw,
            self.targets.msaa_samples,
            "cad-mesh-merged-pipeline-mirrored",
        );
        let ImagePipelines {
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
        } = self.build_image_pipelines(
            device,
            queue,
            &layout,
            flags_layout,
            &pipeline_layout,
            &mesh_pipeline_layout,
            &shadow_layout,
            accelerated,
        );

        let (mask_pipeline, mask_frame_pipeline) = Self::create_mask_pipelines(
            device,
            &pipeline_layout,
            &line_shader,
            self.targets.target_format,
        );

        // Cast-shadow resources (group 2): a comparison sampler, a 1x1 dummy
        // depth texture for the disabled path, one dynamic uniform buffer (one
        // slot is enough while the feature is off), and the two depth-only
        // pipelines. The 2048² map itself is allocated lazily on first use.
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("cad-shadow-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_dummy_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("cad-shadow-dummy"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_dummy_view = shadow_dummy_texture.create_view(&wgpu::TextureViewDescriptor {
            aspect: wgpu::TextureAspect::DepthOnly,
            ..Default::default()
        });
        let alignment = device.limits().min_uniform_buffer_offset_alignment.max(16);
        let shadow_slot_size = plan::SHADOW_UNIFORM_BYTES.div_ceil(alignment) * alignment;
        let shadow_uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cad-shadow-uniforms"),
            size: u64::from(shadow_slot_size),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // Explicit zero fill: `params.z == 0` is the disabled flag the visible
        // shaders branch on before they ever sample the dummy depth texture.
        queue.write_buffer(
            &shadow_uniform,
            0,
            &[0u8; plan::SHADOW_UNIFORM_BYTES as usize],
        );
        let shadow_disabled_bind_group = Self::create_shadow_bind_group(
            device,
            &shadow_layout,
            &shadow_uniform,
            &shadow_dummy_view,
            &shadow_sampler,
            "cad-shadow-disabled",
        );
        // The depth pass binds only the uniform: binding the map it renders into
        // would be a resource-usage conflict inside the same pass.
        let shadow_depth_layout = Self::create_shadow_depth_layout(device);
        let shadow_depth_bind_group = Self::create_shadow_depth_bind_group(
            device,
            &shadow_depth_layout,
            &shadow_uniform,
            "cad-shadow-depth-bind",
        );
        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("cad-shadow-pipeline-layout"),
                bind_group_layouts: &[Some(&shadow_depth_layout)],
                immediate_size: 0,
            });
        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-shadow-mesh"),
            source: wgpu::ShaderSource::Wgsl(SHADOW_SHADER.into()),
        });
        let shadow_pipeline_batch = Self::create_shadow_pipeline(
            device,
            &shadow_pipeline_layout,
            &shadow_shader,
            shadow_vertex_layout(12),
            "cad-shadow-batch-pipeline",
        );
        let shadow_pipeline_merged = Self::create_shadow_pipeline(
            device,
            &shadow_pipeline_layout,
            &shadow_shader,
            shadow_vertex_layout(plan::MESH_VERTEX_STRIDE),
            "cad-shadow-merged-pipeline",
        );

        // ADR-0114 P4: native compute culling for LOD clusters. The capability
        // is explicit: without `MULTI_DRAW_INDIRECT_COUNT` (and on wasm/WebGL2)
        // this is `None` and the selected LOD level draws whole.
        #[cfg(not(target_arch = "wasm32"))]
        let (mesh_cluster_cull_pipeline, mesh_cluster_cull_layout, mesh_cluster_planes) = if device
            .features()
            .contains(wgpu::Features::MULTI_DRAW_INDIRECT_COUNT)
        {
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("cad-mesh-cluster-cull-layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: false },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: false },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(96),
                        },
                        count: None,
                    },
                ],
            });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("cad-mesh-cluster-cull-pipeline-layout"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("cad-mesh-cluster-cull"),
                source: wgpu::ShaderSource::Wgsl(
                    include_str!("../../shaders/mesh_cluster_cull.wgsl").into(),
                ),
            });
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("cad-mesh-cluster-cull-pipeline"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });
            let planes = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("cad-mesh-cluster-planes"),
                size: 96,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            (Some(pipeline), Some(layout), Some(planes))
        } else {
            (None, None, None)
        };
        #[cfg(target_arch = "wasm32")]
        let (mesh_cluster_cull_pipeline, mesh_cluster_cull_layout, mesh_cluster_planes) =
            (None, None, None);
        DevicePipelines {
            layout,
            line_pipeline,
            mesh_cluster_cull_pipeline,
            mesh_cluster_cull_layout,
            mesh_cluster_planes,
            line_instanced_pipeline,
            arc_pipeline,
            unit_quad_buffer,
            mesh_pipeline,
            mesh_pipeline_mirrored,
            mesh_pipeline_transparent,
            mesh_pipeline_mirrored_transparent,
            mesh_pipeline_merged,
            mesh_pipeline_merged_mirrored,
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
            mask_pipeline,
            mask_frame_pipeline,
            image_texture_layout,
            image_sampler,
            mesh_sampler,
            ui_geometry,
            shadow_layout,
            shadow_depth_layout,
            shadow_depth_bind_group,
            shadow_sampler,
            shadow_dummy_texture,
            shadow_dummy_view,
            shadow_uniform,
            shadow_disabled_bind_group,
            shadow_slot_size,
            shadow_pipeline_batch,
            shadow_pipeline_merged,
        }
    }

    /// Group-2 layout of every mesh pipeline: the per-object shadow uniform
    /// (dynamic offset), the light-space depth map and its comparison sampler.
    pub(crate) fn create_shadow_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cad-shadow-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(u64::from(
                            plan::SHADOW_UNIFORM_BYTES,
                        )),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        })
    }

    /// Layout of the depth-only shadow pass: one dynamic uniform (the same
    /// 80-byte per-object matrix/params struct), no map/sampler binding.
    pub(crate) fn create_shadow_depth_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cad-shadow-depth-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(u64::from(plan::SHADOW_UNIFORM_BYTES)),
                },
                count: None,
            }],
        })
    }

    pub(crate) fn create_shadow_depth_bind_group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        label: &str,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: uniform,
                    offset: 0,
                    size: wgpu::BufferSize::new(u64::from(plan::SHADOW_UNIFORM_BYTES)),
                }),
            }],
        })
    }

    pub(crate) fn create_shadow_bind_group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
        label: &str,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniform,
                        offset: 0,
                        size: wgpu::BufferSize::new(u64::from(plan::SHADOW_UNIFORM_BYTES)),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// One depth-only shadow pipeline. `fragment: None` is deliberate: the pass
    /// writes depth and nothing else. Back faces are not culled (an open mesh
    /// still casts) and a small rasterizer bias keeps a lit surface from
    /// shadowing itself.
    fn create_shadow_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        vertex_layout: wgpu::VertexBufferLayout<'static>,
        label: &str,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(vertex_layout)],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        })
    }
}

/// Position-only vertex layout for the shadow depth pipelines.
///
/// The per-batch buffer is a packed `[f32; 3]` stream (stride 12); a merged
/// chunk is the 44-byte interleaved layout whose first field is the same
/// position. Declaring only `@location(0)` (rather than reusing the full merged
/// layout with its unused normal/colour/entity attributes) keeps the depth
/// pipeline exactly as wide as the shader consumes.
fn shadow_vertex_layout(stride: u32) -> wgpu::VertexBufferLayout<'static> {
    const ATTRIBUTES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
    wgpu::VertexBufferLayout {
        array_stride: u64::from(stride),
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRIBUTES,
    }
}
