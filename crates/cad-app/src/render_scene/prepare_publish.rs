//! The publish phase of [`CadSceneController`].
//!
//! Split out of `render_scene/prepare_stages.rs` so both staged-value files stay
//! below the line limit. [`super::prepare_stages::PreparedBase`] is the private
//! hand-off; this method is the only part that advances the published versions.

use super::prepare_stages::PreparedBase;
use super::*;

impl CadSceneController {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn publish_prepared(
        &mut self,
        doc: Option<&DrawingDatabase>,
        document: DocumentId,
        fonts: Option<Arc<FontEngine>>,
        overlays: &OverlayInputs,
        staged: PreparedBase,
    ) -> CadResult<()> {
        let PreparedBase {
            version,
            stamp,
            base_changed,
            retire_taken,
            update_taken,
            base,
            next_entity_batches,
            overwrites,
            next_append,
            next_retired,
            staged_points,
            injected,
            next_base,
            visual_version,
            flags_version,
            visual_changed,
            flags_changed,
            base_model_max_order,
        } = staged;
        let overlays = injected.as_ref().unwrap_or(overlays);
        let (visual_delta, visual_diagnostics, visual_completeness) =
            if visual_changed || self.visual_overlay.is_none() {
                // Screen-space marker sizing: every preview/snap marker's world
                // half-extent is a fixed pixel size times the current view scale,
                // so the per-kind glyphs stay legible under any zoom instead of
                // drifting with a fixed world size. A missing/degenerate scale
                // falls back to the documented world default (never zero/NaN).
                let preview_options = PreviewOptions::for_view_scale(overlays.view_scale);
                let mut overlay = VisualOverlay::default();
                if let Some(db) = doc {
                    // Reference overlays first, so the selection and previews
                    // draw above the axes/grid (they also carry a higher
                    // draw order, but merge order keeps the batch list readable).
                    if overlays.visibility.axes || overlays.visibility.grid {
                        // Reference chrome is derived from model-space bounds when
                        // the drawing has content; a **blank** drawing has no
                        // model bounds, so fall back to the live 2D viewport
                        // rectangle. Grid/axes are view chrome, not model data, so
                        // covering an empty model space is honest rather than a
                        // fabricated fit — and it is exactly what AutoCAD shows on
                        // a new drawing. The diagnostic is kept only for the
                        // genuinely reference-less case (3D view with no bounds).
                        let reference_bounds = db.bounds().or(overlays.viewport_bounds);
                        match reference_bounds {
                            Some(bounds) => {
                                if overlays.visibility.grid {
                                    overlay.merge(grid_overlay(
                                        overlays.viewport_bounds.unwrap_or(bounds),
                                        document,
                                    ));
                                }
                                if overlays.visibility.axes {
                                    overlay.merge(axes_overlay(bounds, document));
                                }
                            }
                            None => overlay.partial(
                                "overlay.bounds-unavailable",
                                "axes/grid requested but neither the drawing nor the 2D \
                                 viewport has bounds; omitted"
                                    .into(),
                            ),
                        }
                    }
                    // Visible POINT markers (ADR 0015 decision E): real drawing
                    // content, drawn above the reference axes/grid and below all
                    // transient chrome, with the drawing's `$PDMODE`/`$PDSIZE`
                    // glyph and size. `viewport_bounds` is `None` in a 3D view,
                    // so no marker is emitted there.
                    overlay.merge(point_marker_overlay(
                        &overlays.point_markers,
                        overlays.viewport_bounds,
                        overlays.point_display_style,
                        document,
                    ));
                    // Construction guides are rebuilt with this camera-dependent
                    // overlay so their dash period can follow `view_scale`.
                    overlay.merge(guide_overlay(db, overlays.view_scale, document));
                    if overlays.visibility.selection_highlight {
                        overlay.merge(selection_highlight(
                            db,
                            &overlays.selection,
                            document,
                            stamp.clone(),
                            fonts.clone(),
                        ));
                        // Grip handles are the draggable affordance of the
                        // entities just resolved above, so they share the
                        // selection-highlight gate instead of a visibility leaf
                        // of their own. The list is host-fed (one entry per
                        // grip), and the square is sized from the persisted
                        // `GRIPSIZE` and the view scale — the same derivation the
                        // host's press hit radius reads; `grip_world_per_px` is
                        // `None` in a 3D view, so no marker is emitted there.
                        overlay.merge(grip_marker_overlay(
                            &overlays.grip_markers,
                            overlays.grip_world_per_px,
                            overlays.grip_size,
                            document,
                        ));
                        // Hot handles of the live session: the same squares in
                        // the hot colour, drawn after (above) the normal marker
                        // batch. Empty outside a session, so the idle overlay is
                        // byte-identical to before.
                        overlay.merge(grip_hot_marker_overlay(
                            &overlays.hot_grip_markers,
                            overlays.grip_world_per_px,
                            overlays.grip_size,
                            document,
                        ));
                        // Live grip-drag ghost preview: transformed copies of
                        // the selected entities' display batches (or the
                        // `apply_grip` geometry for `Stretch`). Pure overlay;
                        // the release commit remains the only write path.
                        overlay.merge(grip_ghost_overlay(
                            db,
                            &overlays.selection,
                            overlays.grip_ghost.as_ref(),
                            document,
                            stamp.clone(),
                            fonts.clone(),
                        ));
                    }
                    overlay.merge(preview_overlay(
                        overlays.measurement.as_ref(),
                        document,
                        overlays.visibility.snap_hints,
                        &preview_options,
                    ));
                    if let Some(preview) = overlays.draw_preview.as_ref() {
                        overlay.merge(draw_preview_overlay(
                            preview,
                            document,
                            overlays.visibility.snap_hints,
                            &preview_options,
                        ));
                    }
                    // The live box-selection rubber band is gesture feedback, not
                    // a selection tint: it is drawn whenever the host feeds it,
                    // independently of `visibility.selection_highlight`.
                    if let Some(selection_box) = overlays.selection_box.as_ref() {
                        overlay.merge(box_selection_overlay(selection_box, document));
                    }
                    // Resolved object-snap hint markers are a separate concept
                    // from the renderer-owned pointer cursor: distinct shapes
                    // encoding the snap kind, at their own draw order. Only
                    // built when the host fed hints in *and* the overlay flag is
                    // on; otherwise no batch, never an empty fabricated one.
                    if overlays.visibility.snap_hints && !overlays.snap_hints_input.is_empty() {
                        overlay.merge(snap_hint_overlay(
                            &overlays.snap_hints_input,
                            document,
                            &preview_options,
                        ));
                    }
                }
                let delta = Arc::new(SceneDelta {
                    stamp: stamp.clone(),
                    added: overlay.batches,
                    images: vec![],
                    masks: vec![],
                });
                (delta, overlay.diagnostics, overlay.completeness)
            } else {
                self.visual_result()
            };

        // Entity-level flags are resolved separately from the overlay batches, so
        // an entity-only selection change republishes the flags without touching
        // the overlay delta (the same `Arc` is reused) or the base. The actual
        // resolution lives in `refresh_flags_only` — the **single** flags truth,
        // shared with the engine's synchronous flags publication and its
        // publication-boundary race guard. `base_changed` forces a re-resolution
        // because a new base can change what a ref resolves to (for example a
        // hidden layer).
        if flags_changed || self.entity_flags.is_none() {
            self.refresh_flags(doc, document, overlays, &next_retired, flags_changed);
        }
        let entity_flags = self.entity_flags.clone().unwrap_or_default();
        let flags_diagnostics = self.flags_diagnostics.clone().unwrap_or_default();
        let flags_completeness = self
            .flags_completeness
            .clone()
            .unwrap_or(cad_domain::Completeness::Complete);

        self.revision += 1;
        if let Some((positions, style)) = staged_points {
            self.point_markers = positions;
            self.point_display_style = style;
        }
        self.base_revision = next_base;
        if base_changed {
            self.base_fonts = fonts.clone();
            self.base_vendor = self.vendor.clone();
            self.model_max_order = base_model_max_order;
        }
        if base_changed || retire_taken || update_taken {
            // A retire or an in-place update does not rebuild the base, but the
            // published snapshot must still advance: the next receipt is bound to
            // this new `Arc`.
            self.published_drawing = self
                .shared_document
                .as_ref()
                .filter(|(shared, _)| doc.is_some_and(|db| std::ptr::eq(shared.as_ref(), db)))
                .map(|(shared, _)| shared.clone());
        }
        self.base_append = next_append.clone();
        self.retired = next_retired;
        self.version = version;
        self.visual_version = Some(visual_version);
        self.flags_version = Some(flags_version);
        self.base = Some(base.clone());
        self.entity_batches = next_entity_batches;
        self.visual_overlay = Some(visual_delta.clone());
        self.visual_diagnostics = Some(visual_diagnostics.clone());
        self.visual_completeness = Some(visual_completeness.clone());
        self.entity_flags = Some(entity_flags.clone());
        self.flags_diagnostics = Some(flags_diagnostics.clone());
        self.flags_completeness = Some(flags_completeness.clone());
        let mut highlight_diagnostics = visual_diagnostics;
        highlight_diagnostics.extend(flags_diagnostics);
        self.ready = Some(PreparedScene {
            revision: self.revision,
            base_revision: next_base,
            flags_revision: self.flags_revision,
            base,
            base_append: next_append,
            overwrites,
            highlight: visual_delta,
            entity_flags,
            highlight_diagnostics,
            highlight_completeness: visual_completeness.combine(flags_completeness),
            images: self.images.clone(),
        });
        Ok(())
    }

    /// The cached transient overlay batches plus their diagnostics/completeness.
    fn visual_result(
        &self,
    ) -> (
        Arc<SceneDelta>,
        Vec<cad_domain::Diagnostic>,
        cad_domain::Completeness,
    ) {
        match (
            &self.visual_overlay,
            &self.visual_diagnostics,
            &self.visual_completeness,
        ) {
            (Some(delta), Some(diagnostics), Some(completeness)) => {
                (delta.clone(), diagnostics.clone(), completeness.clone())
            }
            (Some(delta), _, _) => (
                delta.clone(),
                Vec::new(),
                cad_domain::Completeness::Complete,
            ),
            (None, _, _) => (
                Arc::new(SceneDelta {
                    stamp: TaskStamp::new(DocumentId(0), 0),
                    added: Vec::new(),
                    images: Vec::new(),
                    masks: Vec::new(),
                }),
                Vec::new(),
                cad_domain::Completeness::Complete,
            ),
        }
    }
}
