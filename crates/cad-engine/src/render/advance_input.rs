#![allow(unused_imports, unused_macros)]
use super::*;

impl State {
    pub(crate) fn advance_input(&mut self) {
        self.input_revision = self
            .input_revision
            .checked_add(1)
            .expect("render input revision exhausted");
        self.advance_content();
    }

    /// Advance only the preparation content revision (camera-derived reference
    /// geometry). Never invalidates the published scene.
    ///
    /// Advancing the content revision is exactly "something covering the current
    /// bounds is being advanced", so it also clears a deferred camera-only refresh:
    /// `grid_refresh_pending` is only ever true while the current bounds are *not*
    /// yet re-prepared.
    pub(crate) fn advance_content(&mut self) {
        self.content_revision = self
            .content_revision
            .checked_add(1)
            .expect("render content revision exhausted");
        self.clear_camera_settle();
        // A content advance is a real input/publication, not an idle pause.
        self.clear_navigation_pause();
    }

    /// Publish a flags-only change: re-resolve the staged flags from the current
    /// [`OverlayInputs`] via the controller's single flags resolver, stamp the
    /// global flags publication revision and invalidate the frame.
    ///
    /// Neither `input_revision` nor `content_revision` moves, so the published
    /// scene stays current (`current_ready_scene` keeps returning it), no worker
    /// preparation is scheduled, and a pending camera-settle grid refresh
    /// survives. The scene revision and both geometry `Arc`s are untouched: the
    /// renderer receives the new flags as a delta over the committed geometry.
    pub(crate) fn refresh_flags_only(&mut self) {
        let drawing = self.incoming.borrow().clone();
        let changed = self.controller.refresh_flags_only(
            drawing.as_deref(),
            self.view.document,
            &self.overlays,
        );
        if changed {
            self.publish_flags_revision();
        }
    }

    /// Advance the global flags publication revision and stamp it on the
    /// published scene. The scene revision/base stay untouched.
    fn publish_flags_revision(&mut self) -> u64 {
        self.flags_publication_revision = self
            .flags_publication_revision
            .checked_add(1)
            .expect("render flags revision exhausted");
        if let Some(ready) = self.controller.ready.as_mut() {
            ready.flags_revision = self.flags_publication_revision;
        }
        self.runtime.dirty.invalidate();
        self.flags_publication_revision
    }

    /// Arm/refresh the deferred camera-only reference-grid refresh.
    pub(crate) fn arm_camera_settle(&mut self, now: Instant) {
        self.grid_refresh_pending = true;
        self.last_camera_change = Some(now);
    }

    /// Forget a deferred camera-only refresh (it was covered by an advance, or a
    /// non-transient input superseded it).
    fn clear_camera_settle(&mut self) {
        self.grid_refresh_pending = false;
        self.last_camera_change = None;
    }

    /// Whether the camera-only deferral is active: never on wasm (there is no
    /// async pump to settle it) and never with a zero timeout (kill-switch).
    pub(crate) fn camera_settle_enabled(&self) -> bool {
        cfg!(not(target_arch = "wasm32")) && !self.settle_timeout.is_zero()
    }

    /// One `Instant` compare per pump: settle a deferred camera-only refresh once
    /// the navigation has been quiet for `settle_timeout`. Returns whether the
    /// content revision advanced.
    pub(crate) fn settle_camera_if_due(&mut self, now: Instant) -> bool {
        if !self.grid_refresh_pending {
            return false;
        }
        let due = match self.last_camera_change {
            Some(last) => now.saturating_duration_since(last) >= self.settle_timeout,
            None => true,
        };
        if due {
            // The camera has stopped: use the full page budget for the remaining
            // progressive pages so the final image completes quickly. The
            // measured cost model (EMA/seeded) is retained; only the scale is
            // raised, and the controller shrinks it again if a boosted page is
            // genuinely over target.
            self.runtime.boost_page_budget();
            self.advance_content();
            true
        } else {
            false
        }
    }

