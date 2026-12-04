//! Frame preparation and planning phases of [`Renderer::render_with_projection`].
//!
//! The preparer commits the frame's view/light bookkeeping and grows the
//! frame-constant tables (target, cursor buffer, selection flags, inverted mask
//! ring). The planner then builds the draw-order cache and chooses this page's
//! accepted batch set. Both are pure phase boundaries: the caller resumes with
//! the same renderer state it would have had inline.

use super::overlay::OverlayPlan;
use super::*;

/// Everything the plan phase hands to the frame's uniform/encode phases.
pub(super) struct FramePlan {
    pub(super) progressive_restarts: u64,
    /// Accepted base opaque/transparent indices (taken from the renderer's
    /// scratch buffers; the caller returns them when the frame finishes).
    pub(super) opaque: Vec<usize>,
    pub(super) transparent: Vec<usize>,
    pub(super) cull: ChunkCull,
    pub(super) draw_images: Vec<usize>,
    pub(super) budget_plan: plan::GpuPlan,
    pub(super) invisible_batches: usize,
    pub(super) active_budget: FrameBudget,
    pub(super) pacing_mode: pacing::PacingMode,
    pub(super) paced_scale: f64,
    pub(super) pacing_cost_ema_ms: f64,
    pub(super) clear_color: bool,
    pub(super) clear_depth: bool,
    pub(super) use_pulled: bool,
    pub(super) overlay_plan: OverlayPlan,
    pub(super) plan_ms: f64,
    pub(super) lineweight_not_drawn: Vec<LineweightNotDrawn>,
    /// The frame's cast-shadow pass, or `None` when off/2D/no mesh.
    pub(super) shadow: Option<ShadowPlan>,
}

impl Renderer {
    /// Commit the frame's view/light bookkeeping and ensure the frame-constant
    /// tables exist. Returns the effective (sun/fog/background-flag) light.
    pub(super) fn prepare_render_frame(
        &mut self,
        projection: FrameProjection,
        camera_matrix: [f32; 16],
        camera_position: [f32; 3],
        light: [f32; 4],
        target: &RenderTarget,
    ) -> Result<[f32; 4], RenderError> {
        if self.state.device_lost {
            return Err(RenderError::DeviceLost(
                self.state
                    .last_device_lost
                    .clone()
                    .unwrap_or_else(|| "device lost; rebuild required".into()),
            ));
        }
        // SketchUp "Shadows": the document sun replaces the camera key light.
        // `light.a` = light-background ink flag; `rgb` stays the light direction.
        let light = self
            .state
            .sun
            .map_or(light, |sun| [sun[0], sun[1], sun[2], light[3]]);
        let light = light_with_background_flag(light, target.clear_color());
        // Remember the view this frame used: `pick_at` re-runs the same
        // projection for the id pass, so a pick always matches the frame the user
        // is looking at.
        self.state.last_projection = Some(projection);
        self.state.last_camera_matrix = camera_matrix;
        self.state.last_camera_position = Some(camera_position);
        // The id pass re-uses the frame's light (the pick shaders ignore it).
        self.state.last_light = light;
        self.ensure_target(target)?;
        // The renderer-owned transient cursor's fixed-size instance buffer: create
        // it lazily and write it only while dirty (a move) or after a recreation
        // (device loss/rebuild). It is never a scene batch, so this sits outside
        // the upload/commit/pacing/plan paths.
        self.sync_cursor_transient_buffer();
        // The selection-flags table must cover the live key space before the
        // shaders address it by key. It only ever grows, so this is a no-op on a
        // steady scene.
        {
            let device = self.gpu.device.as_ref().expect("device").clone();
            let queue = self.gpu.queue.as_ref().expect("queue").clone();
            let needed = self.state.pick_table.max_key() + 1;
            self.ensure_flags(&device, &queue, needed);
        }
        // Inverted WIPEOUT masks fill the complement of their boundary, which
        // needs a ring covering this frame's visible world rect (ADR 0022 C2).
        // The ring is built from the frame's own projection and cached until the
        // view leaves it, so a steady camera or a small pan never re-tessellates.
        self.ensure_inverted_mask_fill(masks::mask_view_coverage(
            projection,
            self.targets.target_size,
            camera_position,
        ));
        Ok(light)
    }

