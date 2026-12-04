use super::*;

/// The union of the draw-time texture fallbacks of two encoded passes, sorted
/// and deduplicated so a diagnostic listing is deterministic.
///
/// A key appears here when a textured batch referenced it but the resident
/// `mesh_textures` set had no entry (decode/upload failure, or no upload yet):
/// that batch was drawn through the untextured pipeline, never with a
/// placeholder texture.
pub(crate) fn merged_texture_fallbacks(
    first: &[ResourceKey],
    second: &[ResourceKey],
) -> Vec<ResourceKey> {
    let mut keys: Vec<ResourceKey> = first.iter().chain(second.iter()).cloned().collect();
    keys.sort();
    keys.dedup();
    keys
}

/// The encoder plus every counter the encode pass accumulated. Returned to
/// [`Renderer::render_with_projection`] so the submit/classification tail can
/// finish the frame.
pub(crate) struct EncodeOutcome {
    pub(crate) encoder: wgpu::CommandEncoder,
    pub(crate) encode_state: EncodeState,
    pub(crate) instanced_draws: u64,
    pub(crate) instanced_batches: usize,
    pub(crate) mesh_draws: u64,
    pub(crate) merged_mesh_batches: usize,
    pub(crate) arc_draws: u64,
    pub(crate) arc_batches: usize,
    pub(crate) converted_batches: usize,
    /// Renderer-owned transient cursor draws issued by this encode (0 or 1).
    pub(crate) transient_draws: u64,
    /// Texture keys a **textured batch** referenced but the resident texture set
    /// could not resolve; those batches were drawn untextured (never with a
    /// placeholder texture). Deduplicated and sorted.
    pub(crate) mesh_texture_fallbacks: Vec<ResourceKey>,
    pub(crate) encode_ms: f64,
}

/// Per-class draw counters accumulated while encoding one pass.
#[derive(Default)]
pub(super) struct DrawCounters {
    pub(super) instanced_draws: u64,
    pub(super) instanced_batches: usize,
    pub(super) mesh_draws: u64,
    pub(super) merged_mesh_batches: usize,
    pub(super) arc_draws: u64,
    pub(super) arc_batches: usize,
    pub(super) converted_batches: usize,
    pub(super) transient_draws: u64,
    pub(super) mesh_texture_fallbacks: Vec<ResourceKey>,
}

impl Renderer {
    /// The `mesh_textured` pipeline for a batch's mirror/alpha class.
    ///
    /// `None` only before device initialisation (or after a device loss), where
    /// no batch can be drawn anyway; a `None` at a draw site is treated like an
    /// unresolved texture: the batch falls back to the untextured pipeline and the
    /// key is surfaced, never drawn with a wrong pipeline.
    fn textured_mesh_pipeline(
        &self,
        mirrored: bool,
        transparent: bool,
    ) -> Option<&wgpu::RenderPipeline> {
        match (mirrored, transparent) {
            (false, false) => self.pipelines.mesh_pipeline_textured.as_ref(),
            (true, false) => self.pipelines.mesh_pipeline_textured_mirrored.as_ref(),
            (false, true) => self.pipelines.mesh_pipeline_textured_transparent.as_ref(),
            (true, true) => self
                .pipelines
                .mesh_pipeline_textured_mirrored_transparent
                .as_ref(),
        }
    }

