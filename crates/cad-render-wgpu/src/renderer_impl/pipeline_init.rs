use super::pipeline_image_init::ImagePipelines;
use super::*;

/// Every pipeline/layout/sampler created from one device, returned as a bundle
/// so [`Renderer::initialize_with_device`] can attach them after resetting the
/// previous device generation's resident state.
pub(super) struct DevicePipelines {
    pub(super) layout: wgpu::BindGroupLayout,
    pub(super) line_pipeline: wgpu::RenderPipeline,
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
            &pipeline_layout,
            &mesh_shader,
            self.targets.target_format,
            wgpu::FrontFace::Ccw,
            true,
            self.targets.msaa_samples,
            "cad-mesh-pipeline",
        );
        let mesh_pipeline_mirrored = Self::create_mesh_pipeline(
            device,
            &pipeline_layout,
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
            &pipeline_layout,
            &mesh_shader,
            self.targets.target_format,
            wgpu::FrontFace::Ccw,
            false,
            self.targets.msaa_samples,
            "cad-mesh-pipeline-transparent",
        );
        let mesh_pipeline_mirrored_transparent = Self::create_mesh_pipeline(
            device,
            &pipeline_layout,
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
            &pipeline_layout,
            &mesh_merged_shader,
            self.targets.target_format,
            wgpu::FrontFace::Ccw,
            self.targets.msaa_samples,
            "cad-mesh-merged-pipeline",
        );
        let mesh_pipeline_merged_mirrored = Self::create_mesh_merged_pipeline(
            device,
            &pipeline_layout,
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
            accelerated,
        );

        let (mask_pipeline, mask_frame_pipeline) = Self::create_mask_pipelines(
            device,
            &pipeline_layout,
            &line_shader,
            self.targets.target_format,
        );

        DevicePipelines {
            layout,
            line_pipeline,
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
        }
    }
}
