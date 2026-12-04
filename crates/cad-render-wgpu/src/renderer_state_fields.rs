use super::*;

/// Render/pick/id targets, their attachments, sizes and byte charges.
pub(crate) struct FrameTargets {
    pub(crate) target: Option<wgpu::Texture>,
    pub(crate) target_view: Option<wgpu::TextureView>,
    pub(crate) depth_view: Option<wgpu::TextureView>,
    /// The **base** scene target: the persistent drawing itself (entities,
    /// raster images, wipeout masks). The reference grid/axes are overlay
    /// batches (`base_end..`), not part of this target. It is never cleared by
    /// a transient overlay update; only a base/flag cycle touches it.
    ///
    /// The presented frame is the overlay target below, composited as
    /// `copy(base) + overlay` on every render.
    pub(crate) overlay_target: Option<wgpu::Texture>,
    pub(crate) overlay_view: Option<wgpu::TextureView>,
    pub(crate) overlay_depth: Option<wgpu::Texture>,
    pub(crate) overlay_depth_view: Option<wgpu::TextureView>,
    pub(crate) target_size: (u32, u32),
    /// The sample count the current offscreen targets and base pipelines were
    /// built with. `0` means no target has been allocated yet.
    pub(crate) target_samples: u32,
    pub(crate) target_format: wgpu::TextureFormat,
    /// Effective MSAA sample count for the persistent base pass (`1` = off).
    /// The overlay pass and wipeout masks always stay at 1×.
    pub(crate) msaa_samples: u32,
    /// The host's requested sample count (`1`, `2` or `4`), applied through
    /// [`RenderTarget::samples`](crate::RenderTarget::samples).
    pub(crate) requested_msaa_samples: u32,
    /// Sample counts the attached adapter really supports. Empty means "the
    /// WebGPU guarantee": `1` and `4`.
    pub(crate) supported_msaa_samples: Vec<u32>,
    /// Stable diagnostic when the requested count had to be clamped.
    pub(crate) msaa_diagnostic: Option<String>,
    /// Last diagnostic already logged, so the clamp is reported once per change.
    pub(crate) last_msaa_diagnostic: Option<String>,
    /// Active id-target format (see [`IdTargetFormat`]).
    pub(crate) id_format: IdTargetFormat,
    /// Test hook: forces a format regardless of the adapter probe.
    pub(crate) id_format_override: Option<IdTargetFormat>,
    /// Offscreen id target: same size as the color target, own depth buffer, so
    /// a pick never disturbs the color pass's attachments.
    pub(crate) pick_target: Option<wgpu::Texture>,
    pub(crate) pick_view: Option<wgpu::TextureView>,
    pub(crate) pick_depth_view: Option<wgpu::TextureView>,
    pub(crate) pick_size: (u32, u32),
    pub(crate) flags_texture: Option<wgpu::Texture>,
    pub(crate) flags_view: Option<wgpu::TextureView>,
    pub(crate) flags_bind_group: Option<wgpu::BindGroup>,
    /// 16-byte control uniform: `enabled` + the texture row width.
    pub(crate) flags_ctl_buffer: Option<wgpu::Buffer>,
    /// Texels per row of the flags texture (see `FlagsCtl::width`).
    pub(crate) flags_width: u32,
    /// Charges for device resources no resident cluster owns. `None` means "not
    /// resident" (or "never created"), and dropping the `Some` value releases the
    /// bytes — see [`Renderer::clear_standalone_charges`].
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) unit_quad_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) target_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) depth_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) overlay_target_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) overlay_depth_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) pick_target_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) pick_depth_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) flags_texture_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) flags_ctl_charge: Option<GpuCharge>,
    // Held only for its `Drop` impl, which releases the ledger charge.
    #[allow(dead_code)]
    pub(crate) pulled_camera_charge: Option<GpuCharge>,
}