    /// Arm/refresh the navigation pause (camera-only pan/zoom/rotate).
    pub(crate) fn arm_navigation_pause(&mut self, now: Instant) {
        self.navigation_pause_pending = true;
        self.last_camera_change = Some(now);
        // Hide text glyphs while the camera is moving; a no-op once already on.
        self.runtime.set_navigation_lod(true);
    }

    /// Clear the pause because a non-camera input or a settle already covers it.
    /// This also restores full text (the LOD change invalidates the frame).
    fn clear_navigation_pause(&mut self) {
        self.navigation_pause_pending = false;
        self.runtime.set_navigation_lod(false);
    }

    pub(crate) fn navigation_settle_enabled(&self) -> bool {
        cfg!(not(target_arch = "wasm32")) && !self.navigation_settle_timeout.is_zero()
    }

    /// Resume the paused progressive walk once the view has been quiet for the
    /// navigation timeout. Returns whether the pause was cleared.
    pub(crate) fn settle_navigation_if_due(&mut self, now: Instant) -> bool {
        if !self.navigation_pause_pending {
            return false;
        }
        let due = match self.last_camera_change {
            Some(last) => now.saturating_duration_since(last) >= self.navigation_settle_timeout,
            None => true,
        };
        if due {
            self.clear_navigation_pause();
            // Only a paused walk has more pages to draw; never invalidate a
            // completed scene just because a gesture ended. (`clear_navigation_pause`
            // already invalidated when it turned the text LOD off.)
            if self.runtime.drawing_pages() {
                self.runtime.dirty.invalidate();
            }
            true
        } else {
            false
        }
    }

