use super::*;

/// Device, queue and GPU-memory accounting owned by one renderer instance.
pub(crate) struct GpuResources {
    /// Real activated backend. `None` until a device is initialized.
    pub(crate) active_backend: Option<ActiveBackend>,
    pub(crate) device: Option<wgpu::Device>,
    pub(crate) queue: Option<wgpu::Queue>,
    /// Measurement-only timestamp resources (ADR 0013 class 1). `Some` only when
    /// the explicit opt-in was enabled **and** the device granted the feature
    /// set; `None` on the product configuration. Reused across frames (created
    /// once in [`Renderer::set_gpu_time_measurement`]); never a runtime
    /// dependency of the render path.
    pub(crate) gpu_time: Option<GpuTimeResources>,
    /// The explicit measurement state token ([`gpu_time::GpuTimeState`]) carried
    /// onto every [`FrameStats`]. `Disabled` until the opt-in is applied.
    pub(crate) gpu_time_state: gpu_time::GpuTimeState,
    /// Test hook: override the feature set `set_gpu_time_measurement` reads, so
    /// the `Unsupported(<feature>)` path is exercisable without faking a device
    /// that lacks `TIMESTAMP_QUERY`. `None` uses the live device's granted set.
    pub(crate) gpu_time_feature_override: Option<wgpu::Features>,
    /// Monotonic count of measurement-resource creations. It must stay `1` across
    /// frames once measurement is enabled (the query set / buffers are reused,
    /// never re-allocated per frame); diagnostics only.
    pub(crate) gpu_time_resource_creations: u64,
    /// Device-resident GPU memory ledger: per-category accounting, the peak, the
    /// budget policy and the last explicit refusal (see [`gpu_memory`]). Shared
    /// with every [`GpuCharge`], so dropping a GPU resource releases its bytes.
    pub(crate) gpu_memory: Arc<GpuMemoryLedger>,
    /// VRAM-relative policy in force (see [`GpuBudgetConfig`]); the ledger keeps the resolved result.
    pub(crate) gpu_budget_config: GpuBudgetConfig,
    /// One-probe-per-device VRAM cache; interior mutability so `&self` reports can resolve it.
    pub(crate) gpu_vram: std::sync::Mutex<VramCache>,
}

