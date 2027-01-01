// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
//! Interaction request arms and STRETCH ring closure.

use super::*;
use cad_app::interaction::{PinchPhase, PointerPhase};

impl HostCore {
    /// Dispatch one request to its arm, mutating the derived-state scope when
    /// the arm's effect is navigation-only or overlay-only.
    pub(super) fn dispatch_request(
        &self,
        request: InteractionRequest,
        scope: &mut DirtyScope,
    ) -> CadResult<Dispatch> {
        let outcome = match request {
            InteractionRequest::BeginDraw(kind) => {
                // A new capture starts with no sticky face.
                self.clear_face_inference();
                // CHAMFEREDGE refuses **at tool start**, before any click: a
                // carrier without a modeler and a selection that is not exactly
                // one addressable exact solid are both named here, so no pick is
                // silently consumed by a capture that can never commit.
                if matches!(
                    kind,
                    cad_app::DrawToolKind::ChamferEdge
                        | cad_app::DrawToolKind::FilletEdge
                        | cad_app::DrawToolKind::PressPull
                ) {
                    self.begin_solid_face_tool(kind)?;
                } else {
                    self.controller.borrow_mut().begin_draw_tool(kind)?;
                }
                // A capture owns the pointer: any live box gesture ends with it,
                // so no frozen band survives and no refused `SelectInBox` is
                // dispatched on release (ADR 0014 B.6).
                self.clear_box_gesture();
                self.clear_hover();
                InteractionOutcome::ToolStarted
            }
            InteractionRequest::BeginMeasurement(kind) => {
                self.controller
                    .borrow_mut()
                    .session
                    .begin_measurement(kind)?;
                self.clear_box_gesture();
                self.clear_hover();
                InteractionOutcome::ToolStarted
            }
            InteractionRequest::SetMeasurementKind(kind) => {
                self.controller
                    .borrow_mut()
                    .session
                    .set_measurement_kind(kind)?;
                InteractionOutcome::SelectionKindChanged
            }
            // A retained session tool parameter changed (ADR 0016 decision A). The
            // session validates the parameter's own range/kind and refuses out of
            // range; the outcome reuses `SelectionKindChanged` — the existing "a
            // retained tool/parameter choice changed" result — rather than widening
            // the frozen `InteractionOutcome` enum for one parameter.
            InteractionRequest::SetToolParameter { parameter, value } => {
                self.controller
                    .borrow_mut()
                    .session
                    .set_tool_parameter(parameter, value)?;
                InteractionOutcome::SelectionKindChanged
            }
            // HATCH *Pick points* creation-time boundary options: the session
            // applies the option from its own current selection (no ref list
            // travels on the request). Capture state only — no document write.
            InteractionRequest::SetHatchPickOption(option) => {
                self.controller
                    .borrow_mut()
                    .session
                    .apply_hatch_pick_option(option)?;
                InteractionOutcome::SelectionKindChanged
            }
            // The terminal text of a text tool (ADR 0019 decision A.1). It is
            // stored first (the session validates state/emptiness/length and
            // refuses by name), then the command is completed **immediately**:
            // text is the last step, so a second `Confirm` would be ambiguous and
            // is refused while the prompt is open.
            InteractionRequest::SetToolText { text } => {
                self.controller.borrow_mut().session.set_tool_text(&text)?;
                return self.confirm_tool().map(Dispatch::Early);
            }
            // The panel edit path (ADR 0020 amendment B): the host resolves the
            // **current single selection** itself (no id travels) and validates
            // it at apply time. Refusals are named and open no transaction; a
            // successful edit is one transaction / one undo step, and the tail
            // below republishes the derived state (including `selection.text`).
            InteractionRequest::SetSelectedText { text } => {
                self.controller.borrow_mut().set_selected_text(&text)?;
                InteractionOutcome::Confirmed
            }
            // The properties-panel write path: like the text field, the host
            // resolves its own current selection at apply time (no id travels).
            // Refusals are named and open no transaction; a successful edit is
            // one transaction / one undo step, and the tail below republishes the
            // derived state (properties rows, selection, undo availability).
            InteractionRequest::SetSelectedProperty { key, value } => {
                self.controller
                    .borrow_mut()
                    .set_selection_property(&key, &value)?;
                InteractionOutcome::Confirmed
            }
            // The first `Esc`: a focus-only change that never cancels the tool
            // (ADR 0019 decision A.1). `Cancel` remains the second `Esc` and is
            // the only request that resets the tool.
            InteractionRequest::DismissTextFocus => {
                self.controller.borrow().session.dismiss_text_focus()?;
                InteractionOutcome::TextFocusDismissed
            }
            InteractionRequest::BeginPan => {
                self.controller.borrow_mut().session.begin_pan();
                // A modal pan owns the pointer: end any live box gesture.
                self.clear_box_gesture();
                self.clear_hover();
                InteractionOutcome::PanStarted
            }
            InteractionRequest::ClearCursor => {
                self.controller.borrow_mut().session.clear_cursor();
                // The pointer is off the surface: forget its position so the
                // crosshair overlay is not left at a stale spot.
                self.cursor_logical.set(None);
                // The UI reports "no cursor on the surface" through this request:
                // the hover it produced must not survive it, and neither may the
                // capture candidate resolved at that departed cursor position
                // (otherwise a TRIM/EXTEND tint stays painted with no pointer).
                self.controller
                    .borrow_mut()
                    .session
                    .set_draw_candidate(None);
                self.clear_hover();
                // Clearing a *capture's* cursor changes the published
                // `draw_preview`/`measurement_preview` inside `HostState`, so a
                // capture keeps the full rebuild. Without a capture this only
                // clears the transient hover overlay, which `sync_render`
                // republishes anyway, so it is overlay-only exactly like the
                // hover `MoveCursor` (ADR-0012 §10 S2): leaving the surface
                // schedules no O(layers+entities) host-state rebuild.
                if !self.capturing() {
                    *scope = DirtyScope::Overlay;
                }
                InteractionOutcome::CursorCleared
            }
            InteractionRequest::RepeatPressPull { point } => {
                self.repeat_press_pull(point)?;
                *scope = DirtyScope::Full;
                InteractionOutcome::Confirmed
            }
            InteractionRequest::CapturePoint(point) => {
                // CHAMFEREDGE/FILLETEDGE/PRESSPULL capture **pixel** picks: each
                // seed is the hit point the pick funnel resolved, never a
                // work-plane projection (which would hard-stamp a fabricated `z`
                // in a 3D view). CHAMFEREDGE/FILLETEDGE accept repeated picks
                // (Round 61 multi-edge) until Enter; PRESSPULL's one pick makes
                // the next click a ready refusal. This branch precedes
                // `world_point` on purpose.
                if matches!(
                    self.controller.borrow().session.draw_kind(),
                    Some(
                        cad_app::DrawToolKind::ChamferEdge
                            | cad_app::DrawToolKind::FilletEdge
                            | cad_app::DrawToolKind::PressPull
                    )
                ) {
                    // The one-pick PRESSPULL capture is complete after its pick;
                    // name the real state instead of letting the click run a
                    // whole pixel pick only to be refused ("that step takes no
                    // entity pick"). The exact sentence
                    // `DrawTool::push_point_checked` uses for a completed
                    // fixed-arity pick capture. The multi-edge pair stays an
                    // entity-pick capture and is never refused here.
                    if !self.controller.borrow().session.draw_accepts_entity_pick() {
                        let kind = self
                            .controller
                            .borrow()
                            .session
                            .draw_kind()
                            .expect("the face-pick capture kind");
                        return Err(CadError::InvalidInput(format!(
                            "draw kind '{}' is ready; press Enter to confirm",
                            kind.key()
                        )));
                    }
                    let kind = self
                        .controller
                        .borrow()
                        .session
                        .draw_kind()
                        .expect("the face-pick capture kind");
                    self.capture_solid_face_pick(point, kind)?;
                    InteractionOutcome::PointCaptured
                } else {
                    // A world point outside the viewport has no screen position;
                    // it keeps the exact capture path (no face inference).
                    let logical = self.select_logical(point).ok();
                    let point = self.world_point(point)?;
                    // Concept-domain face inference: a click over a mesh face lands
                    // on that face's plane, and later points stay on it until the
                    // cursor is over another face (sticky "on face").
                    let point = match logical {
                        Some(logical) => self.face_inference_point(logical, point)?,
                        None => point,
                    };
                    // AutoCAD's "click the first vertex to close the ring" rule for a
                    // crossing polygon: the click that lands on the first vertex is the
                    // close, not another vertex. The aperture is the same pick box every
                    // other pick uses, and the ring itself is validated by the capture
                    // (a refused close leaves it open and changes nothing).
                    if self.close_stretch_ring_at(point)? {
                        // The ring closed on this click: that is capture state (no
                        // command ran), so only the derived tool state is republished.
                        self.full_dirty.set(true);
                        InteractionOutcome::PointCaptured
                    } else {
                        let auto_ready = self.controller.borrow_mut().capture_tool_point(point)?;
                        if auto_ready {
                            return self.confirm_tool().map(Dispatch::Early);
                        }
                        InteractionOutcome::PointCaptured
                    }
                }
            }
            InteractionRequest::MoveCursor(point) => {
                // Remember where the pointer is for the renderer's cursor
                // crosshair overlay (both the capture and the hover branch below
                // keep the same logical position). Best-effort: the interaction
                // still runs its own resolution and reports its own error.
                let logical = self.cursor_logical_of(point).ok();
                if self.capturing() {
                    // CHAMFEREDGE's seed is a pixel pick hit point; there is no
                    // work-plane point to move. This request is demoted to the
                    // suppressed-hover path (the drawing tool owns the pointer,
                    // so no pick and no tint run) instead of feeding a fabricated
                    // `z` into the tool cursor. No highlight exists to promise.
                    if matches!(
                        self.controller.borrow().session.draw_kind(),
                        Some(
                            cad_app::DrawToolKind::ChamferEdge
                                | cad_app::DrawToolKind::FilletEdge
                                | cad_app::DrawToolKind::PressPull
                        )
                    ) {
                        *scope = DirtyScope::Overlay;
                        self.resolve_hover(point)?;
                    } else {
                        // A draw/measurement capture owns the cursor: this is the
                        // tool preview cursor. A drawing capture in the concept
                        // domain previews on the inferred face too, so the rubber
                        // band and the committed point agree.
                        let point = self.world_point(point)?;
                        let point = match logical {
                            Some(logical) => self.face_inference_point(logical, point)?,
                            None => point,
                        };
                        self.controller.borrow_mut().move_tool_cursor(point)?;
                        // The capture, not the pointer, decides what is highlighted.
                        self.clear_hover();
                    }
                    // A tool now owns the pointer: the old selection-cycling
                    // step belongs to the interrupted overlay, never to the
                    // capture that replaced it.
                    self.clear_selection_cycle();
                } else {
                    // Without a capture the same request is the hover probe
                    // (ADR-0012 §10 S2): it only refreshes the flags overlay.
                    *scope = DirtyScope::Overlay;
                    self.resolve_hover(point)?;
                }
                if let Some(logical) = logical {
                    self.cursor_logical.set(Some(logical));
                    // A cycling step only describes the overlap under its own
                    // pickbox: moving the live cursor outside that aperture
                    // forgets the step so the status/list stop reporting a
                    // stale index and the next step restarts at candidate 1.
                    self.clear_selection_cycle_outside_aperture(logical);
                }
                InteractionOutcome::CursorMoved
            }
            InteractionRequest::Confirm => {
                // `Space`/`Enter` while a grip is hot is the **mode cycle** of the
                // documented `Stretch → Move → Rotate → Scale → Mirror` order, not
                // a tool confirm: the session (`cad_app::grips::GripSession`) owns
                // its own mode, and copying it is a pure state step — no command,
                // no transaction, no undo entry, and no command trace.
                //
                // An **active capture keeps `Confirm`**: a click on a ribbon tool
                // while a handle is hot starts a tool, and its `Enter` must confirm
                // that tool rather than silently cycling a mode. Only an idle or
                // selecting session (the states a grip can be hot in) reaches the
                // cycle, which is the same gate the arming path uses.
                let no_capture = {
                    let c = self.controller.borrow();
                    matches!(&c.session.tool, ToolState::Idle | ToolState::Selecting)
                };
                if no_capture && self.cycle_grip_mode() {
                    *scope = DirtyScope::Overlay;
                    return Ok(Dispatch::Early(InteractionOutcome::SelectionKindChanged));
                }
                // ADR 0019 decision A.1/F.3: while a text tool's prompt is open,
                // `Confirm` must never complete the command without text — the
                // terminal step is `SetToolText`. A named refusal, no transaction.
                if self.controller.borrow().session.draw_awaiting_text() {
                    return Err(CadError::InvalidInput(
                        "tool.awaiting_text: the active tool needs its text; type it and press \
                     Enter to submit (Esc dismisses the prompt, Esc again cancels)"
                            .into(),
                    ));
                }
                // A STRETCH polygon capture closes its crossing-window ring on
                // `Confirm` instead of committing: the window is not defined until
                // the ring is closed, so the same key advances the capture. A ring
                // that is still too small is refused by name (no transaction).
                if matches!(
                    self.controller.borrow().session.draw_window_step(),
                    Some(cad_app::StretchWindowStep::PolygonVertex)
                ) {
                    self.controller
                        .borrow_mut()
                        .session
                        .close_draw_window_ring()?;
                    self.full_dirty.set(true);
                    self.navigation_dirty.set(true);
                    if let Err(error) = self.sync_render() {
                        self.note_post_commit_error(&error);
                    }
                    return Ok(Dispatch::Early(InteractionOutcome::PointCaptured));
                }
                return self.confirm_tool().map(Dispatch::Early);
            }
            InteractionRequest::Cancel => {
                // The **first** `Esc` while a grip is hot only ends the session
                // (hot handles, mode, Copy and a picked base point are dropped);
                // it neither cancels the tool nor touches what was already
                // committed — each commit was its own transaction, so those edits
                // are ordinary undo entries and survive. The **second** `Esc` is
                // the ordinary cancel below.
                //
                // An **active capture keeps the cancel**: a tool can be started
                // while a handle is hot, and its `Esc` must cancel that tool (the
                // ordinary path also drops the session, so nothing is left hot).
                let no_capture = {
                    let c = self.controller.borrow();
                    matches!(&c.session.tool, ToolState::Idle | ToolState::Selecting)
                };
                if no_capture && self.grip_session_active() {
                    self.reset_grip_gesture();
                    *scope = DirtyScope::Overlay;
                    return Ok(Dispatch::Early(InteractionOutcome::Cancelled));
                }
                self.clear_face_inference();
                self.controller.borrow_mut().cancel_tool()?;
                self.render.set_draw_preview(None);
                self.render.set_measurement_preview(None);
                self.clear_hover();
                // Esc ends any live selection-cycling step: the candidate index
                // belongs to the interrupted overlay, never to the next one.
                self.clear_selection_cycle();
                // An armed grip drag is dropped, never committed: nothing was
                // written before the release, so a cancel is a pure state drop.
                // A pending click-suppression latch belongs to the interrupted
                // gesture and dies with it.
                self.reset_grip_gesture();
                InteractionOutcome::Cancelled
            }
            // Shift+Space: step to the next real candidate of the overlap stack at
            // the live cursor. The host resolves the stack itself (no list travels
            // on the wire) and selects through the ordinary SELECT command.
            InteractionRequest::CycleSelection => {
                self.cycle_selection()?;
                InteractionOutcome::SelectionUpdated
            }
            InteractionRequest::SelectAt { point, mode } => {
                self.metrics()?;
                let point = match point {
                    PointInput::CanvasLocal {
                        logical_position,
                        metrics_revision,
                    } => {
                        if metrics_revision != self.metrics_revision.get() {
                            return Err(CadError::InvalidInput(
                                "stale canvas metrics revision".into(),
                            ));
                        }
                        logical_position
                    }
                    PointInput::World(point) => {
                        let c = self.controller.borrow();
                        let vp = c
                            .application
                            .workspace
                            .viewports
                            .get(&c.viewport_id)
                            .ok_or(CadError::Cancelled)?;
                        vp.camera
                            .world_to_screen(point, vp.logical_size)
                            .ok_or_else(|| {
                                CadError::InvalidInput("world point cannot be projected".into())
                            })?
                    }
                };
                self.select_at_mode(point, mode)?;
                // A click always takes `candidates[0]` (today's single-hit
                // behaviour), so it ends the cycling step instead of leaving an
                // index that no longer names what is selected.
                self.clear_selection_cycle();
                InteractionOutcome::SelectionUpdated
            }
            InteractionRequest::Pointer {
                id,
                kind,
                phase,
                button,
                position,
                modifiers,
            } => {
                // A grip drag owns the frame as an overlay-only change: the moved
                // marker **is** the preview, so a press/move/release of a handle
                // publishes no navigation delta (the camera did not move). The
                // release commit runs through the ordinary command funnel and
                // marks the derived state dirty there, exactly like any other
                // write.
                let grip_before = self.grip_drag_active();
                let lasso_before = self.navigation.lasso_gesture.borrow().is_some();
                let freehand_before = self.navigation.freehand_gesture.borrow().is_some();
                if let Err(error) = self.pointer(id, kind, phase, button, position, modifiers) {
                    // A stale/invalid coordinate refuses the request before its
                    // phase runs; a refusal of an `Up`/`Cancel` must still clear
                    // the pointer life, exactly as the queue path's stale
                    // handling does, so no `active`/`button`/box state dangles.
                    if matches!(phase, PointerPhase::Up | PointerPhase::Cancel) {
                        self.clear_pointer_life(id);
                    }
                    return Err(error);
                }
                // A lasso gesture feeds the active STRETCH capture, so the published
                // tool state really changes (the ring a release hands over, or the
                // waiting state a cancel restores) and the dispatch keeps its
                // full rebuild. A grip drag stays overlay-only: the moved marker is
                // itself the preview and no camera or tool state changed.
                if freehand_before
                    || self.navigation.freehand_gesture.borrow().is_some()
                    || lasso_before
                    || self.navigation.lasso_gesture.borrow().is_some()
                {
                    *scope = DirtyScope::Full;
                } else if grip_before || self.grip_drag_active() {
                    *scope = DirtyScope::Overlay;
                }
                InteractionOutcome::PointerObserved
            }
            InteractionRequest::Scroll {
                delta_logical,
                position,
                ..
            } => {
                self.metrics()?;
                let point = match position {
                    PointInput::CanvasLocal {
                        logical_position,
                        metrics_revision,
                    } if metrics_revision == self.metrics_revision.get() => logical_position,
                    PointInput::CanvasLocal { .. } => {
                        return Err(CadError::InvalidInput(
                            "stale canvas metrics revision".into(),
                        ))
                    }
                    PointInput::World(point) => {
                        let c = self.controller.borrow();
                        let vp = c
                            .application
                            .workspace
                            .viewports
                            .get(&c.viewport_id)
                            .ok_or(CadError::Cancelled)?;
                        vp.camera
                            .world_to_screen(point, vp.logical_size)
                            .ok_or_else(|| {
                                CadError::InvalidInput("world point cannot be projected".into())
                            })?
                    }
                };
                // A wheel notch is **continuous** navigation: it runs the same
                // `ZoomAt` command but must not record a `ZOOM PREVIOUS` step.
                //
                // `ZOOMWHEEL`: 0 (default) zooms in on a positive host delta
                // (wheel forward), 1 reverses the direction. The setting is a
                // persisted registry-style preference mirrored into the session;
                // read per notch so a write is live on the next scroll.
                self.controller.borrow_mut().close_navigation_gesture();
                let scroll = if self.zoom_wheel() {
                    -delta_logical[1]
                } else {
                    delta_logical[1]
                };
                self.zoom_continuously((1.0 + scroll * 0.0015).clamp(0.2, 5.0), point)?;
                InteractionOutcome::ScrollObserved
            }
            // Two-finger pinch: a navigation takeover, never a capture and never a
            // box selection. The order is fixed by the contract: cancel the active
            // tool (a pinch must not leave a half-captured command armed), then pan
            // by the midpoint delta and zoom by the incremental multiplier about
            // the midpoint. Both reuse the existing navigation helpers
            // (`pan_by_logical_delta` / `zoom_continuously`).
            //
            // `phase` is the optional gesture boundary from the frontend
            // (`begin`/`update`/`end`; `None` = the legacy stateless pinch):
            // * bracketed: one `VIEWBACK`/`VIEWFORWARD` step per gesture — the
            //   first real camera change records the pre-gesture view, later
            //   samples merge, and `end` closes the step without moving;
            // * omitted: the old stateless rule (no history step at all), so an
            //   old frontend/host keeps its exact behaviour.
            InteractionRequest::Pinch {
                position,
                delta_logical,
                scale,
                phase,
            } => {
                // `validate()` already refused these, but the check is repeated at
                // the point of use so no future caller can bypass it and drive the
                // camera with a non-finite/zero/negative factor.
                if !scale.is_finite() || scale <= 0.0 {
                    return Err(CadError::InvalidInput(
                        "pinch scale must be finite and greater than zero".into(),
                    ));
                }
                if !delta_logical.iter().all(|value| value.is_finite()) {
                    return Err(CadError::InvalidInput("pinch delta must be finite".into()));
                }
                // Terminal frame: close the gesture's history segment and never
                // touch the camera (delta and scale are ignored, like the
                // `cad_orbit` End frame). No tool is cancelled here; a separate
                // `pointer_cancel` already ends the run too, and an end with no
                // open run is an idempotent no-op.
                if phase == Some(PinchPhase::End) {
                    self.controller.borrow_mut().end_navigation_gesture();
                    return Ok(Dispatch::Handled(InteractionOutcome::PinchObserved));
                }
                let point = self.cursor_logical_of(position)?;
                // Whatever the gesture would otherwise win (box, grip drag, armed
                // `ZOOM WINDOW`), navigation wins: the pinch is the recorded
                // multi-contact takeover, made explicit instead of a second touch
                // contact. A tool that was active is cancelled, never committed.
                let tool_was_active =
                    !matches!(self.controller.borrow().session.tool, ToolState::Idle);
                self.clear_box_gesture();
                self.reset_grip_gesture();
                self.disarm_zoom_window();
                if phase.is_some() {
                    // Bracketed gesture: cancel the tool but keep the open
                    // gesture's markers so the next sample merges into the same
                    // history step.
                    self.controller
                        .borrow_mut()
                        .cancel_tool_keeping_navigation()?;
                } else {
                    // Legacy stateless pinch: the old takeover closes any run.
                    self.controller.borrow_mut().cancel_tool()?;
                }
                self.render.set_draw_preview(None);
                self.render.set_measurement_preview(None);
                self.clear_hover();
                if tool_was_active {
                    // The tool generation/previews changed: republish the derived
                    // state, not just the camera.
                    *scope = DirtyScope::Full;
                }
                self.cursor_logical.set(Some(point));
                match phase {
                    Some(PinchPhase::Begin) => {
                        self.controller.borrow_mut().begin_pinch_gesture();
                    }
                    Some(PinchPhase::Update) => {
                        self.controller.borrow_mut().continue_pinch_gesture();
                    }
                    // `End` returned above; `None` is the legacy path and must
                    // not open any gesture bracket.
                    Some(PinchPhase::End) | None => {}
                }
                let history_before = self.view_zoom_history_len();
                if delta_logical != [0.0, 0.0] {
                    self.pan_by_logical_delta(delta_logical)?;
                }
                // Legacy stateless pinch: drop the step the pan half just
                // recorded (the zoom half drops its own inside
                // `zoom_continuously`), so an unbracketed pinch records no
                // history. A bracketed gesture keeps it: the bracket is the one
                // step.
                if phase.is_none() && self.view_zoom_history_len() > history_before {
                    let mut c = self.controller.borrow_mut();
                    let id = c.viewport_id;
                    if let Some(viewport) = c.application.workspace.viewports.get_mut(&id) {
                        viewport.discard_last_view_snapshot();
                    }
                }
                if scale != 1.0 {
                    self.zoom_continuously(scale, point)?;
                }
                InteractionOutcome::PinchObserved
            }
        };
        Ok(Dispatch::Handled(outcome))
    }
}