    /// Build the draw-order cache (when stale), restart the progressive walk,
    /// build the cull, reserve images, plan this page and decide the draw
    /// organisation.
    pub(super) fn plan_render_frame(
        &mut self,
        projection: FrameProjection,
        camera_matrix: [f32; 16],
        camera_position: [f32; 3],
        retain_progressive_page: bool,
        clear_color_value: [f32; 4],
    ) -> Result<FramePlan, RenderError> {
        // Phase timers below break `cpu_ms` down into plan / uniform / encode /
        // submit; `wait_ms` separately measures the blocking poll (excluded from
        // `cpu_ms`).
        let plan_started = Instant::now();
        // Times the frame-key mismatch reset the progressive cursor this frame.
        let mut progressive_restarts = 0u64;
        // The draw-order partition is camera-independent, so it survives camera
        // moves. It is built over the **base** prefix only (`[0, base_end)`): the
        // transient overlay is recomposited separately and never enters the base
        // plan. Rebuild it only when the base batch set changed (the mutation
        // paths that change the base set `draw_plan = None`); a suffix-only commit
        // keeps it.
        if self.scene.draw_plan.is_none() {
            let base_batches = &self.scene.batches[..self.scene.base_end];
            let entries = base_batches
                .iter()
                .map(|batch| BatchOrderEntry {
                    draw_order: batch.draw_order,
                    alpha: batch.alpha,
                    centroid: batch.centroid,
                })
                .collect();
            self.scene.draw_plan = Some(DrawOrderCache::new(entries));
            // The segmented planner's batch-set facts share this single
            // invalidation (`draw_plan = None`): no second invalidation truth.
            // Base-only, exactly like the cache: overlay batches are run-free
            // (enforced at commit), so they contribute nothing.
            self.scene.batch_facts = plan::BatchFacts::build(base_batches);
            // `progressive_frame` (its `ordered`/`page_index`) and `batch_facts`
            // are derived from the same base batch set as `draw_plan`; they can
            // never outlive it. A base change already drops the frame, but this
            // coupling also covers the device/init paths that reset `draw_plan`
            // alone, so an opaque-only restart can never reuse a stale order.
            self.scene.progressive_frame = None;
            self.scene.preserve_color_on_restart = false;
            self.state.draw_plan_rebuilds += 1;
        }
        let frame_key = self.frame_key(camera_matrix, camera_position, clear_color_value);
        progressive_restarts += self.restart_progressive_frame(frame_key, camera_position);
        // Scratch index buffers are taken out of `self` and returned before this
        // function ends, so the opaque/transparent split does not allocate every
        // frame.
        let mut opaque = std::mem::take(&mut self.arena.scratch_opaque);
        let mut transparent = std::mem::take(&mut self.arena.scratch_transparent);
        opaque.clear();
        transparent.clear();

        // The active page budget this frame's plan uses. Captured before planning
        // so the reported `FrameStats::budget_*` fields describe exactly what the
        // plan used, and so the controller can sample this frame afterwards.
        // Only the base page is budgeted; the overlay is always drawn whole.
        let active_budget = self.active_frame_budget();
        let pacing_mode = self.pacing_mode();
        // Chunk-level view culling (backlog §P1): build the frame's mask once,
        // from the per-chunk world AABBs retained at upload (no per-frame AABB
        // computation). The mask is threaded into the planners (so culled runs
        // are charged zero) and the encode sites (so culled runs are skipped). A
        // test disables culling to render the unculled reference frame.
        let mut cull = {
            let wpp_arc = projection.world_per_px();
            // The line class may use the overridden ramp width (test hook); the
            // SDF conic class always uses the projection's real value.
            let wpp_line = self
                .scene
                .line_ramp_override
                .map(f64::from)
                .unwrap_or(wpp_arc);
            let built = cull::build(
                projection,
                wpp_line,
                wpp_arc,
                self.scene.instance_streams.iter().map(|stream| stream.aabb),
                self.scene.mesh_chunks.iter().map(|chunk| chunk.aabb),
                self.scene.arc_streams.iter().map(|stream| stream.aabb),
            );
            if self.scene.cull_disabled {
                // Test hook: report the resident chunk set but cull nothing.
                built.force_all_visible()
            } else {
                built
            }
        };
        cull.hide_text = self.scene.navigation_lod;
        // ADR-0114 P2: per-batch screen-space edge LOD. The stored edges are
        // untouched; only this frame's line runs are suppressed for a batch
        // whose whole edge extent is sub-pixel or off-screen. The unculled test
        // hook keeps every edge so an "uncensored" reference still exists.
        let edge_lod = if self.scene.cull_disabled {
            crate::edge_lod::EdgeLodPlan::default()
        } else {
            crate::edge_lod::plan_edge_lod(&self.scene.batches, projection)
        };
        cull = cull.with_edge_lod(
            edge_lod.hidden,
            edge_lod.total_segments,
            edge_lod.skipped_segments,
            edge_lod.skipped_pixels,
        );
        // ADR-0114 P3: choose a simplified cluster level per eligible large mesh
        // from the same projection scale. The original mesh is always level 0;
        // picking plans with the identity cull and never reads this mask.
        let mesh_lod = if self.scene.cull_disabled {
            crate::mesh_lod::MeshLodSelection {
                levels: vec![0; self.scene.batches.len()],
                ..crate::mesh_lod::MeshLodSelection::default()
            }
        } else {
            crate::mesh_lod::plan_frame(&self.scene.batches, Some(projection.world_per_px()))
        };
        cull = cull.with_mesh_lod(
            mesh_lod.levels,
            mesh_lod.clusters_total,
            mesh_lod.clusters_selected,
            mesh_lod.max_error_px,
            mesh_lod.triangles_selected,
        );
        let chunk_lod =
            if self.scene.cull_disabled || std::env::var_os("YACR_CHUNK_LOD_OFF").is_some() {
                crate::mesh_lod::ChunkLodSelection {
                    levels: vec![0; self.scene.mesh_chunks.len()],
                    ..crate::mesh_lod::ChunkLodSelection::default()
                }
            } else {
                crate::mesh_lod::plan_chunk_frame(
                    &self.scene.mesh_chunks,
                    Some(projection.world_per_px()),
                )
            };
        if std::env::var_os("YACR_RESIDENCY_TRACE").is_some() {
            eprintln!(
                "chunk-lod: chunks={} levels={:?} triangles={} clusters={}/{}",
                self.scene.mesh_chunks.len(),
                chunk_lod.levels,
                chunk_lod.triangles_selected,
                chunk_lod.clusters_selected,
                chunk_lod.clusters_total
            );
        }
        cull = cull.with_chunk_lod(
            chunk_lod.levels,
            chunk_lod.triangles_selected,
            chunk_lod.clusters_total,
            chunk_lod.clusters_selected,
            chunk_lod.max_error_px,
        );
        // The frame's encode-participation set, from the batch facts and the cull
        // just built. Derived from the same facts/restart invalidation, not a
        // second truth.
        self.scene
            .encode_emit_mask
            .rebuild(&self.scene.batch_facts, &cull);
        let paced_scale = match pacing_mode {
            pacing::PacingMode::Active => self.state.pacing.scale,
            pacing::PacingMode::DisabledNoCompletionSignal | pacing::PacingMode::AtCeiling => 1.0,
        };
        let pacing_cost_ema_ms = self.state.pacing.cost_ema_ms;

        // Images composite only on the page that clears colour (a continuation
        // page loads existing colour, so re-drawing an `alpha < 1` image would
        // accumulate opacity and charge it repeatedly). Their full charge is
        // reserved **before** geometry (falling back to the un-paced ceiling when
        // a paced page cannot hold every image: an image draws exactly once, so a
        // split must never drop it); geometry fills the remainder, and images
        // keep their visual order (last, ascending `draw_order`). A flag/tint
        // restart preserves colour, so images are not recomposited there.
        let cycle_start = self
            .scene
            .progressive_frame
            .as_ref()
            .is_none_or(|frame| frame.cursor == 0);
        let preserve_color =
            cycle_start && std::mem::take(&mut self.scene.preserve_color_on_restart);
        let clear_color = cycle_start && !preserve_color;
        let clear_depth = cycle_start;
        let mut image_usage = cad_scene::FrameUsage::default();
        let mut draw_images: Vec<usize> = Vec::new();
        let mut image_over_budget = None;
        if clear_color {
            // Reserve the full image charge before geometry, against the active
            // page budget. When the paced page cannot hold every image, fall
            // back to the un-paced ceiling instead of dropping images: they draw
            // exactly once, so a page split must never lose one. Geometry then
            // fills whatever the active budget has left (nothing, in that case),
            // and the page reports crossing the active budget.
            let (accepted_images, over) =
                charge_images(&mut image_usage, &active_budget, &self.scene.images);
            draw_images = accepted_images;
            image_over_budget = over;
            if image_over_budget.is_some() && active_budget != self.frame_budget {
                let mut ceiling_usage = cad_scene::FrameUsage::default();
                let (all_images, ceiling_over) =
                    charge_images(&mut ceiling_usage, &self.frame_budget, &self.scene.images);
                if ceiling_over.is_none() {
                    // The whole image set fits the un-paced ceiling; keep it all
                    // and let the over-budget invariant report the active-page
                    // crossing below.
                    image_usage = ceiling_usage;
                    draw_images = all_images;
                    image_over_budget = None;
                } else {
                    image_usage = ceiling_usage;
                    draw_images = all_images;
                    image_over_budget = ceiling_over;
                }
            }
            draw_images.sort_by_key(|&i| self.scene.images[i].draw_order);
        }

        // A paused navigation frame draws no base page when one is retained; a
        // camera change restarted the walk above (`cursor == 0`) and still draws
        // page 1. See `Renderer::retained_page_plan`.
        let retained = if retain_progressive_page {
            self.retained_page_plan()
        } else {
            None
        };
        let (mut budget_plan, invisible_batches) = if let Some(retained) = retained {
            retained
        } else if let Some(frame) = &self.scene.progressive_frame {
            let mut plan = plan::plan_ordered_page(
                &self.scene.batches,
                &frame.ordered,
                frame.cursor,
                &active_budget,
                image_usage,
                &cull,
                &self.scene.batch_facts,
                &frame.page_index,
            );
            if plan.accepted.is_empty() && frame.cursor < frame.ordered.len() {
                // Progress floor: a cursor batch that fits the un-paced ceiling
                // must be drawn rather than turning the frame into an error, so
                // every page of a paced frame makes progress.
                match plan::plan_cursor_batch(
                    &self.scene.batches,
                    &frame.ordered,
                    frame.cursor,
                    &self.frame_budget,
                    &cull,
                ) {
                    Some(mut floor) => {
                        floor.over_budget = Some(plan::pacing_floor_reason(
                            &floor,
                            &active_budget,
                            frame.ordered.len() - frame.cursor - 1,
                        ));
                        plan = floor;
                    }
                    None => {
                        return Err(RenderError::Frame(
                            "one GPU batch exceeds the progressive frame budget".into(),
                        ))
                    }
                }
            }
            let split = frame
                .opaque_count
                .saturating_sub(frame.cursor)
                .min(plan.accepted.len());
            opaque.extend_from_slice(&plan.accepted[..split]);
            transparent.extend_from_slice(&plan.accepted[split..]);
            (plan, frame.invisible)
        } else {
            // Non-progressive: plan the **base** slice only (upload order). The
            // overlay never enters the base plan; it is composited separately.
            let base_end = self.scene.base_end;
            let plan = {
                let base_batches = &self.scene.batches[..base_end];
                plan_from_gpu(base_batches, &active_budget, image_usage, &cull)
            };
            let cache = self.scene.draw_plan.as_mut().expect("draw plan cache");
            cache.sort_transparent(Some(camera_position));
            if plan.accepted.len() == base_end {
                // Full acceptance keeps upload order, so the cached
                // camera-sorted partition over the base prefix is exact.
                opaque.extend(
                    cache
                        .opaque()
                        .iter()
                        .copied()
                        .filter(|&index| index < base_end),
                );
                transparent.extend(
                    cache
                        .transparent()
                        .iter()
                        .copied()
                        .filter(|&index| index < base_end),
                );
                let invisible = cache
                    .invisible()
                    .iter()
                    .filter(|&&index| index < base_end)
                    .count();
                (plan, invisible)
            } else {
                // Over budget: `accepted` is an upload-order prefix. Fall
                // back to the fresh plan over that prefix; this path is rare
                // (the frame reported over-budget) and must stay identical to
                // the pre-cache behaviour.
                let accepted: Vec<usize> = plan.accepted.clone();
                let entries: Vec<_> = accepted
                    .iter()
                    .map(|&i| BatchOrderEntry {
                        draw_order: self.scene.batches[i].draw_order,
                        alpha: self.scene.batches[i].alpha,
                        centroid: self.scene.batches[i].centroid,
                    })
                    .collect();
                let passes = draw_passes(&accepted, &entries, Some(camera_position));
                opaque.extend_from_slice(&passes.opaque);
                transparent.extend_from_slice(&passes.transparent);
                (plan, passes.invisible)
            }
        };

        // The image over-budget (images that crossed the un-paced ceiling) is
        // reported unless geometry already reported one.
        if budget_plan.over_budget.is_none() {
            budget_plan.over_budget = image_over_budget;
        }
        // Invariant: a page whose usage (including the image reservation) crossed
        // the active budget must report it. Geometry is charged against the
        // remainder, so this is only reachable when the image reservation alone
        // exceeds a paced page (`pacing-floor` already covers the geometry
        // case).
        if budget_plan.over_budget.is_none() {
            let remaining = match &self.scene.progressive_frame {
                Some(frame) => frame
                    .ordered
                    .len()
                    .saturating_sub(frame.cursor + budget_plan.accepted.len()),
                None => 0,
            };
            budget_plan.over_budget =
                plan::usage_over_budget_reason(&budget_plan.usage, &active_budget, remaining);
        }

        // Lineweight is carried, never drawn: the report is cached at batch
        // mutation (`rebuild_lineweight_cache`), so the frame path only clones
        // the small cached Vec instead of scanning every resident batch.
        let lineweight_not_drawn: Vec<LineweightNotDrawn> = self.scene.lineweight_not_drawn.clone();

        // The transient overlay: every batch after the base prefix, drawn in the
        // scene's visual order (opaque then transparent) and never page-budgeted.
        // It is recomposited on top of the copied base on **every** render,
        // including base page continuations, so a cursor/preview stays visible
        // over a partially drawn base. Overlay batches are staged legacy
        // (`prepare_upload_batches_legacy`), so each needs exactly one per-batch
        // uniform slot; the overlay pass binds no stream/chunk/arc slots. The
        // renderer-owned cursor merges into the same sort at its `draw_order`
        // (preview < cursor < snap), not forced last.
        let overlay_plan = self.plan_overlay(camera_position, self.scene.cursor_transient.as_ref());

        // Decide whether this frame uses the accelerated per-class draw
        // organization. It requires: the accelerated tier is live; the pulled
        // storage buffers were actually built (a class whose pulled buffer
        // exceeded a device limit leaves its geometry on the universal per-run
        // path, never silently dropped); and **every** converted batch is
        // accepted this frame, so the per-class draw cannot pull geometry the
        // frame budget held back. A paginated/over-budget frame therefore falls
        // back to the universal per-run organization (reported as
        // `FrameStats::accelerated == false`).
        // Pure batch-set facts, computed once at the draw-order rebuild
        // (`batch_facts`) instead of scanning every resident batch per frame.
        let has_line_class = self.scene.batch_facts.has_line_class;
        let has_mesh_class = self.scene.batch_facts.has_mesh_class;
        let converted_total = self.scene.batch_facts.converted_total;
        // Everything that decides `use_pulled` except the accepted-set scan. A
        // culled frame can never use the pulled organisation (below), so the
        // O(accepted) converted-batch scan is skipped there instead of running on
        // every settled page whose accepted set is the whole scene.
        let pulled_ready = self.scene.render_tier == RenderTier::Accelerated
            && (has_line_class || has_mesh_class)
            && (!has_line_class || self.scene.pulled_lines.is_some())
            && (!has_mesh_class || self.scene.pulled_mesh.is_some())
            && converted_total > 0
            // A pulled draw redraws whole streams/chunks, so it must not run
            // while culling excluded any chunk: that would draw (uncharged)
            // geometry the cull removed. Pulled-subset draws are not implemented
            // (that is backlog §N1d), so culling forces the universal per-run
            // organization instead.
            && !cull.any_culled()
            && !cull.hide_text;
        let all_accepted_converted = opaque
            .iter()
            .filter(|&&i| {
                let b = &self.scene.batches[i];
                !b.instanced.is_empty() || !b.mesh_runs.is_empty()
            })
            .count()
            == converted_total;
        // Cast shadows are a 3D-only pass and force the universal per-run tier:
        // the pulled pipelines do not sample the shadow map, so allowing them
        // would silently draw an unshadowed frame.
        let cast_shadows =
            self.state.cast_shadows && matches!(projection, FrameProjection::Perspective { .. });
        let use_pulled =
            plan::resolve_use_pulled(pulled_ready, all_accepted_converted, cast_shadows);
        // The pulled tier draws the whole original chunk storage, not the
        // per-chunk LOD buffers. Report and draw level 0 there rather than
        // claiming a reduction the accelerated path did not make.
        if use_pulled {
            let original = crate::mesh_lod::plan_chunk_frame(&self.scene.mesh_chunks, None);
            cull = cull.with_chunk_lod(
                original.levels,
                original.triangles_selected,
                original.clusters_total,
                original.clusters_selected,
                original.max_error_px,
            );
        }
        let shadow = self.prepare_shadow_plan(projection, &opaque, &transparent, &cull)?;

        let plan_ms = plan_started.elapsed().as_secs_f64() * 1000.0;

        Ok(FramePlan {
            progressive_restarts,
            opaque,
            transparent,
            cull,
            draw_images,
            budget_plan,
            invisible_batches,
            active_budget,
            pacing_mode,
            paced_scale,
            pacing_cost_ema_ms,
            clear_color,
            clear_depth,
            use_pulled,
            overlay_plan,
            plan_ms,
            lineweight_not_drawn,
            shadow,
        })
    }
}