/// Resident scene batches, streams, chunks and derived caches.
pub(crate) struct SceneState {
    pub(crate) batches: Vec<GpuBatch>,
    /// Number of resident **base** batches: base indices are `[0, base_end)`,
    /// the transient overlay is `[base_end, batch_count)`. Set by
    /// [`Renderer::commit_upload_with_base`]; a suffix-only commit never changes
    /// it, so the base walk survives an overlay update.
    pub(crate) base_end: usize,
    /// Device-resident instanced line streams. Uploaded once per scene change;
    /// never rewritten on pan/zoom. Garbage-collected (and re-based) on commit.
    pub(crate) instance_streams: Vec<InstanceStream>,
    /// Device-resident SDF conic streams. Uploaded once per scene change; never
    /// rewritten on pan/zoom. Garbage-collected on commit. Universal-tier only.
    pub(crate) arc_streams: Vec<ArcStream>,
    /// Device-resident merged mesh chunks. Uploaded once per scene change; never
    /// rewritten on pan/zoom. Garbage-collected (and re-based) on commit.
    pub(crate) mesh_chunks: Vec<GpuMeshChunk>,
    /// Whether eligible opaque line batches are converted to instanced streams.
    /// Defaults to `true`; disabling forces the legacy per-batch path so the two
    /// can be compared.
    pub(crate) line_instancing: bool,
    /// Whether eligible opaque mesh batches are flat-merged into chunks and their
    /// edge overlays instanced. Defaults to `true`; disabling forces the legacy
    /// per-batch mesh path so the two can be compared.
    pub(crate) mesh_merging: bool,
    /// Upper bound on instances per instanced stream buffer (default
    /// [`plan::MAX_INSTANCES_PER_STREAM`]). A batch with more segments is split
    /// across several streams. Injectable so the split path is testable without
    /// allocating a million-segment batch.
    pub(crate) max_instances_per_stream: usize,
    /// Upper bound on vertices per merged mesh chunk (default
    /// [`plan::MAX_VERTICES_PER_MESH_STREAM`]). A batch with more vertices is
    /// split across several chunks. Injectable for the same reason.
    pub(crate) max_vertices_per_mesh_stream: usize,
    /// Live draw tier (see [`RenderTier`]), chosen once per device in
    /// `initialize_with_device`.
    pub(crate) render_tier: RenderTier,
    /// Test hook: force storage-buffer support on/off for the tier decision.
    pub(crate) storage_support_override: Option<bool>,
    /// User opt-out from the accelerated GPU-storage copy (universal tier).
    pub(crate) gpu_storage_disabled: bool,
    /// Accelerated whole-scene line storage; `None` on the universal tier or
    /// when no instanced lines are resident.
    pub(crate) pulled_lines: Option<PulledLines>,
    /// Accelerated whole-scene merged-mesh storage.
    pub(crate) pulled_mesh: Option<PulledMesh>,
    /// Test hook: override the storage-buffer binding limit `rebuild_pulled`
    /// sizes its segments against, so the reduced-limit regime (oversize stream,
    /// clean downgrade) is exercisable without a low-limit device. `None` uses
    /// the device's real limit.
    pub(crate) pulled_binding_limit_override: Option<u64>,
    /// Test hook: override the maximum instances per accelerated line storage
    /// segment, so the multi-segment path is exercisable on a small scene.
    /// `None` uses the binding-derived capacity.
    pub(crate) pulled_line_segment_elems_override: Option<usize>,
    /// Test hook: override the memory budget the pre-flight pulled capacity gate
    /// compares its requirement against. `None` derives the budget from the
    /// device limits (see [`Renderer::pulled_budget_bytes`]).
    pub(crate) pulled_memory_budget_override: Option<u64>,
    /// Test hook (test builds only): when set, the pulled rebuild treats the
    /// allocation error scope as if it had captured this out-of-memory message,
    /// so the capture → discard → universal-fallback path is exercisable without
    /// provoking a real driver OOM (which no portable test can do
    /// deterministically).
    #[cfg(test)]
    pub(crate) pulled_oom_injection: Option<&'static str>,
    /// Observable state of the accelerated pulled organisation (see
    /// [`PulledState`]), updated by every `rebuild_pulled`.
    pub(crate) pulled_state: PulledState,
    /// Whether the universal per-stream line fallback is currently resident and
    /// valid (built by [`Renderer::build_line_fallback`]).
    pub(crate) line_fallback_built: bool,
    /// Test hook: override the anti-aliased line SDF ramp width (world units per
    /// pixel) for the line class only. `None` uses the projection's real value.
    /// Used by the visual-acceptance test to render the **pre-unification**
    /// hard-aliased line look (a sub-pixel ramp) as a genuine GPU "before".
    pub(crate) line_ramp_override: Option<f32>,
    /// Test hook: disable chunk-level view culling for the frame so a test can
    /// render the *unculled* reference and compare it to the culled frame. The
    /// product always culls (`false`).
    pub(crate) cull_disabled: bool,
    /// Resident image quads uploaded by [`Renderer::upload_images`].
    pub(crate) images: Vec<GpuImage>,
    /// Resident WIPEOUT masks uploaded by [`Renderer::upload_masks`]. Painted by
    /// the frame's final pass, in this order (insertion = scene build order).
    pub(crate) masks: Vec<GpuMask>,
    /// Mask boundaries of the last [`Renderer::upload_masks`] call that could not
    /// be tessellated, with the named reason. Never silent: a non-empty list means
    /// a mask was not drawn.
    pub(crate) mask_skips: Vec<String>,
    /// One GPU texture per resolved [`ResourceKey`], shared by every resident
    /// image quad that references it. Bounded to the keys of the current image
    /// set (unreferenced entries are pruned on upload).
    pub(crate) image_textures: HashMap<ResourceKey, GpuTexture>,
    /// One GPU texture per resolved mesh base-colour key, filled by
    /// [`Renderer::upload_mesh_textures`]. Separate from `image_textures`: the set
    /// follows geometry batches, and these textures own no pick key. Pruned to the
    /// last upload's keys, so an unreferenced texture is released.
    pub(crate) mesh_textures: HashMap<ResourceKey, GpuTexture>,
    /// Texture keys a textured batch wanted at draw time but could not resolve
    /// (decode/upload failure, or no upload yet); those batches drew untextured.
    /// Rebuilt every frame, sorted and deduplicated, so the drop is observable.
    pub(crate) mesh_texture_fallbacks: Vec<ResourceKey>,
    /// Texture-residency bookkeeping and the public `RenderResidencyStats`
    /// snapshot (ADR-0114 P0/P1).
    pub(crate) residency: crate::texture_residency::ResidencyState,
    /// Compressed source bytes for on-demand decode (ADR-0114 P1b). `None` keeps
    /// the historical cache-only path.
    pub(crate) texture_sources: Option<TextureSourceMap>,
    /// Renderer-owned transient cursor (ADR 0028): a per-frame crosshair/pickbox
    /// that is **not** scene content. Never in `batches`/`draw_plan`/`BatchFacts`,
    /// never pick-keyed, never drawn by the id/pick pass. Kept across device loss
    /// (CPU input survives; only the GPU buffer is recreated).
    pub(crate) cursor_transient: Option<cad_scene::TransientCursor>,
    /// Fixed-size `VERTEX | COPY_DST` instance buffer for the transient cursor
    /// (`MAX_TRANSIENT_CURSOR_SEGMENTS` × `LINE_INSTANCE_STRIDE` bytes). Created
    /// lazily, reused across moves (stable handle), dropped on device
    /// loss/rebuild/init.
    pub(crate) cursor_transient_buffer: Option<wgpu::Buffer>,
    /// Set by [`Renderer::set_cursor_transient`] or a buffer reset; the buffer is
    /// (re)written only while this is set.
    pub(crate) cursor_transient_dirty: bool,
    /// Packed [`LineInstance`] bytes of the current transient cursor (≤ 336 B),
    /// retained so a recreated buffer can be re-uploaded without new CPU input.
    pub(crate) cursor_transient_packed: Vec<u8>,
    /// Cached "lineweight carried but not drawn" report over `batches`.
    ///
    /// Rebuilt only when the batch set changes (`commit_upload`/`clear_batches`/
    /// device loss), never per frame: the frame path clones it instead of
    /// scanning every batch.
    pub(crate) lineweight_not_drawn: Vec<LineweightNotDrawn>,
    /// Retained pulled-buffer prefix checkpoint (accelerated tier; see
    /// [`PulledPrefixCheckpoint`]).
    pub(crate) pulled_prefix_checkpoint: Option<PulledPrefixCheckpoint>,
    /// Pulled-cache epoch: bumped on every invalidation so an admission can
    /// reject a checkpoint built before the invalidation.
    /// Set when a device-generation change invalidates a pulled prefix.
    pub(crate) pulled_cache_epoch: u64,
    pub(crate) progressive: bool,
    /// Display LOD: hide text-glyph geometry while the camera is moving.
    pub(crate) navigation_lod: bool,
    pub(crate) progressive_frame: Option<ProgressiveFrame>,
    /// Set by a flag-row/tint update that restarts the progressive walk at
    /// cursor 0 without invalidating the retained colour target: the restart
    /// loads colour (clears only depth) so already-drawn pages never vanish.
    /// Consumed by the cycle-start frame that acts on it.
    pub(crate) preserve_color_on_restart: bool,
    /// Camera-independent draw-order partition over the **base** batches
    /// `[0, base_end)`. Rebuilt lazily when the base batch set changes
    /// (upload base change/clear/device-loss) and, per frame, only its transparent
    /// slice is re-sorted for the camera. A suffix-only commit (the transient
    /// overlay changed, the base prefix did not) keeps it. `None` means "stale,
    /// rebuild from the base prefix".
    pub(crate) draw_plan: Option<DrawOrderCache>,
    /// Batch-set facts for the segmented page planner (per-class chunk→batch
    /// lists, the always-active set) plus the once-per-batch-set class flags.
    /// Built over the **base** batches `[0, base_end)` only, in the **same** block
    /// that rebuilds `draw_plan`, so it shares that single invalidation
    /// (`draw_plan = None`) and is never a second truth. Overlay batches are
    /// run-free (enforced at commit), so they contribute no facts; consumers that
    /// can see an absolute overlay index use a safe lookup.
    pub(crate) batch_facts: plan::BatchFacts,
    /// This frame's set of batches that participate in the encode pass (own no
    /// runs, or own a run that survives the cull). Rebuilt per frame from
    /// `batch_facts` and the frame cull; used to skip provably-non-emitting
    /// accepted entries in the uniform and encode loops.
    pub(crate) encode_emit_mask: plan::EncodeEmitMask,
}

