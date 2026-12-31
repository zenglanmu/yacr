#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    pub(crate) fn pointer(
        &self,
        id: PointerId,
        kind: PointerKind,
        phase: PointerPhase,
        button: Option<PointerButton>,
        position: PointInput,
        modifiers: Modifiers,
    ) -> CadResult<()> {
        let point = self.pointer_logical(position)?;
        // The renderer's cursor crosshair follows the pointer: remember its
        // logical position on every real phase. A cancel carries no coordinates
        // (the typed request zero-fills them), so it never sets a position.
        if !matches!(phase, PointerPhase::Cancel) {
            self.cursor_logical.set(Some(point));
        }
        match phase {
            PointerPhase::Down => self.pointer_down(id, kind, button, point, modifiers),
            PointerPhase::Move => self.pointer_move(id, button, point),
            PointerPhase::Up => self.pointer_up(id, point, modifiers),
            PointerPhase::Cancel => self.pointer_cancel(id),
        }
    }

    /// Resolve a pointer position to canvas-local logical coordinates.
    ///
    /// A UI delivers canvas-local logical positions tagged with the metrics
    /// revision it observed; a world point is accepted and projected only for a
    /// host that supplies one directly.
    fn pointer_logical(&self, position: PointInput) -> CadResult<[f64; 2]> {
        match position {
            PointInput::CanvasLocal {
                logical_position,
                metrics_revision,
            } => {
                if metrics_revision != self.metrics_revision.get() {
                    return Err(CadError::InvalidInput(
                        "stale canvas metrics revision".into(),
                    ));
                }
                if !logical_position.iter().copied().all(f64::is_finite) {
                    return Err(CadError::InvalidInput(
                        "pointer position must be finite".into(),
                    ));
                }
                Ok(logical_position)
            }
            PointInput::World(world) => {
                let c = self.controller.borrow();
                let viewport = c
                    .application
                    .workspace
                    .viewports
                    .get(&c.viewport_id)
                    .ok_or(CadError::Cancelled)?;
                viewport
                    .camera
                    .world_to_screen(world, viewport.logical_size)
                    .ok_or_else(|| CadError::InvalidInput("world point cannot be projected".into()))
            }
        }
    }

    fn pointer_down(
        &self,
        id: PointerId,
        kind: PointerKind,
        button: Option<PointerButton>,
        point: [f64; 2],
        modifiers: Modifiers,
    ) -> CadResult<()> {
        // A press starts a gesture (pan/orbit/drag or a tap): hover must not
        // survive into it, and the tint is cleared before anything else.
        self.clear_hover();
        let mut active = self.navigation.active.borrow_mut();
        if active.contains(&id) {
            return Ok(());
        }
        active.push(id);
        let contacts = active.len();
        drop(active);
        if contacts == 1 {
            self.navigation.anchor.set(Some(point));
            self.navigation.last.set(Some(point));
            self.navigation.dragged.set(false);
            self.navigation.navigating.set(false);
            // A new press starts its own gesture: a bracketed pinch that never
            // saw its `end` (a dropped terminal frame) is closed here, so the
            // new drag can never merge into that segment. A legacy pan/orbit
            // run is left to the existing rule.
            self.controller.borrow_mut().close_navigation_gesture();
            // Remember the button, device and modifiers for the single-contact
            // gesture: the arbitration (box / orbit / pan) reads them, and the UI
            // reports no button change on a move. The device is recorded here
            // (absent on the wire ⇒ mouse) so a later move cannot change it
            // mid-gesture.
            self.navigation.button.set(button);
            self.navigation.contact_kind.set(Some(kind));
            self.navigation.press_modifiers.set(Some(modifiers));
            self.navigation.press_control.set(modifiers.control);
            *self.navigation.box_gesture.borrow_mut() = None;
            // A pending click-suppression latch belongs to the previous gesture:
            // its click never arrived (a drag emits no `SelectAt`), so it must
            // not swallow this gesture's click.
            self.navigation.suppress_click.set(false);
            // The press is the gesture arbiter: landing on a handle of the
            // selection arms a grip drag here — before the box/pan decisions in
            // `pointer_move` can claim the pointer — so every later phase only has
            // to ask whether a drag is armed. Primary button only: the session
            // emits `SelectAt` for the primary button alone, and a middle-button
            // press on a grip must stay a pan.
            if button == Some(PointerButton::Primary) {
                // A pending `Base point` pick owns this click: it must not arm a
                // drag, start a freehand/lasso stroke, or dismiss the hot session
                // as a press elsewhere normally would. The release commits the
                // picked point (`pointer_up`).
                if !self.grip_base_pick_pending() {
                    // A press that does **not** land on a handle ends a hot grip
                    // session: a new gesture elsewhere means the user moved on, so the
                    // mode state (and the base point it was measuring from) is dropped
                    // rather than surviving into a selection that no longer contains
                    // the hot handle. Nothing was written, so this is a pure drop.
                    //
                    // `Shift` with **no** open session keeps the ordinary
                    // selection semantics: it neither arms a grip drag nor opens
                    // a session; the selection click the chrome emits runs as
                    // before. With a session open, `Shift` + press on a handle
                    // arms the drag whose no-movement release toggles that handle
                    // in the hot set (`commit_grip_drag`).
                    let shift_keeps_selection = modifiers.shift && !self.grip_session_active();
                    if !shift_keeps_selection && !self.arm_grip_at(point) {
                        self.dismiss_grip_session();
                    }
                    // The FREEHAND tool's stroke claims the contact here, before any
                    // box/pan decision: the press starts the trace and the release
                    // hands it to the capture.
                    if self.freehand_waiting() {
                        *self.navigation.freehand_gesture.borrow_mut() =
                            Some(LassoGesture::new(point));
                    }
                    // A STRETCH crossing-window capture in lasso mode is waiting for
                    // its ring: the press starts the freehand trace (the release hands
                    // it over), so no box selection and no pan competes for it. This is
                    // the same single arbitration point the grip/box decision uses.
                    if self.stretch_lasso_waiting() {
                        *self.navigation.lasso_gesture.borrow_mut() =
                            Some(LassoGesture::new(point));
                    }
                }
            }
        } else {
            // Hard rule: multi-touch navigation replaces any active tool and
            // never commits a capture. It also takes over any single-contact box
            // gesture and any armed grip drag: the winner is navigation, never a
            // rubber band or a geometry edit.
            self.clear_box_gesture();
            self.clear_lasso_gesture();
            self.clear_freehand_gesture();
            self.cancel_grip_drag();
            self.disarm_zoom_window();
            self.controller.borrow_mut().cancel_tool()?;
            self.navigation.dragged.set(true);
            self.navigation.navigating.set(true);
            self.navigation.nav_last.set(Some(point));
            self.full_dirty.set(true);
        }
        Ok(())
    }

    fn pointer_move(
        &self,
        id: PointerId,
        button: Option<PointerButton>,
        point: [f64; 2],
    ) -> CadResult<()> {
        if !self.navigation.active.borrow().contains(&id) {
            // A move for a pointer that never went down (hover) is not a gesture.
            return Ok(());
        }
        // An armed grip drag owns the single contact for its whole life: it is
        // serviced **before** the capture / modal-pan / box early returns and
        // before the drag threshold, otherwise the stream would die on the first
        // move and the release would commit a stale target. No pan is emitted and
        // no box gesture starts while it is armed.
        if self.track_grip_drag(point) {
            return Ok(());
        }
        // A pending base-point pick consumes the pointer movement: no box, pan or
        // capture may start from the click that will become the base point.
        if self.grip_base_pick_pending() {
            return Ok(());
        }
        let contacts = self.navigation.active.borrow().len();
        if contacts >= 2 {
            self.clear_box_gesture();
            self.clear_lasso_gesture();
            self.clear_freehand_gesture();
            self.navigation.navigating.set(true);
            if let Some(last) = self.navigation.nav_last.get() {
                let delta = [point[0] - last[0], point[1] - last[1]];
                if delta != [0.0, 0.0] {
                    self.pan_by_logical_delta(delta)?;
                }
            }
            self.navigation.nav_last.set(Some(point));
            return Ok(());
        }
        // A live FREEHAND stroke owns the single contact for its whole life: it
        // belongs to the active freehand tool, so it is serviced before the
        // capture early return. Only the path grows; nothing is committed until
        // the release.
        if self.navigation.freehand_gesture.borrow().is_some() {
            self.track_freehand(point);
            return Ok(());
        }
        // A live lasso owns the single contact for its whole life: it belongs to
        // the active STRETCH capture, so it is serviced **before** the capture
        // early return (that return is exactly the state it runs in). Only the
        // path grows; the camera never moves and no box gesture starts.
        if self.navigation.lasso_gesture.borrow().is_some() {
            self.track_lasso(point);
            return Ok(());
        }
        // A draw/measure capture owns single-contact gestures: the UI delivers
        // those as MoveCursor / CapturePoint, so the pointer path never pans and
        // never starts a box selection. A capture that becomes active *mid* box
        // drag must also end the live gesture: otherwise its frozen band keeps
        // drawing and the eventual release dispatches a `SelectInBox` the tool
        // layer refuses, with no visible result (ADR 0014 B.6).
        if self.capturing() {
            self.clear_box_gesture();
            // A `ZOOM WINDOW` arm cannot fire while a capture owns the pointer,
            // so it is dropped instead of surviving the tool and hijacking a
            // later drag.
            self.disarm_zoom_window();
            return Ok(());
        }
        // A typed `ToolState::Panning` modal pan also owns the pointer (ADR 0014
        // B.2): a 2D primary drag must neither start a box nor keep a stale one.
        if self.pan_modal_active() {
            self.clear_box_gesture();
            self.disarm_zoom_window();
        }
        // An active box gesture owns the single contact: track the live
        // rectangle. The camera must not move and no pan is emitted.
        if self.navigation.box_gesture.borrow().is_some() {
            self.track_box_gesture(point);
            return Ok(());
        }
        let nav = &self.navigation;
        // The recorded press button is authoritative; the move's button is a
        // fallback for a host that supplies one directly.
        let pressed = nav.button.get().or(button);
        if !nav.dragged.get() {
            let anchor = nav.anchor.get().unwrap_or(point);
            if logical_distance(anchor, point) < DRAG_THRESHOLD_LOGICAL_PX {
                return Ok(());
            }
            nav.dragged.set(true);
            nav.last.set(Some(anchor));
            // The single winner for this gesture (ADR 0014 B.2, input-modality
            // contract): a 2D primary-button **mouse/pen** drag is a box
            // selection, while a **touch** drag pans (one-finger pan) — and the
            // optional `interaction.leftDragPans` preference turns the
            // mouse/pen drag into a pan too. A capture (handled above), a typed
            // modal pan, an armed `ZOOM WINDOW` capture and 3D keep their own
            // behaviour (their priority is unchanged).
            let touch = nav.contact_kind.get() == Some(PointerKind::Touch);
            let pans = (touch || self.left_drag_pans()) && !self.zoom_window_armed();
            if pressed == Some(PointerButton::Primary)
                && !self.mode_is_3d()
                && !self.pan_modal_active()
                && !pans
            {
                self.begin_box_gesture(anchor, point);
                return Ok(());
            }
            nav.navigating.set(true);
        } else if !nav.navigating.get() {
            return Ok(());
        }
        let from = nav.last.get().unwrap_or(point);
        if self.mode_is_3d() && pressed == Some(PointerButton::Primary) {
            // A 3D orbit is navigation, never a window: an arm that predates the
            // 3D switch is dropped rather than kept for some later 2D drag.
            self.disarm_zoom_window();
            // The user's sensitivity preference is read per event (like
            // `leftDragPans`), so a settings write is live on the next drag.
            let radians_per_pixel = orbit_radians_per_pixel(self.orbit_sensitivity_percent());
            let (yaw, pitch) = orbit_delta(from, point, radians_per_pixel);
            self.orbit(yaw, pitch)?;
        } else {
            self.disarm_zoom_window();
            if !matches!(self.controller.borrow().session.tool, ToolState::Panning) {
                self.controller.borrow_mut().session.begin_pan();
                self.full_dirty.set(true);
            }
            self.pan_by_logical_delta([point[0] - from[0], point[1] - from[1]])?;
        }
        nav.last.set(Some(point));
        Ok(())
    }

    fn pointer_up(&self, id: PointerId, point: [f64; 2], modifiers: Modifiers) -> CadResult<()> {
        let mut active = self.navigation.active.borrow_mut();
        let Some(index) = active.iter().position(|active| active == &id) else {
            return Ok(());
        };
        active.remove(index);
        let remaining = active.len();
        drop(active);
        if remaining > 0 {
            // Still navigating: keep the gesture alive for the contacts left. A
            // box gesture cannot continue under multi-touch, so it is dropped.
            self.clear_box_gesture();
            self.navigation.anchor.set(None);
            self.navigation.nav_last.set(Some(point));
            // The stored button/modifiers/device belong to the single-contact
            // gesture whose contact has now left; a surviving contact must not
            // inherit them (the UI reports no button change on a move), so a 2D
            // primary-drag arbitration, a touch-pan rule or a Shift merge can
            // never leak from a released contact. A later single contact
            // re-records them on its own press.
            self.navigation.button.set(None);
            self.navigation.contact_kind.set(None);
            self.navigation.press_modifiers.set(None);
            return Ok(());
        }
        // The press position, kept for the grip release: a grip gesture is
        // classified as a **click** or a **drag** by the distance the pointer
        // actually travelled, and the armed drag alone cannot say (its target is
        // tracked before the threshold gate, so a few sub-threshold pixels would
        // otherwise look like an edit).
        let press_anchor = self.navigation.anchor.get();
        let pressed_button = self.navigation.button.get();
        let was_navigating = self.navigation.navigating.replace(false);
        self.navigation.dragged.set(false);
        self.navigation.anchor.set(None);
        self.navigation.last.set(None);
        self.navigation.nav_last.set(None);
        let box_gesture = self.navigation.box_gesture.borrow_mut().take();
        let lasso_gesture = self.navigation.lasso_gesture.borrow_mut().take();
        let freehand_gesture = self.navigation.freehand_gesture.borrow_mut().take();
        self.navigation.button.set(None);
        self.navigation.contact_kind.set(None);
        self.navigation.press_modifiers.set(None);
        // A release that ends a live FREEHAND stroke hands the sampled path to
        // the active capture and confirms it as one `SKETCH` write. It is not a
        // click, so nothing selects and no box is finished.
        if let Some(stroke) = freehand_gesture {
            return self.finish_freehand_gesture(stroke);
        }
        // A release that ends a live lasso hands its traced ring to the active
        // STRETCH capture (which then asks for the base and displacement points).
        // It is not a click, so nothing selects and no box is finished.
        if let Some(lasso) = lasso_gesture {
            return self.finish_lasso_gesture(lasso);
        }
        // A primary release while the `Base point` option is waiting for a point
        // picks it and claims the click (no selection change). The press never
        // armed a drag, so this runs before the grip-drag branch below.
        if pressed_button == Some(PointerButton::Primary) && self.grip_base_pick_pending() {
            let picked = self.commit_grip_base_pick(point);
            self.navigation.suppress_click.set(true);
            picked?;
            return Ok(());
        }
        // A release that ends an armed grip gesture either **makes the handle
        // hot** (a sub-threshold click writes nothing) or commits the drag in the
        // hot session's mode (one command, one transaction), and claims the click
        // the session emits right after this release: a click that lands on a grip
        // must neither select nor deselect. This runs before the box branch
        // because a grip gesture and a rubber band are mutually exclusive winners
        // of the same press, and the grip won at press time.
        if self.grip_drag_active() {
            let committed = self.commit_grip_drag(point, press_anchor, modifiers.shift);
            self.navigation.suppress_click.set(true);
            committed?;
            return Ok(());
        }
        if let Some(gesture) = box_gesture {
            // A 2D primary drag selects a box: dispatch the real command through
            // the normal funnel and surface any refusal. The gesture and its
            // preview are already cleared, so a failure leaves no stale band.
            return self.finish_box_gesture(gesture, modifiers);
        }
        // A release that ends any navigation (2D pan or 3D orbit) closes the
        // continuous view-history run. `cancel_tool` is a no-op for the idle tool
        // used by 3D orbit, but it clears the open navigation step for both.
        if was_navigating {
            self.controller.borrow_mut().cancel_tool()?;
            self.full_dirty.set(true);
        }
        Ok(())
    }

    fn pointer_cancel(&self, id: PointerId) -> CadResult<()> {
        // A cancel/blur ends the interaction: no hover from the interrupted
        // gesture and no rubber band may remain.
        self.clear_hover();
        self.clear_box_gesture();
        // A live lasso is dropped, never handed over: nothing was captured, so the
        // STRETCH capture keeps waiting for its window (a pure state drop). The
        // same rule applies to a live freehand stroke.
        self.clear_lasso_gesture();
        self.clear_freehand_gesture();
        // An armed grip drag is dropped, not committed: nothing was written
        // before the release, so this is a pure state drop.
        self.cancel_grip_drag();
        // A pointer cancel/blur interrupts a pending base-point pick; the hot
        // session and any picked base survive.
        self.cancel_grip_base_pick();
        // The pointer is gone (a cancel/blur carries no position): drop the
        // cursor overlay too rather than leaving the crosshair at a stale spot.
        self.cursor_logical.set(None);
        let mut active = self.navigation.active.borrow_mut();
        active.retain(|active| active != &id);
        let empty = active.is_empty();
        drop(active);
        if empty {
            self.navigation.anchor.set(None);
            self.navigation.last.set(None);
            self.navigation.nav_last.set(None);
            self.navigation.dragged.set(false);
            self.navigation.navigating.set(false);
            self.navigation.button.set(None);
            self.navigation.contact_kind.set(None);
            self.navigation.press_modifiers.set(None);
            // An OS/browser pointer cancel must not leave an open tool behind.
            self.controller.borrow_mut().cancel_tool()?;
            self.full_dirty.set(true);
        } else {
            // A surviving contact must not inherit the cancelled contact's
            // button/device/modifiers (see `pointer_up`).
            self.navigation.button.set(None);
            self.navigation.contact_kind.set(None);
            self.navigation.press_modifiers.set(None);
        }
        Ok(())
    }
}
