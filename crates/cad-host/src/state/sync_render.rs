#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    pub(crate) fn sync_render(&self) -> CadResult<()> {
        self.sync_render_with_edit(None)
    }

    /// Post-business render sync with an optional admitted edit receipt.
    ///
    /// The receipt is only ever the append hint for the drawing transition that
    /// just committed; it is forwarded atomically with the drawing, never as a
    /// separate late side effect. Every other caller keeps [`Self::sync_render`]
    /// (`None`), and the render session itself retains a still-valid receipt
    /// across later same-`Arc` syncs.
    pub(crate) fn sync_render_with_edit(
        &self,
        edit: Option<&cad_app::render_scene::DrawingEditReceipt>,
    ) -> CadResult<()> {
        // Install the configured pickbox/aperture policy before anything on the
        // snap path reads it (the snap-hint resolution below does). The same
        // policy feeds the cursor overlay through `pickbox_logical_pixels`, so the
        // drawn box, the click predicate and the snap aperture all come from one
        // effective config.
        //
        // This runs even inside a render batch: the tolerance is input policy,
        // not render publication, and every input in the batch must read the
        // same policy.
        self.seed_interaction_tolerance();
        if self.render_batch.get() > 0 {
            // Defer the derived render publication to the batch's single flush.
            // A supplied receipt is the incremental append hint for the drawing
            // that just committed, so it is stashed (never dropped). A `None`
            // sync must not overwrite a receipt already stashed by an earlier
            // input in the same batch.
            if edit.is_some() {
                *self.deferred_edit.borrow_mut() = edit.cloned();
            }
            return Ok(());
        }
        self.sync_vendor_view_representation();
        let (
            drawing,
            view,
            layers,
            display,
            selection,
            measurement,
            preview,
            snap_hints,
            cursor,
            view_scale,
            grip_world_per_px,
        ) = {
            let c = self.controller.borrow();
            let viewport = c
                .application
                .workspace
                .viewports
                .get(&c.viewport_id)
                .ok_or(CadError::Cancelled)?;
            // The plan range is a 2D-view setting: a stored value never clips a
            // 3D observation, and re-entering plan restores it.
            let view_range = if viewport.view_mode.kind() == cad_app::ProjectionKind::TwoD {
                viewport.view_range
            } else {
                None
            };
            let space = match &c.session.active_space {
                SpaceId::Model => cad_representation::SpaceSelection::Model,
                SpaceId::Paper(id) => cad_representation::SpaceSelection::Paper(*id),
                SpaceId::Block(_) => {
                    return Err(CadError::InvalidInput(
                        "block space cannot be displayed directly".into(),
                    ))
                }
            };
            // The frame's background: the active space's configured colour, as
            // the renderer's linear channels. Model and paper really are
            // distinguishable here because the clear is per frame and this
            // snapshot names the frame's space. The MSAA choice is resolved from
            // the same effective view (it is a per-frame request; the renderer
            // clamps it to the device and reports the effective count).
            let (clear_color, msaa_samples) = {
                let store = self.viewer_config.borrow();
                let view = &store.effective().view;
                (
                    view.background
                        .resolve(matches!(
                            space,
                            cad_representation::SpaceSelection::Paper(_)
                        ))
                        .to_linear_rgba(),
                    view.msaa.mode.samples(),
                )
            };
            // SketchUp Shadows: the document's own display record. The sun is
            // uniform data (a shading direction); the cast flag additionally asks
            // for the shadow-map pass. Casting is resolved only for a 3D view,
            // and a cast request uses the document's sun direction even if the
            // separate shading toggle is off.
            let shadows = c
                .drawing()
                .map(|database| database.display_settings().shadows)
                .unwrap_or_default();
            let (sun, cast_shadows) = resolve_shadow_inputs(viewport.view_mode.kind(), shadows);
            let view = ViewSnapshot {
                document: c.document_id,
                camera: viewport.camera,
                // The session view mode is authoritative: a legitimate 3D view
                // with an orthographic camera must stay `ThreeD`, so this never
                // guesses from the camera's projection variant.
                mode: viewport.view_mode.kind(),
                space,
                canvas_size: viewport.logical_size,
                // A full-window carrier (Android native-below) declares where the
                // visible CAD rect sits inside the surface; the renderer places
                // the camera there. On a child-surface host the origin is zero
                // and the canvas equals the target, so the placement is an exact
                // no-op.
                canvas_origin: Some(self.canvas_metrics.get().origin_logical),
                clear_color,
                // ADR-0044: the PBR channel's procedural environment is a session
                // switch (`IBL`), not a per-drawing property, so the frame reads
                // the session token directly. Toggling it repaints without a
                // scene rebuild (`ibl_enabled` is part of the render input).
                ibl_enabled: c.session.view_extras.pbr_environment.is_image_based(),
                // SketchUp Shadows/Fog: the document's own display record. Both
                // are per-frame uniform data (a shading direction and a
                // distance band), so a write repaints without a scene rebuild.
                // Cast shadows ride the separate shadow group/pass.
                sun,
                cast_shadows,
                fog: c
                    .drawing()
                    .and_then(|database| database.display_settings().fog.frame_fog())
                    .map(|(color, start, end)| FogSnapshot {
                        color,
                        start: f64::from(start),
                        end: f64::from(end),
                    }),
                // The requested canvas MSAA sample count, resolved from the same
                // effective view above. It is a per-frame render input, so a
                // settings write repaints without a scene rebuild.
                msaa_samples,
            };
            // The pointer-cursor geometry: the cursor's world point on the work
            // plane plus the view scale (world units per logical pixel), both only
            // for a 2D view with a cursor present. `cursor_world` is the **single**
            // derivation shared with the status-bar `cursorWorld`/`crosshair`, so
            // the readout and the drawn transient can never disagree.
            let cursor = self.cursor_world();
            let view_scale = cursor.is_some().then(|| viewport.world_per_px());
            // Grip marker sizing: the same world-units-per-logical-pixel the
            // pointer paths use, but deliberately **not** cursor-gated like
            // `view_scale` — a selection's handles must stay drawn while the
            // pointer is off the surface (or outside the canvas). `None` in a 3D
            // view, where no grip marker is drawn at all.
            let grip_world_per_px = (viewport.view_mode.kind() == cad_app::ProjectionKind::TwoD)
                .then(|| viewport.world_per_px());
            (
                c.drawing(),
                view,
                c.session.layer_overrides.clone(),
                display_settings(&c.session, view_range),
                c.selection().clone(),
                c.measurement_preview(),
                c.session.draw_preview(),
                c.snap_hints_near_cursor()?,
                cursor,
                view_scale,
                grip_world_per_px,
            )
        };
        self.publish_render_drawing(drawing, edit);
        self.render.apply_view_snapshot(view)?;
        self.render.set_layers(layers);
        // The session display tokens with a real base consumer. Pushed as one
        // batch so four tokens cannot schedule four base rebuilds in one sync.
        //
        // `WIPEOUTFRAME` maps `ON` and `Display but not plot` to "draw the
        // boundary frame"; the plot path resolves its own flag (only `ON` plots
        // it), so `Display but not plot` stays display-only without a second
        // session token. `FILL`/`QTEXT` are the session flags the commands set,
        // and `VIEWRES` is the circle-smoothness percentage the display build
        // turns into its chord-segment ceiling.
        self.render.set_display_settings(display);
        // Build the overlay inputs with the *final* viewport bounds in one shot.
        // Passing `None` here and then calling `set_viewport_bounds` mutated the
        // overlay input twice per sync, so every idle tick bumped the render
        // input/scene revision even with no state change.
        //
        // `hovered` carries the host's transient hover state (ADR-0012 §10 S2),
        // which the `MoveCursor` handler resolves through the click-selection
        // pick path and clears on a miss/suppression. `hidden` stays the
        // hardcoded empty set: its producer is gated by the id pass honouring
        // `FLAG_HIDDEN` first (backlog G2/G5), and wiring it early would leave
        // hidden entities still pickable and occluding instead of openly
        // unsupported (rule 2).
        //
        // Capture-candidate tint (TRIM/EXTEND). A drawing capture owns the
        // pointer, so idle hover is suppressed for its whole duration and the
        // entity under the cursor is published on `DrawPreview::candidate`
        // instead. Feed the capture's picks and candidate through the
        // **existing** `hovered` input / `FLAG_HOVERED` tint rather than adding
        // a second flag, overlay input or colour: `hovered` already means "the
        // entity under the pointer", the two producers can never compete (idle
        // hover is cleared for the capture), and a distinct candidate colour
        // would be a renderer change, not a host one.
        //
        // The tint is the committed picks **and** the pending candidate as one
        // set, so the entity a step already committed stays visible while the
        // next one is chosen — the way AutoCAD shows the cutting edge(s) as the
        // objects are picked. It is empty when there is neither. Any other
        // active capture forces the set empty, so an idle hover can never become
        // a second producer.
        //
        // The set is filtered to refs that still resolve against the
        // authoritative drawing (see [`HostCore::capture_pick_tint`]): the
        // command line is not capture-modal, so an edit that ran mid-capture can
        // leave a pick pointing at a vanished entity, and feeding that to the
        // flags path would turn it into a `highlight.unresolved` diagnostic.
        let hovered = match &preview {
            Some(preview) if preview.kind.needs_picked_entities() => {
                self.capture_pick_tint(preview)
            }
            Some(_) => cad_app::SelectionSet::new(),
            None => self.hover.hovered.borrow().clone(),
        };
        let (overlay_visibility, crosshair_percent, pickbox_logical_pixels) = {
            let store = self.viewer_config.borrow();
            let view = &store.effective().view;
            let mut visibility = OverlayVisibility::from(view.overlays.clone());
            // The display grid has **two** gates and both must be open: the
            // persisted `view.overlays.grid` preference and the session's live
            // `GRID` switch (F7). The session switch is display state, so the
            // renderer never sees it directly and the persisted preference is
            // never rewritten by toggling — the AND lives here, in the one place
            // the render overlay visibility is built.
            visibility.grid = visibility.grid && self.controller.borrow().grid_enabled();
            (
                visibility,
                view.crosshair.size_percent,
                // The same policy the pick/hover paths use, so the drawn box is
                // exactly the click radius (see `cursor_geometry`).
                view.tolerance_policy().pickbox_logical_pixels,
            )
        };
        let overlays = OverlayInputs {
            selection,
            hovered,
            // HIDEOBJECTS / ISOLATEOBJECTS: session-only hidden refs are
            // published as `FLAG_HIDDEN`, which discards the entity fragments
            // in-shader. The hidden set is never removed from the resident base
            // scene (declare that boundary in `docs/batch-select-2026-11-07.md`).
            hidden: self.controller.borrow().session.hidden_entities.clone(),
            measurement,
            draw_preview: preview,
            // The live box-selection rubber band (ADR 0014 B.9): a transient
            // gesture input, never a database write. `None` unless a 2D primary
            // drag is in progress.
            selection_box: self.box_selection_preview(),
            snap_hints_input: snap_hints,
            visibility: overlay_visibility,
            viewport_bounds: self.canvas_bounds(),
            // Visible POINT markers are derived by the scene assembly from the
            // drawing being displayed, so the host feeds none itself — and the
            // same holds for the drawing's `$PDMODE`/`$PDSIZE` marker style.
            point_markers: Vec::new(),
            point_display_style: cad_app::render_scene::PointDisplayStyle::default(),
            // Grip handles of the visible selected entities, fed by the host from
            // `cad_app::grips` (never derived by the overlay). While a grip drag
            // is armed the dragged entry is the current drag target, so the moved
            // marker **is** the drag preview.
            grip_markers: self.grip_marker_positions(),
            // Hot handles of the live session, drawn in the hot colour above the
            // normal markers (empty when no handle is hot).
            hot_grip_markers: self.hot_grip_marker_positions(),
            // Live ghost preview of the geometry a hot-session grip drag would
            // commit. `None` outside a 2D drag of the hot handle (and for
            // copy forms the release refuses); the overlay builder transforms
            // display copies read-only, never the database.
            grip_ghost: self.grip_ghost_preview(),
            // The grip square is drawn with the persisted `GRIPSIZE` at this
            // view's scale — the same derivation the press hit radius reads, so
            // the marker and the grab region cannot drift apart.
            grip_size: cad_app::render_scene::GripSizeDip::new(self.grip_size()),
            grip_world_per_px,
            // Screen-space sizing for the transient overlays (snap markers):
            // world units per logical pixel of the 2D view. The pointer cursor is
            // no longer part of this scene/preparation chain; it is fed to the
            // renderer as a transient after `set_overlays` (ADR 0028).
            view_scale,
        };
        self.render.set_overlays(overlays);
        // The renderer-owned cursor transient: same pure geometry as the old
        // committed overlay batch, but written outside the scene/preparation/
        // commit chain. A move only invalidates the frame.
        self.render
            .set_cursor_transient(cad_app::render_scene::cursor_geometry(
                cursor,
                self.canvas_bounds(),
                view_scale,
                pickbox_logical_pixels,
                crosshair_percent,
            ));
        let _ = self.render.request_preparation()?;
        Ok(())
    }

    /// Publish the authoritative drawing to the render session.
    ///
    /// Document-header scalars now live on the document slot, so a domain/
    /// self-containment/units switch does not replace the drawing `Arc` and this
    /// method sees the same allocation. The engine's preserve-scene API remains
    /// available for a future caller that must publish a metadata-only
    /// replacement.
    pub(crate) fn publish_render_drawing(
        &self,
        drawing: Option<Arc<DrawingDatabase>>,
        edit: Option<&cad_app::render_scene::DrawingEditReceipt>,
    ) {
        self.render.sync_drawing_with_edit(drawing, edit);
    }

    /// The `FLAG_HOVERED` set a TRIM/EXTEND capture publishes: its committed
    /// picks and its pending candidate as **one** set, in pick-then-candidate
    /// order, empty when there is neither.
    ///
    /// Only refs that still resolve against the authoritative drawing are
    /// included. The command line is not capture-modal, so a command can replace
    /// the document in the middle of a capture (an `ERASE`/`UNDO` typed at the
    /// prompt) and leave a pick or candidate pointing at a vanished entity.
    /// Feeding such a ref to the flags path would produce a
    /// `highlight.unresolved` "… is not present in the document" error — the
    /// exact P2 error class this tint must not reintroduce. A non-resolving ref
    /// is simply not tinted (never fabricated, never forced through); the
    /// capture itself stays alive and a `CONFIRM` over a vanished pick is
    /// refused by the command layer.
    ///
    /// Presentation only: the capture's own `DrawPreview::picks` remain the
    /// commit source and are never mutated here.
    fn capture_pick_tint(&self, preview: &cad_app::DrawPreview) -> cad_app::SelectionSet {
        let c = self.controller.borrow();
        // No authoritative drawing means nothing can be verified to resolve, so
        // tint nothing rather than fabricate.
        let Some(drawing) = c.drawing() else {
            return cad_app::SelectionSet::new();
        };
        let document = c.document_id;
        let refs = preview
            .picks
            .iter()
            .chain(preview.candidate.iter())
            .filter(|reference| {
                cad_app::picking::resolve_pick_transform(&drawing, document, reference).is_some()
            })
            .cloned();
        cad_app::SelectionSet::from_refs(refs)
    }

    /// The world-space rectangle the active 2D plan viewport covers.
    ///
    /// Mirrors the renderer's `viewport_world_bounds` contract exactly: an
    /// **axis-ordered** `(min, max)` pair, and no extent at all for a 3D view
    /// (a 3D view has no planar 2D rectangle, so it must not fabricate one).
    ///
    /// Screen Y grows downward, so the corner projections are normalized per
    /// axis over all four corners. Passing the top-left/bottom-right pair
    /// straight through as `(a, b)` left `min.y > max.y`, which collapsed every
    /// horizontal overlay/grid line (the vertical ones happened to survive).
    /// The pointer's world-space work-plane point for the active 2D view.
    ///
    /// `None` when there is no active viewport, the view is 3D (no planar cursor)
    /// or the pointer is not on the surface. This is the single derivation the
    /// renderer transient (`cursor_geometry`) and the status-bar
    /// `cursorWorld`/`crosshair` both read, so the readout and the drawn crosshair
    /// can never disagree.
    pub fn cursor_world(&self) -> Option<Point3> {
        let c = self.controller.borrow();
        let viewport = c.application.workspace.viewports.get(&c.viewport_id)?;
        if viewport.view_mode.kind() != cad_app::ProjectionKind::TwoD {
            return None;
        }
        let logical = self.cursor_logical.get()?;
        viewport.screen_to_world(logical, viewport.logical_size)
    }

    fn canvas_bounds(&self) -> Option<(Point3, Point3)> {
        let c = self.controller.borrow();
        let viewport = c.application.workspace.viewports.get(&c.viewport_id)?;
        if viewport.view_mode.kind() != cad_app::ProjectionKind::TwoD {
            return None;
        }
        let [width, height] = viewport.logical_size;
        let corners = [[0.0, 0.0], [width, 0.0], [0.0, height], [width, height]];
        let mut min = Point3 {
            x: f64::INFINITY,
            y: f64::INFINITY,
            z: f64::INFINITY,
        };
        let mut max = Point3 {
            x: f64::NEG_INFINITY,
            y: f64::NEG_INFINITY,
            z: f64::NEG_INFINITY,
        };
        for corner in corners {
            let point = viewport.screen_to_world(corner, viewport.logical_size)?;
            min.x = min.x.min(point.x);
            min.y = min.y.min(point.y);
            min.z = min.z.min(point.z);
            max.x = max.x.max(point.x);
            max.y = max.y.max(point.y);
            max.z = max.z.max(point.z);
        }
        [min.x, min.y, min.z, max.x, max.y, max.z]
            .iter()
            .all(|value| value.is_finite())
            .then_some((min, max))
    }

    pub fn sync_view(&self) -> CadResult<()> {
        self.sync_render()
    }

    /// The render session's raw, *actual* backend state.
    ///
    /// Derived from the renderer's real outcome/label, never from the requested
    /// preference, so a forced WebGL2 that actually ran on WebGPU still reports
    /// WebGPU. Used to publish a backend-only delta without a full state query.
    pub(crate) fn backend_state(&self) -> RenderBackendState {
        RenderBackendState {
            outcome: self.render.backend_outcome(),
            api: self.render.backend_label(),
        }
    }
}

