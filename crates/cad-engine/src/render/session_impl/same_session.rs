#![allow(unused_imports, unused_macros)]
use super::*;

impl RenderSessionHandle {
    /// Whether both handles refer to the exact same owner-thread session state.
    pub fn same_session(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub fn new(preference: BackendPreference) -> Self {
        let state = State {
            preference,
            ..State::default()
        };
        Self(Rc::new(RefCell::new(state)))
    }

    pub fn with_incoming(incoming: IncomingDocument, preference: BackendPreference) -> Self {
        let session = Self::new(preference);
        {
            let mut state = session.0.borrow_mut();
            // The constructor's document is the scene's starting document, so
            // both mirrors hold the same allocation.
            *state.scene_drawing.borrow_mut() = incoming.borrow().clone();
            state.incoming = incoming;
        }
        session
    }

    pub fn sync_drawing(&self, drawing: Option<Arc<DrawingDatabase>>) -> bool {
        self.sync_drawing_with_edit(drawing, None)
    }

    /// Atomically publish the authoritative drawing and (optionally) the edit
    /// receipt that produced it.
    ///
    /// Receipt retention rules (the append path depends on them):
    /// - a supplied receipt is kept only while its `after` drawing is the exact
    ///   `Arc` being published; a constructor already validated before/after;
    /// - a same-`Arc` sync without a receipt **keeps** the pending receipt, so a
    ///   later post-commit `sync_render` cannot erase the append hint;
    /// - a new/unrelated drawing (or `None`) clears it.
    ///
    /// A newly stored receipt advances only the preparation content revision
    /// when the drawing `Arc` itself did not change, so a receipt that arrives
    /// after the drawing publication still schedules the preparation that can
    /// use it (never a silent late drop). Returns whether the drawing changed.
    pub fn sync_drawing_with_edit(
        &self,
        drawing: Option<Arc<DrawingDatabase>>,
        edit: Option<&DrawingEditReceipt>,
    ) -> bool {
        let mut state = self.0.borrow_mut();
        let mut incoming = state.incoming.borrow_mut();
        let changed = match (incoming.as_ref(), &drawing) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
            (None, None) => false,
            _ => true,
        };
        let previous_edit = state.latest_edit.clone();
        // A supplied receipt is only meaningful for the exact drawing it was
        // produced from. Keep it across a same-`Arc` sync; never carry it to a
        // different drawing.
        let next_edit = match edit {
            Some(edit) => drawing
                .as_ref()
                .filter(|after| Arc::ptr_eq(edit.after(), after))
                .map(|_| edit.clone()),
            None if changed => None,
            None => state.latest_edit.clone(),
        };
        if changed {
            // A real scene change advances both mirrors: the newest document
            // and the allocation the next base must be built from.
            *incoming = drawing.clone();
            *state.scene_drawing.borrow_mut() = drawing;
        }
        drop(incoming);
        let edit_changed = match (&previous_edit, &next_edit) {
            (Some(previous), Some(next)) => !Arc::ptr_eq(previous.after(), next.after()),
            (None, None) => false,
            _ => true,
        };
        state.latest_edit = next_edit;
        if changed {
            state.observe_drawing();
        } else if edit_changed && state.latest_edit.is_some() {
            // The receipt belongs to an already-published drawing: schedule one
            // preparation so the controller can turn it into an appended base.
            // It does not change scene identity (`input_revision`), only the
            // preparation token.
            state.advance_content();
        }
        changed
    }