/// Per-frame uniform arena and its slot maps.
pub(crate) struct UniformState {
    /// Shared per-frame uniform arena (one slot per accepted batch/image).
    pub(crate) uniforms: UniformArena,
    /// Per-batch uniform slot assigned this frame, in accepted order.
    /// `u32::MAX` marks a batch not drawn this frame; only drawn indices are
    /// read. Reused across frames to avoid a per-frame allocation.
    pub(crate) frame_slots: Vec<u32>,
    /// Per-image uniform slot assigned this frame (images share the geometry
    /// arena and draw only on the cleared page).
    pub(crate) image_slots: Vec<u32>,
    /// Scratch buffers for this frame's opaque/transparent accepted indices.
    /// Taken by `render_with_projection` and returned before it finishes, so the
    /// per-frame `to_vec`/`collect` allocations are avoided across frames.
    pub(crate) scratch_opaque: Vec<usize>,
    pub(crate) scratch_transparent: Vec<usize>,
}

/// Pacing, pick keys, frame bookkeeping and diagnostic counters.
pub(crate) struct RuntimeState {
    /// Adaptive page-budget controller state (see [`pacing`]). Reset on a
    /// **base-changing** scene mutation (`keep_prefix == 0`), `clear_batches` and
    /// a device-generation change; **never** on camera motion or a suffix-only
    /// overlay commit (cost knowledge is scene-specific, not view-specific, and a
    /// suffix commit does not change the base draw-cost profile).
    pub(crate) pacing: pacing::PacingState,
    /// Set when a scene mutation reset the controller; the next observed frame
    /// seeds the EWMA instead of adapting ([`pacing::Sample::restart`]).
    pub(crate) pacing_restart_pending: bool,
    /// Test hook: override the "a completion signal exists" decision used by
    /// [`Renderer::pacing_mode`]. `None` derives it from the target: the wasm
    /// non-blocking poll path has no completion signal, native does.
    pub(crate) pacing_signal_override: Option<bool>,
    /// Monotonic count of instanced stream buffers uploaded since init. A pan or
    /// zoom must never increase it (asserted by the zero-reupload test).
    pub(crate) instance_stream_uploads: u64,
    /// Monotonic count of SDF conic stream buffers uploaded since init. A pan or
    /// zoom must never increase it (asserted by the zero-reupload test).
    pub(crate) arc_stream_uploads: u64,
    /// Monotonic count of degenerate conics skipped at pack (a defensive guard
    /// the provider already excludes). Counted, never silent (iron rule #2).
    pub(crate) arc_degenerate_skips: u64,
    /// Monotonic count of trailing unpaired vertices dropped from odd-length
    /// `Lines`/`MeshEdges` batches. Counted, never silent (iron rule #2).
    pub(crate) line_odd_vertex_skips: u64,
    /// Monotonic count of merged mesh chunk buffers uploaded since init. A pan or
    /// zoom must never increase it (asserted by the zero-reupload test).
    pub(crate) mesh_chunk_uploads: u64,
    pub(crate) device_generation: u64,
    pub(crate) texture_revision: u64,
    pub(crate) uploaded_bytes: u64,
    /// Wall-clock ms of the last `upload`, or `None` before the first upload.
    /// Real measured upload time for `LoadTimings::upload_ms`.
    pub(crate) last_upload_ms: Option<f64>,
    /// Microsecond substage timings of the last `commit_upload` (diagnostics only).
    pub(crate) last_commit_timing: Option<CommitTiming>,
    /// Diagnostics: suffix commits that reused the retained pulled base.
    pub(crate) pulled_prefix_reuses: u64,
    /// Diagnostics: full pulled rebuilds that (re)established a checkpoint.
    pub(crate) pulled_prefix_rebuilds: u64,
    /// Diagnostics: run-free suffix commits that **skipped** the pulled rebuild
    /// entirely (the retained pulled buffers/segments/chunk table/bind groups are
    /// still valid because nothing was appended, renumbered or removed).
    pub(crate) pulled_suffix_skips: u64,
    /// Diagnostics: commits that skipped the stream/mesh/arc GC scan because the
    /// commit was a run-free suffix (nothing became unreferenced and no run index
    /// could be renumbered).
    pub(crate) gc_skipped_commits: u64,
    /// Diagnostics: rebuilds of the base-only draw-order cache / batch facts in
    /// the frame path. A suffix-only commit keeps them; a base change rebuilds
    /// exactly once on the next render.
    pub(crate) draw_plan_rebuilds: u64,
    /// Diagnostics: successful in-place resident-batch overwrites (a
    /// transform-only entity update that rewrote its existing GPU buffers).
    pub(crate) batch_overwrites: u64,
    pub(crate) draw_calls: u64,
    /// Diagnostics: camera/attachment-only restarts that reused the retained
    /// base `ordered`/page index because no transparent batch needed re-sorting.
    pub(crate) progressive_order_reuses: u64,
    /// Diagnostics: restarts that rebuilt the base `ordered`/page index.
    pub(crate) progressive_order_rebuilds: u64,
    /// Set once a device-loss is observed, until the host rebuilds.
    pub(crate) device_lost: bool,
    /// Detail string carried by the last device-loss observation.
    pub(crate) last_device_lost: Option<String>,
    /// Bounded wait applied to a submitted frame before classification.
    ///
    /// Defaults to 1 s, which suits interactive native hosts. A software
    /// adapter (Mesa lavapipe) can legitimately spend longer than that on a
    /// large frame, so a headless caller raises it explicitly instead of the
    /// renderer misreporting a slow CPU frame as a device loss.
    pub(crate) poll_timeout: std::time::Duration,
    /// Monotonic allocator for renderer pick keys within the current device
    /// generation (see [`PickTable`]). Reset when the resident batch list is
    /// emptied, so a full re-upload starts again from key 1.
    pub(crate) pick_key_counter: std::sync::atomic::AtomicU32,
    /// CPU-side key → identity table for the resident batches. Rebuilt on every
    /// commit/clear; read by `pick_at`.
    pub(crate) pick_table: PickTable,
    /// Diagnostic: cumulative **full** pick-table rebuilds (never a behaviour).
    /// An append/suffix commit that keeps the resident prefix must not bump this
    /// (see [`Renderer::pick_table_full_rebuilds`]).
    pub(crate) pick_table_full_rebuilds: u64,
    /// Diagnostic: cumulative incremental pick-table suffix replacements.
    pub(crate) pick_table_incremental_extends: u64,
    /// The projection of the most recent color frame. `pick_at` reuses it so the
    /// id pass draws the same view the user is looking at.
    pub(crate) last_projection: Option<FrameProjection>,
    /// Camera-only world→clip matrix of the most recent color frame (the
    /// transform image vertices use; they are already in world space).
    pub(crate) last_camera_matrix: [f32; 16],
    /// Camera position of the most recent color frame (transparent ordering).
    pub(crate) last_camera_position: Option<[f32; 3]>,
    /// Light vector (`rgb` = unit toward the light, world space) of the most
    /// recent color frame, so the id pass writes the same uniform layout. `a` is
    /// the frame's light-background ink flag (the pick shaders ignore it).
    pub(crate) last_light: [f32; 4],
    /// SketchUp "Shadows" sun: a unit vector toward the document's sun, or
    /// `None` for the camera-relative key light. Uniform data only (it replaces
    /// the frame's `light` vector).
    pub(crate) sun: Option<[f32; 3]>,
    /// The document's **cast**-shadow flag for the next frames. Read by the
    /// shadow planner, never by a scene-identity path. `false` by default, so
    /// every existing rendered pixel and test is unchanged.
    pub(crate) cast_shadows: bool,
    /// The frame's fog, or `None` (the default): distance fog toward `color`
    /// between `start` and `end` model units from the camera. Uniform data only.
    pub(crate) fog: Option<FrameFog>,
    /// Procedural image-based lighting (ADR-0044) for the PBR channel.
    ///
    /// Per-frame uniform data only (`Camera.pbr_eye.w`): it never selects a
    /// pipeline or changes a vertex layout, so toggling it is a plain field write
    /// and the next encoded frame carries the new value.
    pub(crate) ibl_enabled: bool,
    /// Whether the shaders apply the flags tint. Off by default so the existing
    /// highlight-overlay batches keep working unchanged.
    pub(crate) flags_enabled: bool,
    /// CPU mirror of the flags table, indexed by pick key.
    pub(crate) flags_bits: Vec<u32>,
    /// Set when the GPU table must be re-uploaded from the CPU mirror (table
    /// recreation or a scene reset) so a retired key's bits cannot linger.
    pub(crate) flags_table_dirty: bool,
    /// Bytes uploaded by flags updates since init. A flags update must never
    /// grow this and the static stream counters together.
    pub(crate) flags_upload_bytes: u64,
    /// Number of flags updates that reached the GPU.
    pub(crate) flags_upload_count: u64,
    /// Keys whose bits were last written by [`Renderer::set_entity_flags`].
    ///
    /// Used to diff an entity-flag update so a selection change only uploads the
    /// rows whose bits actually changed (and clears the rows that fell out of the
    /// selection). `set_pick_key_flags` does not touch this set, so a manual
    /// per-key write is never clobbered by a later entity-flag diff unless the
    /// same key is in the entity set.
    pub(crate) entity_flag_keys: std::collections::BTreeSet<u32>,
    /// The last entity-flag request, retained so a pick-table rebuild (a base
    /// change or an image re-upload renumbers keys) re-resolves the flags against
    /// the new keys instead of leaving them on retired ones. Cleared by a scene
    /// reset (`reset_pick_keys`).
    pub(crate) entity_flags_request: Vec<(SelectionRef, u32)>,
}
