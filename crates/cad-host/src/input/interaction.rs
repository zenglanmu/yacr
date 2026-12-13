//! Interaction request dispatch and coordinate conversion.
use super::*;

mod arms;
mod prompt;
mod select;

/// Which derived shell state one interaction invalidates.
///
/// `Overlay` is the hover case: a hovered entity only tints the renderer's
/// flags input, which `sync_render` refreshes on every dispatch anyway, so no
/// published state (`HostState`/`NavigationState`) changes and a mere cursor
/// move schedules no host update.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DirtyScope {
    /// Only the transient render overlay inputs change.
    Overlay,
    /// Only the navigation/camera view state changes.
    Navigation,
    /// Every derived shell state changes.
    Full,
}
/// How a dispatched request returns to [`HostCore::dispatch_interaction`].
pub(super) enum Dispatch {
    /// The request completed its own publication; return it directly.
    Early(InteractionOutcome),
    /// Run the shared dirty-scope publication tail with this outcome.
    Handled(InteractionOutcome),
}

impl HostCore {
    fn world_point(&self, input: PointInput) -> CadResult<Point3> {
        match input.validate()? {
            PointInput::World(point) => Ok(point),
            PointInput::CanvasLocal {
                logical_position,
                metrics_revision,
            } => {
                self.metrics()?;
                if metrics_revision != self.metrics_revision.get() {
                    return Err(CadError::InvalidInput(
                        "stale canvas metrics revision".into(),
                    ));
                }
                let c = self.controller.borrow();
                let viewport = c
                    .application
                    .workspace
                    .viewports
                    .get(&c.viewport_id)
                    .ok_or(CadError::Cancelled)?;
                cad_app::input::ViewMetrics::new(self.canvas_metrics.get(), viewport)
                    .surface_to_world(logical_position)
                    .ok_or_else(|| {
                        CadError::InvalidInput("canvas point is outside the viewport".into())
                    })
            }
        }
    }

    /// Resolve a cursor-bearing request to canvas-local logical coordinates, for
    /// the pointer-cursor overlay input.
    ///
    /// Mirrors `world_point`/`hover_logical`: a canvas-local point is used as-is
    /// after its metrics revision is validated, and a world point is projected
    /// through the active camera. Only used to remember where the pointer is for
    /// the crosshair; the interaction itself still runs its own resolution.
    fn cursor_logical_of(&self, input: PointInput) -> CadResult<[f64; 2]> {
        match input.validate()? {
            PointInput::CanvasLocal {
                logical_position,
                metrics_revision,
            } => {
                self.metrics()?;
                if metrics_revision != self.metrics_revision.get() {
                    return Err(CadError::InvalidInput(
                        "stale canvas metrics revision".into(),
                    ));
                }
                Ok(logical_position)
            }
            PointInput::World(point) => {
                let c = self.controller.borrow();
                let viewport = c
                    .application
                    .workspace
                    .viewports
                    .get(&c.viewport_id)
                    .ok_or(CadError::Cancelled)?;
                viewport
                    .camera
                    .world_to_screen(point, viewport.logical_size)
                    .ok_or_else(|| CadError::InvalidInput("world point cannot be projected".into()))
            }
        }
    }