    /// Publish a document that differs only in render-neutral header metadata.
    ///
    /// `incoming` (the newest authoritative document) is replaced, but
    /// `scene_drawing` is not and neither input/content revision advances: the
    /// prepared scene is content-identical, so re-preparing it would only repeat
    /// the same work and briefly invalidate the resident base.
    ///
    /// The caller must prove the new database's **scene content** is unchanged
    /// (currently only `application_domain` and `embed_resources`, neither of
    /// which the renderer reads). A header field that changes geometry, display
    /// settings, resources or block/layout structure must go through
    /// [`Self::sync_drawing_with_edit`] instead.
    ///
    /// Returns whether `incoming` changed. A first publish (no previous
    /// document) falls back to the ordinary scene path, because there is no
    /// resident base to preserve.
    pub fn sync_drawing_preserving_scene(&self, drawing: Arc<DrawingDatabase>) -> bool {
        let mut state = self.0.borrow_mut();
        let mut incoming = state.incoming.borrow_mut();
        if incoming
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, &drawing))
        {
            return false;
        }
        let had_previous = incoming.is_some();
        *incoming = Some(drawing.clone());
        let ptr = Arc::as_ptr(&drawing) as usize;
        drop(incoming);
        if had_previous {
            // The next `observe_drawing`/`apply_view_snapshot` must not mistake
            // this for a new scene. `scene_drawing` stays at the published base.
            state.observed_drawing = ptr;
        } else {
            *state.scene_drawing.borrow_mut() = Some(drawing);
            state.observe_drawing();
        }
        true
    }

    pub fn validate_snapshot(&self, view: &ViewSnapshot) -> CadResult<()> {
        view.camera.validate()?;
        if view.mode == ProjectionKind::TwoD {
            view.camera.camera2d_params()?;
        }
        // A declared canvas placement must be a real rect: finite, non-negative
        // origin and a finite positive size. Never repaired silently.
        if let Some(origin) = view.canvas_origin {
            if !origin.iter().all(|v| v.is_finite() && *v >= 0.0)
                || !view.canvas_size.iter().all(|v| v.is_finite() && *v > 0.0)
            {
                return Err(CadError::InvalidInput(
                    "canvas placement must be a finite non-negative origin and a positive size"
                        .into(),
                ));
            }
        }
        if let Some(doc) = self.0.borrow().incoming.borrow().as_ref() {
            cad_app::validate_space(doc, view.space)?;
        }
        // The requested MSAA sample count is one of the three supported levels.
        // Anything else (a clamp candidate such as 3) is refused by name rather
        // than silently rounded to a neighbour.
        if !matches!(view.msaa_samples, 1 | 2 | 4) {
            return Err(CadError::InvalidInput(
                "msaa samples must be 1, 2 or 4".into(),
            ));
        }
        Ok(())
    }

    pub fn apply_view_snapshot(&self, view: ViewSnapshot) -> CadResult<bool> {
        self.validate_snapshot(&view)?;
        let mut state = self.0.borrow_mut();
        let previous_input_revision = state.input_revision;
        state.observe_drawing();
        if state.view == view {
            return Ok(state.input_revision != previous_input_revision);
        }
        // A document/space switch changes the authoritative scene identity and
        // must invalidate the published scene. A camera-only change (pan/zoom,
        // rotation, mode, canvas size) must not: every overlay batch is world-space
        // geometry that renders correctly under any camera, so only
        // `view_revision` advances and the reference-grid bounds are re-scoped.
        let identity_changed =
            view.document != state.view.document || view.space != state.view.space;
        // Deferral is admitted **only** when the two snapshots differ solely in
        // camera fields (center/zoom/rotation): a canvas-size, mode, document or
        // space change keeps today's immediate path.
        let camera_only = state.view.document == view.document
            && state.view.space == view.space
            && state.view.mode == view.mode
            && state.view.canvas_size == view.canvas_size
            && state.view.canvas_origin == view.canvas_origin
            && state.view.camera != view.camera;
        state.view = view;
        if camera_only && state.navigation_settle_enabled() {
            // The progressive walk pauses after this change's first page; the
            // settle pump resumes it once the camera stops. A camera change that
            // does not move the world bounds still changes the frame key, so it
            // is armed too.
            state.arm_navigation_pause(Instant::now());
        }
        state.view_revision = state
            .view_revision
            .checked_add(1)
            .expect("view revision exhausted");
        let bounds = viewport_world_bounds(&state.view);
        let bounds_changed = state.overlays.viewport_bounds != bounds;
        if bounds_changed {
            state.overlays.viewport_bounds = bounds;
            state.overlay_revision += 1;
        }
        if identity_changed {
            // Never defer across a scene-identity change: this clears any pending
            // camera refresh as well (`advance_input` -> `advance_content`).
            state.advance_input();
        } else if bounds_changed {
            if camera_only && state.camera_settle_enabled() {
                // Defer: the published scene keeps the old grid extent and one
                // refresh is committed when the gesture settles.
                state.arm_camera_settle(Instant::now());
            } else {
                // Today's immediate path (non-camera bounds change, or the
                // zero-timeout kill-switch). Clears any pending refresh.
                state.advance_content();
            }
        } else if !camera_only {
            // A non-camera view change that did not move the bounds schedules
            // nothing by itself. It must NOT drop a pending refresh for the
            // **current** bounds (reachable through a fit-on-resize, where canvas
            // size and camera change together while the world extent stays
            // identical): cover those bounds with one content advance, which also
            // clears the pending flag. A genuine immediate path never lands here.
            if state.grid_refresh_pending {
                state.advance_content();
            }
        }
        state.runtime.dirty.invalidate();
        Ok(true)
    }

    pub fn set_fonts(&self, fonts: Option<Arc<FontEngine>>) -> bool {
        let mut state = self.0.borrow_mut();
        if state.fonts.as_ref().map(Arc::as_ptr) != fonts.as_ref().map(Arc::as_ptr) {
            state.fonts = fonts;
            state.fonts_generation = state
                .fonts_generation
                .checked_add(1)
                .expect("font resource generation exhausted");
            state.controller.fonts_changed();
            state.advance_input();
            return true;
        }
        false
    }

    /// Install the vendor derived-representation snapshot.
    ///
    /// A changed snapshot advances the scene input so the next preparation
    /// rebuilds the base with its primitives; an unchanged `Arc` is free.
    pub fn set_vendor_representations(
        &self,
        vendor: Option<Arc<cad_app::vendor::VendorRepresentationStore>>,
    ) -> bool {
        let mut state = self.0.borrow_mut();
        let changed = match (&state.vendor, &vendor) {
            (Some(current), Some(next)) => !Arc::ptr_eq(current, next),
            (None, None) => false,
            _ => true,
        };
        if changed {
            state.vendor = vendor;
            state.advance_input();
        }
        changed
    }

    /// The revision of the vendor snapshot currently installed on the render
    /// session (`None` when no snapshot is installed).
    ///
    /// The host selects the plan/spatial snapshot by the viewport projection
    /// mode and publishes it here; a contract test observes that the selected
    /// snapshot really reached the render side (not only the application copy).
    pub fn vendor_revision(&self) -> Option<u64> {
        self.0
            .borrow()
            .vendor
            .as_ref()
            .map(|store| store.revision())
    }

    pub fn set_images(&self, images: Option<Arc<DecodedImageCache>>) -> bool {
        let mut state = self.0.borrow_mut();
        if state.images.as_ref().map(Arc::as_ptr) != images.as_ref().map(Arc::as_ptr) {
            state.images = images;
            state.images_generation = state
                .images_generation
                .checked_add(1)
                .expect("image resource generation exhausted");
            state.advance_input();
            return true;
        }
        false
    }

    pub fn set_layers(&self, layers: LayerOverrideSet) -> bool {
        let mut state = self.0.borrow_mut();
        if state.layers == layers {
            return false;
        }
        state.layers = layers;
        state.advance_input();
        true
    }

    pub fn set_overlays(&self, overlays: OverlayInputs) -> bool {
        let mut state = self.0.borrow_mut();
        if state.overlays == overlays {
            return false;
        }
        let previous = state.overlays.clone();
        // Three-way classification, using the same fingerprints the controller
        // uses. A change confined to the camera-derived `viewport_bounds` only
        // re-scopes the reference grid: it schedules a background re-prepare
        // (content revision) but never invalidates the published scene.
        let bounds_only = {
            let mut probe = previous.clone();
            probe.viewport_bounds = overlays.viewport_bounds;
            // `view_scale` is camera-derived exactly like the bounds, so it is
            // re-scoped with them: a zoom must re-size the screen-relative
            // overlay batches (snap markers) through the cheap content path, not
            // through a full input advance.
            probe.view_scale = overlays.view_scale;
            // `grip_world_per_px` is the same camera-derived scale (it sizes the
            // grip square, and it is deliberately not cursor-gated), so it is
            // re-scoped with the bounds too; otherwise every zoom would look like
            // a full overlay change and cancel the settle it just armed.
            probe.grip_world_per_px = overlays.grip_world_per_px;
            probe == overlays
        };
        // `overlay_fingerprint` covers every overlay-**batch** input (including
        // the viewport bounds) but deliberately excludes entity-level
        // selection/hover/hidden, which are the renderer's flags path.
        let visual_changed = controller::overlay_fingerprint(&previous)
            != controller::overlay_fingerprint(&overlays);
        let flags_changed = controller::entity_flags_fingerprint(&previous)
            != controller::entity_flags_fingerprint(&overlays);
        state.overlays = overlays;
        state.overlay_revision += 1;
        if bounds_only {
            // A camera-only snapshot in this same sync has already armed the
            // deferred grid refresh. The host's overlay update carries the
            // camera-derived `view_scale`, which `apply_view_snapshot` does not
            // write (it scopes only the bounds); without this guard a wheel zoom
            // would turn the deferred step into an immediate content advance and
            // clear the settle it had just armed. Keep/refresh the deferral
            // instead. A standalone bounds-only overlay change with no armed
            // camera settle keeps the immediate path.
            if state.camera_settle_enabled()
                && (state.grid_refresh_pending || state.navigation_pause_pending)
            {
                let now = Instant::now();
                state.arm_camera_settle(now);
                // Keep the navigation pause armed for the same camera change.
                if state.navigation_pause_pending {
                    state.arm_navigation_pause(now);
                }
            } else {
                // Reference grid only: content revision, never the scene identity.
                state.advance_content();
            }
        } else if visual_changed {
            // Real overlay batches changed (sub-element highlight, previews,
            // snap hints, visibility): today's full immediate path. The pointer
            // cursor is **not** one of these inputs (ADR 0028: a renderer
            // transient), so a pure move never reaches this branch. When the same
            // change also moves the entity-level hover/selection/hidden set,
            // resolve that flags delta synchronously first: the pending frame then
            // pushes it via the runtime's flags catch-up instead of waiting for
            // the publication, so the tint never lags a moving cursor (and never
            // reverts to an older set).
            if flags_changed {
                state.refresh_flags_only();
            }
            state.advance_input();
        } else if flags_changed {
            // Entity-level selection/hover/hidden only. Advance a separate flags
            // publication revision: the scene stays current (no base-only
            // frame), no worker preparation is submitted, and a pending
            // camera-settle grid refresh survives. The controller is updated
            // synchronously so the host sees the new tint without a worker.
            state.refresh_flags_only();
        } else {
            // Defensive: an input change covered by neither fingerprint keeps the
            // historical immediate path rather than being silently dropped.
            state.advance_input();
        }
        true
    }

    /// Set (or clear) the renderer-owned transient cursor (ADR 0028).
    ///
    /// A plain cursor move is **not** a scene mutation: this only stores the
    /// bounded geometry and invalidates the frame (`dirty.invalidate()`), so the
    /// next render updates the renderer's transient instance buffer. It never
    /// calls `advance_input`/`advance_content`, never schedules preparation, never
    /// publishes a scene revision and never commits. Returns whether the stored
    /// state changed.
    pub fn set_cursor_transient(&self, cursor: Option<cad_scene::TransientCursor>) -> bool {
        let mut state = self.0.borrow_mut();
        let cursor = cursor.filter(|cursor| !cursor.segments.is_empty());
        if state.runtime.cursor_transient == cursor {
            return false;
        }
        state.runtime.cursor_transient = cursor;
        state.runtime.dirty.invalidate();
        true
    }

    /// The transient cursor currently stored by [`Self::set_cursor_transient`].
    pub fn cursor_transient(&self) -> Option<cad_scene::TransientCursor> {
        self.0.borrow().runtime.cursor_transient.clone()
    }

    /// CPU-only scene preparation; safe to drive without constructing a UI.
    pub fn prepare(&self) -> CadResult<()> {
        let mut state = self.0.borrow_mut();
        if state.stopped {
            return Err(CadError::InvalidInput("render session stopped".into()));
        }
        prepare_synchronously(&mut state)
    }

    /// Register the newest immutable preparation input before a UI frame. The
    /// returned bool indicates that a completion/poll should be scheduled.
    pub fn request_preparation(&self) -> CadResult<bool> {
        let mut state = self.0.borrow_mut();
        if state.stopped {
            return Ok(false);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            state.observe_drawing();
            let now = Instant::now();
            state.settle_camera_if_due(now);
            state.settle_navigation_if_due(now);
            let input = preparation_input(&state);
            match state.preparation.update(input) {
                Ok(Some((token, controller))) => {
                    publish_controller(&mut state, controller, token);
                }
                Ok(None) => {}
                Err(error) => state.controller.diagnostic = Some(error.to_string()),
            }
            Ok(true)
        }
        #[cfg(target_arch = "wasm32")]
        {
            prepare_synchronously(&mut state)?;
            Ok(false)
        }
    }
}