/// Every device-created pipeline, bind-group layout, sampler and texture.
pub(crate) struct GeometryResources {
    pub(crate) layout: Option<wgpu::BindGroupLayout>,
    pub(crate) line_pipeline: Option<wgpu::RenderPipeline>,
    /// Native-only cluster-culling compute pipeline and layout (ADR-0114 P4).
    /// `None` on a carrier without `MULTI_DRAW_INDIRECT_COUNT` (WebGL2/wasm and
    /// any native adapter that lacks it); the cluster LOD then draws whole levels.
    pub(crate) mesh_cluster_cull_pipeline: Option<wgpu::ComputePipeline>,
    pub(crate) mesh_cluster_cull_layout: Option<wgpu::BindGroupLayout>,
    /// Six frustum planes (`6 × vec4<f32>`, 96 bytes), rewritten once per frame.
    pub(crate) mesh_cluster_planes: Option<wgpu::Buffer>,
    #[allow(dead_code)]
    pub(crate) mesh_cluster_planes_charge: Option<GpuCharge>,
    /// Instanced line pipeline: one instance per 2-vertex segment, expanded into
    /// an anti-aliased quad against [`Renderer::unit_quad_buffer`].
    pub(crate) line_instanced_pipeline: Option<wgpu::RenderPipeline>,
    /// SDF conic pipeline: one instance per analytic circle/arc, expanded against
    /// [`Renderer::unit_quad_buffer`].
    pub(crate) arc_pipeline: Option<wgpu::RenderPipeline>,
    /// Shared unit quad `[0,1]^2` (6 vertices, `TriangleList`) bound at slot 0 of
    /// the SDF conic **and** the anti-aliased instanced line pipelines.
    pub(crate) unit_quad_buffer: Option<wgpu::Buffer>,
    pub(crate) mesh_pipeline: Option<wgpu::RenderPipeline>,
    /// Mirrored mesh pipeline: same shader but `front_face = Cw`, so mirrored
    /// batches cull the correct side instead of the visible one.
    pub(crate) mesh_pipeline_mirrored: Option<wgpu::RenderPipeline>,
    /// Transparent (`0 < alpha < 1`) mesh pipelines: same shaders, but depth
    /// writes are disabled so a back-to-front transparent pass does not occlude
    /// the geometry behind it with its own depth.
    pub(crate) mesh_pipeline_transparent: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_mirrored_transparent: Option<wgpu::RenderPipeline>,
    /// Merged-mesh pipelines: the flat-merge vertex layout (interleaved
    /// position/normal/baked-colour/entity) and the same shading body as the
    /// mesh pipelines. `_mirrored` uses `front_face = Cw`, like the legacy pair.
    pub(crate) mesh_pipeline_merged: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_merged_mirrored: Option<wgpu::RenderPipeline>,
    /// Textured-mesh pipelines (ADR-0038 D9): the mesh state plus a UV0 slot and
    /// group 3 = texture + sampler; four variants mirror the untextured set.
    pub(crate) mesh_pipeline_textured: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_textured_mirrored: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_textured_transparent: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_textured_mirrored_transparent: Option<wgpu::RenderPipeline>,
    /// Textured-quad pipeline for raster images (group 2 = texture + sampler).
    pub(crate) image_pipeline: Option<wgpu::RenderPipeline>,
    /// PBR mesh pipelines (ADR-0039 D6): the mesh state plus UV0 + tangent slots
    /// and group 3 = five channel textures + sampler. Three vertex layouts
    /// (`vs_main` UV0+tangent, `vs_uv` UV0 only, `vs_flat` position/normal/colour),
    /// four mirror/depth variants each, mirroring the untextured set.
    pub(crate) mesh_pipeline_pbr: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_mirrored: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_transparent: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_mirrored_transparent: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_uv: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_uv_mirrored: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_uv_transparent: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_uv_mirrored_transparent: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_flat: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_flat_mirrored: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_flat_transparent: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pipeline_pbr_flat_mirrored_transparent: Option<wgpu::RenderPipeline>,
    /// Bind-group layout of the PBR channel set: five `texture_2d<f32>` views and
    /// one filtering sampler (group 3 of `mesh_pbr`).
    pub(crate) pbr_texture_layout: Option<wgpu::BindGroupLayout>,
    /// The exact multiplicative-identity 1x1 textures bound for an absent PBR
    /// channel (white base/metallic-roughness/occlusion, black emissive, flat
    /// normal). Created once; documented as "channel disabled", not data.
    pub(crate) pbr_identities: Option<PbrIdentities>,
    /// All-identity bind group: what a PBR batch draws with before (or instead of)
    /// a resolvable channel set. Every channel is then disabled, never fake.
    pub(crate) pbr_identity_bind_group: Option<wgpu::BindGroup>,
    /// Linear (non-sRGB) GPU textures for the metallic-roughness / normal /
    /// occlusion maps. Separate from [`Self::mesh_textures`] because those maps
    /// are data, not colour: sRGB-decoding them would corrupt a normal map.
    pub(crate) pbr_data_textures: HashMap<ResourceKey, GpuTexture>,
    /// One bind group per distinct five-key channel set referenced by a resident
    /// PBR batch, rebuilt by [`Renderer::upload_mesh_textures`]. A missing key is
    /// substituted with its identity texture (channel disabled) and reported.
    pub(crate) pbr_bind_groups: std::collections::BTreeMap<PbrTextureSet, wgpu::BindGroup>,
    /// Monotonic count of PBR batches whose tangent frame could not be generated
    /// (degenerate UVs): the normal-map channel was disabled rather than inventing
    /// a tangent. Exposed as `render.pbr.tangent_unavailable` evidence.
    pub(crate) pbr_tangent_unavailable: std::sync::atomic::AtomicU64,
    /// Wipeout mask pipeline: triangle list, `depth_compare = Always`, no depth
    /// write, fragment output = the clear colour (ADR 0022 C1). Drawn in the
    /// frame's final pass.
    pub(crate) mask_pipeline: Option<wgpu::RenderPipeline>,
    /// Boundary-frame pipeline (`WIPEOUTFRAME`): the shared AA line shader and
    /// quad vertex layout with the mask pass's `depth_compare: Always` and no
    /// depth write, so frames paint after the fills.
    pub(crate) mask_frame_pipeline: Option<wgpu::RenderPipeline>,
    /// Bind-group layout for group 2 of the image pipeline.
    pub(crate) image_texture_layout: Option<wgpu::BindGroupLayout>,
    /// Shared linear, clamp-to-edge sampler for every uploaded image.
    pub(crate) image_sampler: Option<wgpu::Sampler>,
    /// Dedicated sampler for **mesh material** channels (textured and PBR
    /// meshes): trilinear mip filtering plus 16× anisotropy, which the
    /// CPU-generated mip chain needs. Deliberately separate from
    /// `image_sampler`, whose `Nearest` mip filter and single-level
    /// textures keep CAD raster image quads rendering exactly as before.
    pub(crate) mesh_sampler: Option<wgpu::Sampler>,
    /// Single-sample geometry pipelines for the overlay pass. `None` while MSAA
    /// is off (the base set is already 1×) or before initialization.
    pub(crate) ui_geometry: Option<GeometryPipelines>,
    /// Group-0 layout/uniform/bind group of the pulled pipelines: the three
    /// origin-independent transform columns shared by every chunk.
    pub(crate) pulled_camera_layout: Option<wgpu::BindGroupLayout>,
    pub(crate) pulled_camera_buffer: Option<wgpu::Buffer>,
    pub(crate) pulled_camera_bind_group: Option<wgpu::BindGroup>,
    /// Group-2 storage layouts of the pulled pipelines.
    pub(crate) pulled_line_storage_layout: Option<wgpu::BindGroupLayout>,
    pub(crate) pulled_mesh_storage_layout: Option<wgpu::BindGroupLayout>,
    /// The accelerated pipelines (only created on the accelerated tier).
    pub(crate) line_pulled_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pulled_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) mesh_pulled_mirrored_pipeline: Option<wgpu::RenderPipeline>,
    /// Id-pass pipelines. One per vertex layout/primitive state the color pass
    /// uses (the id pass must rasterize the same fragments).
    pub(crate) pick_line_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) pick_line_instanced_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) pick_arc_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) pick_mesh_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) pick_mesh_pipeline_mirrored: Option<wgpu::RenderPipeline>,
    pub(crate) pick_mesh_merged_pipeline: Option<wgpu::RenderPipeline>,
    pub(crate) pick_mesh_merged_pipeline_mirrored: Option<wgpu::RenderPipeline>,
    pub(crate) pick_image_pipeline: Option<wgpu::RenderPipeline>,
    /// Group-1 layout of the selection-flags table (`texture_2d<u32>` + control
    /// uniform), shared by every color pipeline.
    pub(crate) flags_layout: Option<wgpu::BindGroupLayout>,
    /// Group 2 of every mesh pipeline: the cast-shadow uniform (per-object
    /// dynamic offset), the light-space depth map and a comparison sampler.
    /// Created once per device; the map itself is lazy (see `shadow.rs`).
    pub(crate) shadow_layout: Option<wgpu::BindGroupLayout>,
    /// Depth-pass-only layout: the same shadow uniform without the map/sampler
    /// bindings. The depth pass must not bind the map it is rendering into (a
    /// resource usage conflict), so its pipeline uses this layout at group 0.
    pub(crate) shadow_depth_layout: Option<wgpu::BindGroupLayout>,
    pub(crate) shadow_depth_bind_group: Option<wgpu::BindGroup>,
    pub(crate) shadow_sampler: Option<wgpu::Sampler>,
    /// 1×1 `Depth32Float` bound while cast shadows are off (and for the overlay
    /// pass). `params.z == 0` means the shaders never sample it.
    pub(crate) shadow_dummy_texture: Option<wgpu::Texture>,
    pub(crate) shadow_dummy_view: Option<wgpu::TextureView>,
    pub(crate) shadow_uniform: Option<wgpu::Buffer>,
    pub(crate) shadow_disabled_bind_group: Option<wgpu::BindGroup>,
    pub(crate) shadow_map: Option<wgpu::Texture>,
    pub(crate) shadow_map_view: Option<wgpu::TextureView>,
    pub(crate) shadow_map_bind_group: Option<wgpu::BindGroup>,
    /// Aligned bytes per per-object shadow uniform slot.
    pub(crate) shadow_slot_size: u32,
    /// Slot capacity of [`Self::shadow_uniform`].
    pub(crate) shadow_capacity: usize,
    /// Depth-only pipelines for the per-batch position layout and the merged
    /// interleaved layout. Both use group 0 = [`Self::shadow_layout`].
    pub(crate) shadow_pipeline_batch: Option<wgpu::RenderPipeline>,
    pub(crate) shadow_pipeline_merged: Option<wgpu::RenderPipeline>,
    // Held only for their `Drop` impls, which release the ledger charges.
    #[allow(dead_code)]
    pub(crate) shadow_dummy_charge: Option<GpuCharge>,
    #[allow(dead_code)]
    pub(crate) shadow_uniform_charge: Option<GpuCharge>,
    #[allow(dead_code)]
    pub(crate) shadow_map_charge: Option<GpuCharge>,
}