/// Resolve the frame's shadow inputs from the document display record.
///
/// Cast shadows are a **3D-only** display feature. A cast request reuses the
/// document sun direction for both the shading light and the shadow map, even
/// when the separate shading toggle (`enabled`) is off: the cast flag is
/// independent persisted state. A 2D view never casts and keeps the ordinary
/// shading sun (or the camera key light when shading is off).
pub(crate) fn resolve_shadow_inputs(
    mode: cad_app::ProjectionKind,
    shadows: cad_domain::display::ShadowSettings,
) -> (Option<[f64; 3]>, bool) {
    let cast = mode == cad_app::ProjectionKind::ThreeD && shadows.cast;
    let sun = if cast {
        Some(shadows.shadow_direction())
    } else {
        shadows.sun_direction()
    };
    (sun, cast)
}

#[cfg(test)]
mod shadow_input_tests {
    use super::*;

    fn shadows(cast: bool, enabled: bool) -> cad_domain::display::ShadowSettings {
        cad_domain::display::ShadowSettings {
            cast,
            enabled,
            ..Default::default()
        }
    }

    #[test]
    fn cast_is_resolved_from_the_display_record_only_in_3d() {
        let (sun, cast) =
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, shadows(true, false));
        assert!(cast, "a 3D cast request must produce cast shadows");
        assert!(
            sun.is_some(),
            "cast shadows reuse the document sun direction"
        );