    /// Draw one per-batch (non-converted) resident batch.
    ///
    /// Untextured batches take exactly the legacy [`draw_batch`] path — same
    /// pipelines, same vertex buffers, same draw call. A batch with a texture key
    /// goes through [`draw_batch_textured`] with its resident texture bound at
    /// group 2; when that key is not resident (a failed decode/upload, or an
    /// upload that has not run yet) the batch is drawn through the untextured
    /// pipeline and the key is recorded in `fallbacks`, so the degradation is
    /// observable rather than a silent change of appearance.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_resident_batch(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        state: &mut EncodeState,
        index: usize,
        bind_group: &wgpu::BindGroup,
        uniform_offset: u32,
        line_pipeline: &wgpu::RenderPipeline,
        mesh_pipeline: &wgpu::RenderPipeline,
        transparent: bool,
        fallbacks: &mut Vec<ResourceKey>,
        shadow: (&wgpu::BindGroup, u32),
        cull: &ChunkCull,
    ) {
        let batch = &self.scene.batches[index];
        // A PBR batch takes the dedicated `mesh_pbr` channel on every tier: it is
        // never merged or pulled, so this is the only draw path it can reach.
        if batch.pbr.is_some() {
            if let Some((pipeline, pbr_bind_group, layout)) =
                self.pbr_draw_state(batch, transparent, fallbacks)
            {
                draw_batch_pbr(
                    pass,
                    state,
                    batch,
                    bind_group,
                    uniform_offset,
                    pbr_bind_group,
                    line_pipeline,
                    pipeline,
                    layout != PbrVertexLayout::Flat,
                    layout == PbrVertexLayout::Full,
                    shadow,
                );
                return;
            }
        }
        let textured = batch.texture.as_ref().and_then(|key| {
            let texture = self.scene.mesh_textures.get(key)?;
            let pipeline = self.textured_mesh_pipeline(batch.mirrored, transparent)?;
            Some((pipeline, &texture.bind_group))
        });
        if let Some((pipeline, texture_bind_group)) = textured {
            draw_batch_textured(
                pass,
                state,
                batch,
                bind_group,
                uniform_offset,
                texture_bind_group,
                line_pipeline,
                pipeline,
                shadow,
            );
            return;
        }
        if let Some(key) = &batch.texture {
            if !fallbacks.contains(key) {
                fallbacks.push(key.clone());
            }
        }
        draw_batch(
            pass,
            state,
            batch,
            bind_group,
            uniform_offset,
            line_pipeline,
            mesh_pipeline,
            Some(shadow),
            cull.lod_level(index),
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn encode_frame(
        &self,
        device: &wgpu::Device,
        view: &wgpu::TextureView,
        resolve_target: Option<&wgpu::TextureView>,
        depth_view: &wgpu::TextureView,
        clear_color: bool,
        clear_depth: bool,
        background: [f32; 4],
        use_pulled: bool,
        opaque: &[usize],
        transparent: &[usize],
        draw_images: &[usize],
        cull: &ChunkCull,
        stream_slots: &[u32],
        chunk_slots: &[u32],
        arc_slots: &[u32],
        mask_slots: &[(u32, Option<u32>)],
        masks_first: bool,
        transient: Option<(&wgpu::Buffer, u32, u32)>,
        line_pipeline: &wgpu::RenderPipeline,
        line_instanced_pipeline: &wgpu::RenderPipeline,
        arc_pipeline: &wgpu::RenderPipeline,
        mesh_pipeline: &wgpu::RenderPipeline,
        mesh_pipeline_mirrored: &wgpu::RenderPipeline,
        mesh_pipeline_transparent: &wgpu::RenderPipeline,
        mesh_pipeline_mirrored_transparent: &wgpu::RenderPipeline,
        mesh_pipeline_merged: &wgpu::RenderPipeline,
        mesh_pipeline_merged_mirrored: &wgpu::RenderPipeline,
        image_pipeline: &wgpu::RenderPipeline,
        unit_quad_buffer: &wgpu::Buffer,
        shadow: &super::ShadowFrame<'_>,
    ) -> EncodeOutcome {
        let mut encode_state = EncodeState::new();
        // The frame's clear colour, in the attachment's linear channel space. It
        // is the caller's (default [`crate::CAD_CLEAR_COLOR`]); this pass only
        // converts the plain channels once for `wgpu`.
        let clear_value = wgpu::Color {
            r: f64::from(background[0]),
            g: f64::from(background[1]),
            b: f64::from(background[2]),
            a: f64::from(background[3]),
        };
        let mut counters = DrawCounters::default();
        let encode_started = Instant::now();
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cad-encoder"),
        });
        // Measurement-only (ADR 0013 class 1): open the frame bracket on the
        // existing encoder (no extra submission). `gpu_time` is `None` on the
        // product configuration, so this is a no-op there.
        if let Some(gpu_time) = self.gpu.gpu_time.as_ref() {
            encoder.write_timestamp(&gpu_time.query_set, 0);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cad-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target,
                    ops: wgpu::Operations {
                        load: if clear_color {
                            wgpu::LoadOp::Clear(clear_value)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: if clear_depth {
                            wgpu::LoadOp::Clear(1.0)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            // Group 1 is the selection-flags table for every pipeline in this
            // crate (the image pipeline's sampled texture moved to group 2). It is
            // frame-constant, so it is bound once here, outside the per-draw
            // state dedup.
            if let Some(flags_bind_group) = self.targets.flags_bind_group.as_ref() {
                pass.set_bind_group(1, flags_bind_group, &[]);
            }

            // Wipeout masks paint before the overlay geometry when the MSAA base
            // pass moved them to the presented 1× target; at 1× they keep their
            // historical end-of-pass position. Either way masks ignore depth and
            // never write it (see `create_mask_pipelines`).
            if masks_first {
                self.encode_masks(&mut pass, &mut encode_state, mask_slots);
            }

            // Pass 1 — opaque, in ascending draw order. Depth writes are on.
            //
            // Two conversion paths collapse draws here:
            //
            // * instanced line runs — a maximal sequence of adjacent (in draw
            //   order) batches whose instance slices are contiguous in the same
            //   stream; instances are stored in original batch order, so merging
            //   adjacent slices reproduces the exact draw sequence;
            // * merged mesh runs — a maximal sequence of adjacent batches whose
            //   triangle ranges are contiguous in the same chunk; the chunk's
            //   vertices are concatenated in upload order and only *contiguous*
            //   ranges coalesce, so equal-depth ties are broken by in-order
            //   rasterization exactly as the sequential draws were.
            //
            // Frame-discipline invariant: opaque meshes and opaque lines both
            // write depth (`Less` for meshes, `LessEqual` for lines) and blend by
            // replace, so their *cross-class* draw order is not observable — a
            // line wins an equal-depth tie and the nearer fragment wins otherwise.
            // This is what lets a mesh merge across an intervening line batch.
            // Fenced by: `merged_meshes_match_legacy_pixels` (non-overlapping
            // grid), `merged_overlapping_ties_match_legacy_pixels` (mesh-mesh,
            // line-mesh and line-line fragments sharing pixels at equal depth,
            // plus a reversed-order non-vacuous control),
            // `merged_meshes_match_legacy_in_perspective` (Camera3d), and the
            // real-fixture `realscene_render_frame_perf` leg in `cad-cli-tools`
            // (a merged/instanced frame of an opened DWG on the real adapter —
            // non-blank and adapter-labelled, *not* a byte-identity comparison).
            //
            // A mesh run's start flushes the pending line run, so a mesh keeps its
            // interleaved position relative to the lines around it (matching the
            // legacy per-batch draw count in a mixed scene). A line batch does
            // **not** flush a *pending mesh* run while its pending line run can
            // still be extended; when a line run ends (a non-contiguous run
            // follows) the pending mesh run is flushed first, so
            // `mesh A + overlay A`, line, `mesh B` keeps the legacy
            // `A.tri, A.overlay, line, B.tri` order instead of drawing `A.tri`
            // after the line (fenced by
            // `merged_mesh_overlay_line_mesh_keeps_legacy_order`).
            //
            // On the accelerated tier the converted classes collapse to one draw
            // each (see `use_pulled` above); the legacy per-batch branch below
            // still runs for the residual unconverted opaque batches.
            if use_pulled {
                self.encode_pulled_opaque(
                    &mut pass,
                    &mut encode_state,
                    &mut counters,
                    opaque,
                    transient,
                    arc_slots,
                    unit_quad_buffer,
                    arc_pipeline,
                    line_pipeline,
                    mesh_pipeline,
                    mesh_pipeline_mirrored,
                    shadow,
                    cull,
                );
            } else {
                self.encode_universal_opaque(
                    &mut pass,
                    &mut encode_state,
                    &mut counters,
                    opaque,
                    transient,
                    cull,
                    stream_slots,
                    chunk_slots,
                    arc_slots,
                    unit_quad_buffer,
                    line_pipeline,
                    line_instanced_pipeline,
                    arc_pipeline,
                    mesh_pipeline,
                    mesh_pipeline_mirrored,
                    mesh_pipeline_merged,
                    mesh_pipeline_merged_mirrored,
                    shadow,
                );
            }
            // Pass 2 — transparent, back-to-front. Depth writes are off so each
            // blended layer composites over the already-resolved opaque pass.
            for &i in transparent {
                let (bind_group, offset) = self
                    .arena
                    .uniforms
                    .binding(self.arena.frame_slots[i] as usize);
                self.draw_resident_batch(
                    &mut pass,
                    &mut encode_state,
                    i,
                    bind_group,
                    offset,
                    line_pipeline,
                    if self.scene.batches[i].mirrored {
                        mesh_pipeline_mirrored_transparent
                    } else {
                        mesh_pipeline_transparent
                    },
                    true,
                    &mut counters.mesh_texture_fallbacks,
                    shadow.binding_for_batch(i),
                    cull,
                );
            }
            // Pass 3 — raster images, after opaque/transparent geometry. Full
            // draw-order interleaving with geometry batches is NOT implemented;
            // images are ordered among themselves by ascending draw_order.
            for &i in draw_images {
                let (bind_group, offset) = self
                    .arena
                    .uniforms
                    .binding(self.arena.image_slots[i] as usize);
                draw_image(
                    &mut pass,
                    &mut encode_state,
                    &self.scene.images[i],
                    bind_group,
                    offset,
                    image_pipeline,
                );
            }
            // Pass 4 — wipeout masks, the frame's final pass (ADR 0022 C1).
            //
            // This is why a mask needs its own pass rather than a background
            // coloured mesh: in the shared pass a filled quad drawn later at the
            // same world z is rejected by the depth test (meshes `Less` + write,
            // lines `LessEqual` + write). `depth_compare: Always` with no depth
            // write (pipeline state, see `create_mask_pipelines`) makes every
            // mask fragment land on top of everything already painted, and the
            // fragment colour is the renderer's clear colour.
            //
            // At 1× masks paint after images and after both geometry passes; on
            // the MSAA path they were moved to the 1× overlay pass (`masks_first`)
            // so their edges never blend with hidden geometry.
            if !masks_first {
                self.encode_masks(&mut pass, &mut encode_state, mask_slots);
            }
        }
        let encode_ms = encode_started.elapsed().as_secs_f64() * 1000.0;

        // Deterministic order for the surfaced fallback list.
        let mut mesh_texture_fallbacks = counters.mesh_texture_fallbacks;
        mesh_texture_fallbacks.sort();
        mesh_texture_fallbacks.dedup();

        EncodeOutcome {
            encoder,
            encode_state,
            instanced_draws: counters.instanced_draws,
            instanced_batches: counters.instanced_batches,
            mesh_draws: counters.mesh_draws,
            merged_mesh_batches: counters.merged_mesh_batches,
            arc_draws: counters.arc_draws,
            arc_batches: counters.arc_batches,
            converted_batches: counters.converted_batches,
            transient_draws: counters.transient_draws,
            mesh_texture_fallbacks,
            encode_ms,
        }
    }

    /// Draw the resident wipeout masks into the open pass.
    ///
    /// The mask pipelines are always 1×: masks hide geometry on the presented
    /// target, so resolving a mask fill with the hidden geometry would leak it
    /// through at the boundary (ADR 0022). Each fill draws first; a framed mask
    /// then draws its boundary, which must never be covered by the fill.
    fn encode_masks(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        encode_state: &mut EncodeState,
        mask_slots: &[(u32, Option<u32>)],
    ) {
        if self.scene.masks.is_empty() {
            return;
        }
        let Some(mask_pipeline) = self.pipelines.mask_pipeline.as_ref() else {
            return;
        };
        for (mask, &(fill_slot, frame_slot)) in self.scene.masks.iter().zip(mask_slots.iter()) {
            let (bind_group, offset) = self.arena.uniforms.binding(fill_slot as usize);
            encode_state.set_pipeline(pass, mask_pipeline);
            masks::draw_mask(pass, encode_state, mask, bind_group, offset);
            if let (Some(frame_slot), Some(frame_pipeline)) =
                (frame_slot, self.pipelines.mask_frame_pipeline.as_ref())
            {
                let (bind_group, offset) = self.arena.uniforms.binding(frame_slot as usize);
                encode_state.set_pipeline(pass, frame_pipeline);
                masks::draw_mask_frame(pass, encode_state, mask, bind_group, offset);
            }
        }
    }
}
