#![allow(unused_imports, unused_macros)]
use super::*;

/// One draw the id pass issues: the geometry plus the uniform slot that carries
/// its batch's pick key.
#[derive(Debug, Clone, Copy)]
pub(crate) enum PickDraw {
    /// A legacy per-batch draw (lines, meshes, `MeshEdges`, transparent batches).
    Legacy(usize),
    /// One instanced line run: `(stream, first instance, instance count)`.
    LineRun(usize, u32, u32),
    /// One SDF conic run: `(stream, first instance, instance count)`.
    ArcRun(usize, u32, u32),
    /// One merged mesh run: `(chunk, first index, one-past-last index)`.
    MeshRun(usize, u32, u32),
    /// One textured image quad.
    Image(usize),
}
impl Renderer {
    /// Create the id-pass pipelines. Mirrors the color pass's per-topology
    /// primitive state (same winding, culling and depth compare) so the id pass
    /// rasterizes the same fragments the user sees; depth writes are on for every
    /// id draw so the front-most fragment wins.
    pub(crate) fn create_pick_pipelines(&mut self, device: &wgpu::Device) {
        let (Some(camera_layout), Some(flags_layout), Some(image_layout)) = (
            self.pipelines.layout.clone(),
            self.pipelines.flags_layout.clone(),
            self.pipelines.image_texture_layout.clone(),
        ) else {
            return;
        };
        let id_format = self.targets.id_format;
        let pick_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cad-pick-pipeline-layout"),
            bind_group_layouts: &[Some(&camera_layout)],
            immediate_size: 0,
        });
        // The image pipeline uses the *color* image pipeline's group order
        // (camera, flags table, sampled texture) so `draw_image` can bind the
        // texture at group 2 exactly as it does in the color pass. The flags
        // group is unused by the id shader but must be present (and bound) to
        // satisfy the pipeline layout.
        let pick_image_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cad-pick-image-pipeline-layout"),
            bind_group_layouts: &[
                Some(&camera_layout),
                Some(&flags_layout),
                Some(&image_layout),
            ],
            immediate_size: 0,
        });
        let module = |label: &str, body: &str| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(pick_shader_source(body, id_format).into()),
            })
        };

        let line_shader = module("cad-pick-lines", PICK_LINE_SHADER);
        let line_instanced_shader = module("cad-pick-lines-instanced", PICK_LINE_INSTANCED_SHADER);
        let mesh_shader = module("cad-pick-mesh", PICK_MESH_SHADER);
        let mesh_merged_shader = module("cad-pick-mesh-merged", PICK_MESH_MERGED_SHADER);
        let image_shader = module("cad-pick-image", PICK_IMAGE_SHADER);

        // Line primitives: no culling, `LessEqual` and depth writes on, exactly
        // like `cad-lines-pipeline`. Both the legacy per-batch and the instanced
        // line pipelines now rasterize anti-aliased triangle-list quads.
        let line_primitive = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        };
        let line_depth = wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        };
        self.pipelines.pick_line_pipeline = Some(device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("cad-pick-lines-pipeline"),
                layout: Some(&pick_layout),
                vertex: wgpu::VertexState {
                    module: &line_shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(line_quad_layout())],
                },
                primitive: line_primitive,
                depth_stencil: Some(line_depth.clone()),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(IdFragment::new(&line_shader, id_format).state()),
                multiview_mask: None,
                cache: None,
            },
        ));
        self.pipelines.pick_line_instanced_pipeline = Some(device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("cad-pick-lines-instanced-pipeline"),
                layout: Some(&pick_layout),
                vertex: wgpu::VertexState {
                    module: &line_instanced_shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[
                        Some(position_only_layout()),
                        // The accelerated tier's instance buffer is also its
                        // pulled storage buffer (64-byte stride); the id pass must
                        // read the same layout or it would rasterize different
                        // fragments.
                        Some(if self.scene.render_tier == RenderTier::Accelerated {
                            line_instance_layout_64()
                        } else {
                            line_instance_layout()
                        }),
                    ],
                },
                primitive: line_primitive,
                depth_stencil: Some(line_depth.clone()),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(IdFragment::new(&line_instanced_shader, id_format).state()),
                multiview_mask: None,
                cache: None,
            },
        ));

        // SDF conic id pass: the same SDF as `arc.wgsl` (see `pick_arc.wgsl`),
        // discarding below half-pixel coverage. Same primitive/depth state as the
        // colour arc pipeline.
        let arc_shader = module("cad-pick-arcs", PICK_ARC_SHADER);
        self.pipelines.pick_arc_pipeline = Some(device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("cad-pick-arcs-pipeline"),
                layout: Some(&pick_layout),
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
                    cull_mode: None,
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: Some(line_depth.clone()),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(IdFragment::new(&arc_shader, id_format).state()),
                multiview_mask: None,
                cache: None,
            },
        ));

        // Mesh primitives: back-face culled with `Less`, matching
        // `cad-mesh-pipeline`. Two winding variants, as in the color pass.
        let mesh_pipeline = |front_face: wgpu::FrontFace, label: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pick_layout),
                vertex: wgpu::VertexState {
                    module: &mesh_shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[
                        Some(mesh_vertex_layout()),
                        Some(mesh_normal_layout()),
                        Some(mesh_color_layout()),
                    ],
                },
                primitive: mesh_primitive(front_face),
                depth_stencil: Some(mesh_depth()),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(IdFragment::new(&mesh_shader, id_format).state()),
                multiview_mask: None,
                cache: None,
            })
        };
        self.pipelines.pick_mesh_pipeline = Some(mesh_pipeline(
            wgpu::FrontFace::Ccw,
            "cad-pick-mesh-pipeline",
        ));
        self.pipelines.pick_mesh_pipeline_mirrored = Some(mesh_pipeline(
            wgpu::FrontFace::Cw,
            "cad-pick-mesh-pipeline-mirrored",
        ));

        let merged_pipeline = |front_face: wgpu::FrontFace, label: &str| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pick_layout),
                vertex: wgpu::VertexState {
                    module: &mesh_merged_shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(mesh_merged_layout())],
                },
                primitive: mesh_primitive(front_face),
                depth_stencil: Some(mesh_depth()),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(IdFragment::new(&mesh_merged_shader, id_format).state()),
                multiview_mask: None,
                cache: None,
            })
        };
        self.pipelines.pick_mesh_merged_pipeline = Some(merged_pipeline(
            wgpu::FrontFace::Ccw,
            "cad-pick-mesh-merged-pipeline",
        ));
        self.pipelines.pick_mesh_merged_pipeline_mirrored = Some(merged_pipeline(
            wgpu::FrontFace::Cw,
            "cad-pick-mesh-merged-pipeline-mirrored",
        ));

        self.pipelines.pick_image_pipeline = Some(device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("cad-pick-image-pipeline"),
                layout: Some(&pick_image_layout),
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
                    // Image quads are never culled in the color pass either.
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
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(IdFragment::new(&image_shader, id_format).state()),
                multiview_mask: None,
                cache: None,
            },
        ));
    }

    /// Ensure the id target (and its private depth buffer) matches the color
    /// target's size.
    pub(crate) fn ensure_pick_target(&mut self, device: &wgpu::Device) -> Result<(), RenderError> {
        let (width, height) = self.targets.target_size;
        if self.targets.pick_target.is_some() && self.targets.pick_size == (width, height) {
            return Ok(());
        }
        let limit = device.limits().max_texture_dimension_2d;
        if width == 0 || height == 0 || width > limit || height > limit {
            return Err(RenderError::Frame(format!(
                "id target {width}x{height} is not renderable on this adapter"
            )));
        }
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        // The id pass needs its own colour and depth attachment; gate both before
        // creating either, so a refused pick target leaves the previous one (and
        // the frame) intact.
        let colour_request =
            gpu_memory::texture_alloc_bytes(self.targets.id_format.texture_format(), size, 1, 1);
        let depth_request = gpu_memory::texture_alloc_bytes(DEPTH_FORMAT, size, 1, 1);
        self.try_admit_gpu_memory(&[
            (GpuMemoryCategory::ColorTarget, colour_request),
            (GpuMemoryCategory::DepthTarget, depth_request),
        ])?;
        let texture = self.create_texture_checked(
            device,
            &wgpu::TextureDescriptor {
                label: Some("cad-pick-target"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.targets.id_format.texture_format(),
                // COPY_SRC is the single texel readback; the target is never sampled.
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            },
            GpuMemoryCategory::ColorTarget,
            colour_request,
        )?;
        let depth = self.create_texture_checked(
            device,
            &wgpu::TextureDescriptor {
                label: Some("cad-pick-depth"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            },
            GpuMemoryCategory::DepthTarget,
            depth_request,
        )?;
        self.targets.pick_target_charge = Some(self.gpu_charge(
            GpuMemoryCategory::ColorTarget,
            gpu_memory::texture_bytes(&texture),
        ));
        self.targets.pick_depth_charge = Some(self.gpu_charge(
            GpuMemoryCategory::DepthTarget,
            gpu_memory::texture_bytes(&depth),
        ));
        self.targets.pick_view = Some(texture.create_view(&wgpu::TextureViewDescriptor::default()));
        self.targets.pick_depth_view =
            Some(depth.create_view(&wgpu::TextureViewDescriptor::default()));
        self.targets.pick_target = Some(texture);
        self.targets.pick_size = (width, height);
        Ok(())
    }

    /// Whether this key's whole-entity draw is suppressed by the selection flags.
    ///
    /// Mirrors the colour pass's `FLAG_HIDDEN` discard exactly (`shaders/*.wgsl`:
    /// `if (flags_ctl.enabled != 0u && (flag_bits(key) & FLAG_HIDDEN) != 0u) {
    /// discard; }`): while the toggle is off (`flags_enabled == false`, i.e. the
    /// control uniform's `enabled` word is zero) the flags path is inert and hides
    /// nothing, and a key is suppressed only when its bits carry `FLAG_HIDDEN`.
    /// The id-pass shaders never sample a flags texture, so the discard is applied
    /// here, per whole-entity draw: skipping the draw makes the id pass rasterise
    /// whatever lies beneath the hidden entity — the same picture the colour pass
    /// draws.
    pub(crate) fn draw_suppressed_by_flags(&self, key: u32) -> bool {
        self.state.flags_enabled && (self.pick_key_flags(key) & cad_scene::FLAG_HIDDEN) != 0
    }
}