    pub(crate) fn dispatch_interaction(
        &self,
        request: InteractionRequest,
    ) -> CadResult<InteractionOutcome> {
        request.validate()?;
        // Pointer and scroll are navigation-only: they must not force a full
        // state re-query. A hover-only `MoveCursor` and a `ClearCursor` with no
        // active capture are overlay-only for the same reason (both demote to
        // `DirtyScope::Overlay` inside their arms); every other interaction
        // changes derived shell state.
        let mut scope = match &request {
            InteractionRequest::Pointer { .. }
            | InteractionRequest::Scroll { .. }
            | InteractionRequest::Pinch { .. } => DirtyScope::Navigation,
            _ => DirtyScope::Full,
        };
        // A pending plugin prompt owns the prompt-bearing inputs: it is answered
        // here, **before** the tool state machine, and the shared publication tail
        // below still runs (a selection prompt publishes a selection).
        // A pending plugin prompt owns the prompt-bearing inputs: it is
        // answered here, **before** the tool state machine, and the derived
        // state is published exactly like the normal path's full-dirty tail
        // (a selection prompt publishes a selection).
        if let Some(outcome) = self.resolve_api_prompt(&request)? {
            self.full_dirty.set(true);
            self.navigation_dirty.set(true);
            if let Err(error) = self.sync_render() {
                self.note_post_commit_error(&error);
            }
            return Ok(outcome);
        }
        let outcome = match self.dispatch_request(request, &mut scope)? {
            Dispatch::Early(outcome) => return Ok(outcome),
            Dispatch::Handled(outcome) => outcome,
        };
        match scope {
            DirtyScope::Overlay => {}
            DirtyScope::Navigation => self.navigation_dirty.set(true),
            DirtyScope::Full => {
                self.full_dirty.set(true);
                self.navigation_dirty.set(true);
            }
        }
        // Post-business render sync: an error is an explicit diagnostic, never a
        // reclassification of a successful interaction.
        if let Err(error) = self.sync_render() {
            self.note_post_commit_error(&error);
        }
        Ok(outcome)
    }

    pub(super) fn confirm_tool(&self) -> CadResult<InteractionOutcome> {
        // A point-capturing edit started with nothing selected is in AutoCAD's
        // "Select objects" phase. Enter **ends that phase** — the next click is
        // the command's first point — instead of confirming an operation that
        // would act on an empty selection. Zero-point pre-selection kinds
        // (HATCH/DIVIDE/…) return `false` here and confirm as before.
        if self.controller.borrow_mut().session.finish_preselection() {
            self.pending_edit.borrow_mut().take();
            #[cfg(test)]
            self.last_edit_receipt_for_test.set(false);
            self.full_dirty.set(true);
            if let Err(error) = self.sync_render() {
                self.note_post_commit_error(&error);
            }
            return Ok(InteractionOutcome::SelectionUpdated);
        }
        // HostController remains the sole transaction/history funnel. Draw
        // capture is cleared only after successful confirmation.
        let measuring = matches!(
            &self.controller.borrow().session.tool,
            ToolState::Measuring(_)
        );
        // A confirm that does not produce an admitted edit must not leave a
        // receipt from an earlier confirmation behind.
        self.pending_edit.borrow_mut().take();
        #[cfg(test)]
        self.last_edit_receipt_for_test.set(false);
        let mut edit = None;
        if measuring {
            self.immediate_command(CommandId::ConfirmMeasurement, CommandPayload::None)?;
        } else {
            // The draw confirmation is a real App command; collect its single
            // trace and surface an inner command failure explicitly (the
            // capture is preserved by `confirm_draw_traced`). The trusted funnel
            // also binds an optional incremental-display receipt to its own
            // before/after database snapshots.
            let (traced, receipt) = self
                .controller
                .borrow_mut()
                .confirm_draw_traced_with_edit()?;
            edit = receipt;
            self.pending_trace.borrow_mut().extend(traced.commands);
            traced.result?;
        }
        *self.pending_edit.borrow_mut() = edit.clone();
        #[cfg(test)]
        self.last_edit_receipt_for_test.set(edit.is_some());
        self.full_dirty.set(true);
        // A draw tool may have created the drawing's first text (a dimension's
        // measurement): install its fallback engine before the rebuild, so the
        // new text is shaped rather than silently left unshaped.
        if let Err(error) = self.ensure_fonts_for_text() {
            self.note_post_commit_error(&error);
        }
        let edit = self.pending_edit.borrow_mut().take();
        if let Err(error) = self.sync_render_with_edit(edit.as_ref()) {
            self.note_post_commit_error(&error);
        }
        Ok(InteractionOutcome::Confirmed)
    }

    // `begin_solid_face_tool` lives in `input/solid_face.rs`; the BeginDraw
    // call site above reaches it through the same `impl HostCore`.
}