        let (sun, cast) = resolve_shadow_inputs(cad_app::ProjectionKind::TwoD, shadows(true, true));
        assert!(!cast, "a 2D view must never plan the shadow pass");
        assert!(sun.is_some(), "2D keeps the ordinary shading sun");

        let (sun, cast) =
            resolve_shadow_inputs(cad_app::ProjectionKind::TwoD, shadows(false, false));
        assert!(!cast);
        assert!(
            sun.is_none(),
            "shading off and no cast keeps the camera key light"
        );
    }

    #[test]
    fn the_shading_toggle_alone_never_requests_cast_shadows() {
        let (sun, cast) =
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, shadows(false, true));
        assert!(!cast, "cast shadows need the cast flag, not just shading");
        assert!(sun.is_some());
    }

    #[test]
    fn a_cast_request_keeps_the_sun_direction_when_shading_is_off() {
        let settings = shadows(true, false);
        let (sun, cast) = resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, settings);
        assert!(cast);
        let expected = settings.shadow_direction();
        let sun = sun.expect("cast shadows need a direction");
        for axis in 0..3 {
            assert!((sun[axis] - expected[axis]).abs() < 1e-12);
        }
    }

    #[test]
    fn identical_display_records_resolve_identically() {
        let settings = shadows(true, false);
        assert_eq!(
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, settings),
            resolve_shadow_inputs(cad_app::ProjectionKind::ThreeD, settings)
        );
    }
}
