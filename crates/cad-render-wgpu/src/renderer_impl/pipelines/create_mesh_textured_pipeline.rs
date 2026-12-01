#![allow(unused_imports, unused_macros)]
use super::*;

impl Renderer {
    /// Create one textured-mesh pipeline (`mesh_textured`, ADR-0038 D9).
    ///
    /// It is the mesh pipeline's state plus a UV0 vertex buffer:
    ///
    /// * vertex slots 0/1/2 = position/normal/colour, exactly as the untextured
    ///   mesh pipeline; slot 3 = `Float32x2` UV0 (stride 8), bound only for a
    ///   batch that carries a texture;
    /// * group 3 = the image pipeline's `texture_2d<f32>` + filtering sampler
    ///   layout, so a mesh texture and a raster image share one texture layout;
    /// * `depth_compare: Less` with `depth_write` matching the variant (true for
    ///   opaque, false for the transparent pair), back-face culling with the same
    ///   `front_face` rule as the corresponding mesh pipeline.
    ///
    /// Nothing here is shared with the untextured pipelines, so their behaviour is
    /// untouched by this feature.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn create_mesh_textured_pipeline(
        device: &wgpu::Device,
        pipeline_layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
        format: wgpu::TextureFormat,
        front_face: wgpu::FrontFace,
        depth_write: bool,
        samples: u32,
        label: &str,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(mesh_vertex_layout()),
                    Some(mesh_normal_layout()),
                    Some(mesh_color_layout()),
                    Some(mesh_uv_layout()),
                ],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(depth_write),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: samples.max(1),
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Create the textured-mesh pipeline family (ADR-0038 D9).
    ///
    /// Four pipelines shadow the untextured mesh set — opaque/transparent ×
    /// normal/mirrored — so a textured batch keeps exactly the depth and winding
    /// behaviour it would have had without a texture. They are a separate family
    /// because they add a UV0 vertex buffer (slot 3) and group 3 (sampled texture
    /// and filtering sampler, the image pipeline's layout); nothing about the
    /// existing mesh pipelines changes.
    pub(crate) fn create_mesh_textured_pipelines(
        device: &wgpu::Device,
        camera_layout: &wgpu::BindGroupLayout,
        flags_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        texture_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
        samples: u32,
    ) -> (
        wgpu::RenderPipeline,
        wgpu::RenderPipeline,
        wgpu::RenderPipeline,
        wgpu::RenderPipeline,
    ) {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cad-mesh-textured"),
            source: wgpu::ShaderSource::Wgsl(MESH_TEXTURED_SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cad-mesh-textured-pipeline-layout"),
            // Flags stay at group 1 so every colour pipeline in this crate agrees
            // on the selection table's index; group 2 is the cast-shadow state and
            // the sampled mesh texture is group 3.
            bind_group_layouts: &[
                Some(camera_layout),
                Some(flags_layout),
                Some(shadow_layout),
                Some(texture_layout),
            ],
            immediate_size: 0,
        });
        let make = |front_face: wgpu::FrontFace, depth_write: bool, label: &str| {
            Self::create_mesh_textured_pipeline(
                device,
                &pipeline_layout,
                &shader,
                format,
                front_face,
                depth_write,
                samples,
                label,
            )
        };
        (
            make(wgpu::FrontFace::Ccw, true, "cad-mesh-textured-pipeline"),
            make(
                wgpu::FrontFace::Cw,
                true,
                "cad-mesh-textured-pipeline-mirrored",
            ),
            make(
                wgpu::FrontFace::Ccw,
                false,
                "cad-mesh-textured-pipeline-transparent",
            ),
            make(
                wgpu::FrontFace::Cw,
                false,
                "cad-mesh-textured-pipeline-mirrored-transparent",
            ),
        )
    }

    /// Group-1 layout of the selection-flags table: an integer lookup texture
    /// (`texture_2d<u32>`, addressed with `textureLoad`) plus a 16-byte control
    /// uniform. Deliberately a texture, not a vertex-stage storage buffer, so the
    /// layout stays WebGL2-safe.
    pub(crate) fn create_flags_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cad-flags-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Uint,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(u64::from(FLAGS_CTL_BYTES)),
                    },
                    count: None,
                },
            ],
        })
    }

    /// Capability snapshot derived from the actual shared device, not the request.
    pub(crate) fn caps_for(device: &wgpu::Device) -> BackendCapabilities {
        plan::caps_from(
            device.adapter_info().backend,
            cfg!(target_arch = "wasm32"),
            &device.limits(),
        )
    }

    /// Activated backend, or `None` before a device has been initialized.
    pub fn active_backend(&self) -> Option<ActiveBackend> {
        self.gpu.active_backend
    }

    pub fn capabilities(&self) -> Option<(ActiveBackend, bool, u32)> {
        let device = self.gpu.device.as_ref()?;
        let caps = Self::caps_for(device);
        Some((caps.actual, caps.compute, caps.max_texture_dimension))
    }

    /// Whether the device has been observed lost and still needs rebuilding.
    pub fn is_device_lost(&self) -> bool {
        self.state.device_lost
    }

    /// Set the bounded wait used to classify a submitted frame.
    ///
    /// The default (1 s) targets interactive hosts. Software Vulkan (lavapipe)
    /// can take longer for a large frame; a headless caller raises this so a
    /// slow CPU frame is not misclassified as [`RenderError::DeviceLost`].
    pub fn set_poll_timeout(&mut self, timeout: std::time::Duration) {
        self.state.poll_timeout = timeout;
    }

    pub(crate) fn ensure_target(&mut self, target: &RenderTarget) -> Result<(), RenderError> {
        let size = (target.width.max(1), target.height.max(1));
        // The frame input is the live MSAA request. Reconciling may rebuild the
        // base pipeline family and drop the old attachments; it never touches
        // the committed batches or the resident scene.
        self.reconcile_msaa(target.samples)?;
        let samples = self.targets.msaa_samples.max(1);
        if self.targets.target.is_some()
            && self.targets.overlay_target.is_some()
            && self.targets.target_size == size
            && self.targets.target_samples == samples
        {
            return Ok(());
        }
        let device = self
            .gpu
            .device
            .as_ref()
            .ok_or_else(|| RenderError::NotInitialized("renderer not initialized".into()))?;
        let extent = wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        };
        // A frame larger than the adapter's texture limit must fail with a
        // structured frame error, not a `create_texture` validation panic.
        let limit = device.limits().max_texture_dimension_2d;
        if extent.width > limit || extent.height > limit {
            return Err(RenderError::Frame(format!(
                "render target {}x{} exceeds the adapter's maximum texture dimension {limit}",
                extent.width, extent.height
            )));
        }
        // Budget gate **before** any target exists: a refused frame size costs no
        // allocation and the previous targets keep rendering (see `gpu_memory`).
        // All four attachments are admitted in one call, so a refusal can never
        // publish a partially allocated base/overlay pair. The base pair carries
        // the MSAA sample multiplier; the presented pair stays 1×.
        let base_colour_request =
            gpu_memory::texture_alloc_bytes(self.targets.target_format, extent, samples, 1);
        let base_depth_request = gpu_memory::texture_alloc_bytes(DEPTH_FORMAT, extent, samples, 1);
        let overlay_colour_request =
            gpu_memory::texture_alloc_bytes(self.targets.target_format, extent, 1, 1);
        let overlay_depth_request = gpu_memory::texture_alloc_bytes(DEPTH_FORMAT, extent, 1, 1);
        self.try_admit_gpu_memory(&[
            (GpuMemoryCategory::ColorTarget, base_colour_request),
            (GpuMemoryCategory::DepthTarget, base_depth_request),
            (GpuMemoryCategory::ColorTarget, overlay_colour_request),
            (GpuMemoryCategory::DepthTarget, overlay_depth_request),
        ])?;
        let texture = self.create_texture_checked(
            device,
            &wgpu::TextureDescriptor {
                label: Some("cad-base-target"),
                size: extent,
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format: self.targets.target_format,
                // COPY_SRC is only legal on a single-sample texture; the MSAA
                // path resolves into the presented overlay instead of copying.
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | if samples == 1 {
                        wgpu::TextureUsages::COPY_SRC
                    } else {
                        wgpu::TextureUsages::empty()
                    },
                view_formats: &[],
            },
            GpuMemoryCategory::ColorTarget,
            base_colour_request,
        )?;
        let depth = self.create_texture_checked(
            device,
            &wgpu::TextureDescriptor {
                label: Some("cad-base-depth"),
                size: extent,
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            GpuMemoryCategory::DepthTarget,
            base_depth_request,
        )?;
        // The presented target: at 1× it receives `copy(base colour)`; at n× it
        // is the base pass's resolve target. Then the 1× overlay/mask pass draws
        // UI on top. COPY_SRC serves the headless readback and the host's
        // presentation path.
        let overlay_texture = self.create_texture_checked(
            device,
            &wgpu::TextureDescriptor {
                label: Some("cad-overlay-target"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.targets.target_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            GpuMemoryCategory::ColorTarget,
            overlay_colour_request,
        )?;
        let overlay_depth = self.create_texture_checked(
            device,
            &wgpu::TextureDescriptor {
                label: Some("cad-overlay-depth"),
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            GpuMemoryCategory::DepthTarget,
            overlay_depth_request,
        )?;
        // Replace the charges with the new targets': dropping the previous set
        // releases exactly the bytes the old offscreen targets held.
        self.targets.target_view =
            Some(texture.create_view(&wgpu::TextureViewDescriptor::default()));
        self.targets.depth_view = Some(depth.create_view(&wgpu::TextureViewDescriptor::default()));
        self.targets.overlay_view =
            Some(overlay_texture.create_view(&wgpu::TextureViewDescriptor::default()));
        self.targets.overlay_depth_view =
            Some(overlay_depth.create_view(&wgpu::TextureViewDescriptor::default()));
        self.targets.target_charge = Some(self.gpu_charge(
            GpuMemoryCategory::ColorTarget,
            gpu_memory::texture_bytes(&texture),
        ));
        self.targets.depth_charge = Some(self.gpu_charge(
            GpuMemoryCategory::DepthTarget,
            gpu_memory::texture_bytes(&depth),
        ));
        self.targets.overlay_target_charge = Some(self.gpu_charge(
            GpuMemoryCategory::ColorTarget,
            gpu_memory::texture_bytes(&overlay_texture),
        ));
        self.targets.overlay_depth_charge = Some(self.gpu_charge(
            GpuMemoryCategory::DepthTarget,
            gpu_memory::texture_bytes(&overlay_depth),
        ));
        self.targets.target = Some(texture);
        self.targets.overlay_target = Some(overlay_texture);
        self.targets.overlay_depth = Some(overlay_depth);
        self.state.texture_revision += 1;
        self.targets.target_size = size;
        self.targets.target_samples = samples;
        Ok(())
    }
}