    pub(crate) fn observe_drawing(&mut self) {
        let drawing = self
            .incoming
            .borrow()
            .as_ref()
            .map_or(0, |drawing| Arc::as_ptr(drawing) as usize);
        if drawing != self.observed_drawing {
            self.observed_drawing = drawing;
            self.advance_input();
        }
    }
}
pub(crate) fn publish_controller(
    state: &mut State,
    mut candidate: CadSceneController,
    token: u64,
) -> bool {
    if token != state.content_revision || state.prepared_token == Some(token) {
        return false;
    }
    // Race guard: a worker preparation captures its overlay inputs at submission
    // time. A flags-only change (hover/selection/hidden) is applied synchronously
    // to the state controller and does **not** submit a preparation, so a worker
    // completion that lands afterwards still carries the older flags. Re-resolve
    // them from the CURRENT `state.overlays` at every publication boundary: the
    // controller's fingerprints make this a no-op when nothing changed, and it is
    // O(refs) cheap. Publishing the stale set would regress the tint to an older
    // hover.
    let drawing = state.incoming.borrow().clone();
    candidate.refresh_flags_only(drawing.as_deref(), state.view.document, &state.overlays);
    let Some(mut ready) = candidate.ready.clone() else {
        return false;
    };
    let previous = state.controller.ready.clone();
    let flags_changed = previous
        .as_ref()
        .is_none_or(|published| published.entity_flags != ready.entity_flags);
    // A publication whose base and overlay geometry are the *same allocations* as
    // the already published scene is a flags-only publication: it must keep the
    // scene revision, otherwise a fresh un-applied `ready.revision` would make
    // `scene_committed` false and re-enter the base-only/suppression path (F4).
    let flags_only_publish = previous.as_ref().is_some_and(|published| {
        published.base_revision == ready.base_revision
            && published.base.same_as(&ready.base)
            && Arc::ptr_eq(&published.highlight, &ready.highlight)
            && same_arc_option(published.images.as_ref(), ready.images.as_ref())
    });
    if flags_only_publish {
        let mut published = previous.expect("checked above");
        published.entity_flags = ready.entity_flags;
        published.highlight_diagnostics = ready.highlight_diagnostics;
        published.highlight_completeness = ready.highlight_completeness;
        if flags_changed {
            published.flags_revision = state.publish_flags_revision();
        }
        candidate.ready = Some(published);
        state.controller = candidate;
        state.prepared_token = Some(token);
        // A flags-only publication is still a publication for the **current
        // input identity**: the base and overlay allocations are unchanged, and
        // `update` only hands over a controller whose preparation token matches
        // the current content revision. This branch used to leave
        // `prepared_identity` at the identity of the last full publication. If a
        // later input identity advance produced a same-base prepare (the normal
        // case for repeated hover/flags work while the base is unchanged), the
        // gate then saw `prepared_identity != input_revision` and reported
        // `Preparing` forever — the viewport froze on the last presented frame
        // until a 2D/3D switch forced a new full publication.
        state.prepared_identity = Some(state.input_revision);
        state.runtime.dirty.invalidate();
        return true;
    }
    let base_identity = BaseInputIdentity::from_state(state);
    if state.published_base_identity.as_ref() != Some(&base_identity) {
        state.base_publication_revision = state
            .base_publication_revision
            .checked_add(1)
            .expect("base publication revision exhausted");
        state.published_base_identity = Some(base_identity);
    }
    state.scene_publication_revision = state
        .scene_publication_revision
        .checked_add(1)
        .expect("scene publication revision exhausted");
    ready.revision = state.scene_publication_revision;
    ready.base_revision = state.base_publication_revision;
    ready.flags_revision = if flags_changed {
        state.publish_flags_revision()
    } else {
        state.flags_publication_revision
    };
    candidate.ready = Some(ready);
    state.controller = candidate;
    state.prepared_token = Some(token);
    // Record the scene identity this publication was built from. A later
    // camera-only change advances `content_revision` but not `input_revision`, so
    // the scene stays current while the refinement republishes.
    state.prepared_identity = Some(state.input_revision);
    state.runtime.dirty.invalidate();
    true
}
/// Whether two optional `Arc`s are the same allocation (`None == None`).
pub(crate) fn same_arc_option<T>(left: Option<&Arc<T>>, right: Option<&Arc<T>>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => Arc::ptr_eq(left, right),
        _ => false,
    }
}
pub(crate) fn current_ready_scene(state: &State) -> Option<&controller::PreparedScene> {
    (!state.stopped && state.prepared_identity == Some(state.input_revision))
        .then_some(())
        .and(state.controller.ready.as_ref())
}
/// Narrow qualifier for presenting the resident scene while newer overlay inputs
/// are still pending.
///
/// It holds only when the *base* drawing is provably unchanged and fully
/// resident: the view is a valid 2D camera, the latest base input identity equals
/// the last published one (so no new database, space, layer, font, image or
/// resource identity is pending), and the GPU holds the latest published base
/// with no pending base replacement. Everything that could make the resident
/// geometry stale (new/unuploaded base, device change) fails this predicate, so
/// the frame can only ever draw the authoritative base. Overlay-suffix freshness
/// is **not** a condition: the suffix is world-space geometry that stays valid
/// under any camera, so presenting it one publication behind is always better
/// than truncating it (a plain cursor move changes exactly that suffix).
pub(crate) fn resident_scene_presentable(state: &State) -> bool {
    if state.stopped {
        return false;
    }
    if state.view.mode != ProjectionKind::TwoD || state.view.camera.camera2d_params().is_err() {
        return false;
    }
    let latest = BaseInputIdentity::from_state(state);
    if state.published_base_identity.as_ref() != Some(&latest) {
        return false;
    }
    state
        .runtime
        .base_fully_resident(state.base_publication_revision)
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn preparation_input(state: &State) -> PreparationInput {
    PreparationInput {
        token: state.content_revision,
        // Build from the scene allocation, not the newest document: a
        // render-neutral header publish leaves this unchanged, so the
        // preparation key (and the worker's input) stays identical.
        drawing: state.scene_drawing.borrow().clone(),
        document: state.view.document,
        space: state.view.space,
        fonts: state.fonts.clone(),
        images: state.images.clone(),
        fonts_generation: state.fonts_generation,
        images_generation: state.images_generation,
        vendor: state.vendor.clone(),
        layers: state.layers.clone(),
        display: state.display,
        overlays: state.overlays.clone(),
        edit: state.latest_edit.clone(),
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn prepare_synchronously(state: &mut State) -> CadResult<()> {
    state.observe_drawing();
    let input = preparation_input(state);
    let mut candidate = state.controller.clone();
    candidate.set_vendor_representations(input.vendor.clone());
    candidate.set_display_settings(input.display);
    candidate.prepare_shared_with_overlays_and_images_and_edit(
        input.drawing.clone(),
        input.document,
        input.fonts.clone(),
        &input.layers,
        input.space,
        &input.overlays,
        input.images.clone(),
        input.edit.as_ref(),
    )?;
    publish_controller(state, candidate, input.token);
    state.preparation.mark_synchronous(&input);
    Ok(())
}
#[cfg(target_arch = "wasm32")]
pub(crate) fn prepare_synchronously(state: &mut State) -> CadResult<()> {
    state.observe_drawing();
    let token = state.content_revision;
    let mut candidate = state.controller.clone();
    candidate.set_vendor_representations(state.vendor.clone());
    candidate.set_display_settings(state.display);
    candidate.prepare_shared_with_overlays_and_images_and_edit(
        state.scene_drawing.borrow().clone(),
        state.view.document,
        state.fonts.clone(),
        &state.layers,
        state.view.space,
        &state.overlays,
        state.images.clone(),
        state.latest_edit.as_ref(),
    )?;
    publish_controller(state, candidate, token);
    Ok(())
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn prepare_full_base_synchronously(state: &mut State) -> CadResult<()> {
    state.observe_drawing();
    // A rebuilt base must be a new base revision even when every scene input is
    // unchanged: otherwise the runtime would skip the re-upload of a scene whose
    // CPU payload was released, or classify it as a flags-only publication.
    state.published_base_identity = None;
    let input = preparation_input(state);
    let mut candidate = state.controller.clone();
    candidate.force_full_base_next_prepare();
    candidate.set_vendor_representations(input.vendor.clone());
    candidate.set_display_settings(input.display);
    candidate.prepare_shared_with_overlays_and_images_and_edit(
        input.drawing.clone(),
        input.document,
        input.fonts.clone(),
        &input.layers,
        input.space,
        &input.overlays,
        input.images.clone(),
        // A forced rebuild ignores an incremental receipt: the receipt is bound
        // to the released allocations.
        None,
    )?;
    publish_controller(state, candidate, input.token);
    state.preparation.mark_synchronous(&input);
    Ok(())
}
#[cfg(target_arch = "wasm32")]
pub(crate) fn prepare_full_base_synchronously(state: &mut State) -> CadResult<()> {
    state.observe_drawing();
    state.published_base_identity = None;
    let token = state.content_revision;
    let mut candidate = state.controller.clone();
    candidate.force_full_base_next_prepare();
    candidate.set_vendor_representations(state.vendor.clone());
    candidate.set_display_settings(state.display);
    candidate.prepare_shared_with_overlays_and_images_and_edit(
        state.scene_drawing.borrow().clone(),
        state.view.document,
        state.fonts.clone(),
        &state.layers,
        state.view.space,
        &state.overlays,
        state.images.clone(),
        None,
    )?;
    publish_controller(state, candidate, token);
    Ok(())
}
/// Cloneable, deliberately single-owner-thread handle shared by the engine and
/// its UI adapter. All authoritative CAD/render-session mirrors live here.
#[derive(Clone, Default)]
pub struct RenderSessionHandle(pub(crate) Rc<RefCell<State>>);
