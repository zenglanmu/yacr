#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// Start a box-selection drag (ADR 0014 B.2/B.9).
    ///
    /// The anchor is the press position; `current` is the move that crossed the
    /// threshold. The hover tint is cleared so a gesture never shows a stale
    /// tint. No pan is emitted and `ToolState::Panning` is never entered.
    ///
    /// An armed `ZOOM WINDOW` capture ([`HostCore::begin_zoom_window`]) is
    /// recorded on the gesture here — the single arbitration point — so the
    /// release dispatches a zoom rectangle instead of a selection box.
    pub(crate) fn begin_box_gesture(&self, anchor: [f64; 2], current: [f64; 2]) {
        let shift = self
            .navigation
            .press_modifiers
            .get()
            .is_some_and(|modifiers| modifiers.shift);
        *self.navigation.box_gesture.borrow_mut() = Some(BoxGesture {
            anchor,
            current,
            shift,
            window_zoom: self.navigation.zoom_window_armed.get(),
        });
        self.clear_hover();
    }

    /// Track the live rectangle of an active box gesture.
    pub(crate) fn track_box_gesture(&self, point: [f64; 2]) {
        if let Some(gesture) = self.navigation.box_gesture.borrow_mut().as_mut() {
            gesture.current = point;
        }
    }

    /// Drop an active box gesture (and therefore its preview input).
    pub(crate) fn clear_box_gesture(&self) {
        *self.navigation.box_gesture.borrow_mut() = None;
    }

    /// Dispatch the release of a box gesture as the real `SelectInBox` command.
    ///
    /// The rectangle is in canvas logical pixels (the same convention as
    /// `ZoomAt`), `crossing` follows AutoCAD's right-to-left rule
    /// (`current.x < anchor.x`), and the mode is `Add` when Shift was held.
    /// A non-finite or degenerate rectangle is dropped rather than dispatched —
    /// the command would refuse it, and a rubber band of zero extent is not a
    /// selection.
    ///
    /// A gesture that started while a `ZOOM WINDOW` capture was armed is the
    /// zoom rectangle instead (`finish_zoom_window_gesture`): one drag
    /// means one gesture, never both.
    pub(crate) fn finish_box_gesture(
        &self,
        gesture: BoxGesture,
        modifiers: Modifiers,
    ) -> CadResult<()> {
        if gesture.window_zoom {
            return self.finish_zoom_window_gesture(gesture);
        }
        let rect_logical = [gesture.anchor, gesture.current];
        if !rect_logical.iter().flatten().all(|value| value.is_finite()) {
            // ADR 0014 B.6: the command API refuses a non-finite rectangle with
            // `InvalidInput`. The GUI keeps its behaviour (a non-finite drag is
            // not a selection, so nothing is dispatched) but the refusal is
            // surfaced rather than silently dropped.
            let _ = self.set_external_status("box selection refused: non-finite rectangle");
            return Ok(());
        }
        let width = (gesture.current[0] - gesture.anchor[0]).abs();
        let height = (gesture.current[1] - gesture.anchor[1]).abs();
        if width <= 0.0 || height <= 0.0 {
            // A perfectly axis-aligned drag has no area to select; never dispatch
            // a degenerate rectangle. ADR 0014 B.6: the same rectangle is
            // `InvalidInput` at the command layer, so the host surfaces that
            // refusal through its normal status channel instead of dropping it
            // silently.
            let _ = self.set_external_status("box selection refused: degenerate rectangle");
            return Ok(());
        }
        let crossing = gesture.current[0] < gesture.anchor[0];
        let selection_waiting = self.controller.borrow().session.selection_waiting();
        let shift = gesture.shift || modifiers.shift;
        // A capture waiting for its pre-selection is in AutoCAD's "Select
        // objects" phase: a plain box **adds** to the set the command will
        // consume, and Shift removes. Every other box keeps the historical
        // replace/add rule.
        let mode = if selection_waiting {
            if shift {
                SelectionMode::Remove
            } else {
                SelectionMode::Add
            }
        } else if shift {
            SelectionMode::Add
        } else {
            SelectionMode::Replace
        };
        self.immediate_command(
            CommandId::SelectInBox,
            CommandPayload::BoxSelect {
                rect_logical,
                crossing,
                mode,
            },
        )
    }

    /// Arm the **one-shot** `ZOOM WINDOW` two-corner capture.
    ///
    /// The typed `ZOOM WINDOW` line reaches this through the session
    /// (`cad-ui-core`), never through a command payload: arming is transient
    /// gesture state with no `CommandId` and no engine request of its own. The
    /// next 2D primary drag then becomes the zoom rectangle and its release
    /// dispatches exactly one [`CommandPayload::ZoomWindow`]
    /// (`finish_zoom_window_gesture`); the drag path is the box-select
    /// path, so the corners are **logical pixels** and no drafting constraint
    /// (object snap, grid snap, `ORTHO`) can distort them.
    ///
    /// Refusals are explicit, never a silent arm that can never fire:
    ///
    /// * a 3D observation — `zoom.window.requires_2d` (a window is a plan
    ///   rectangle; faking a perspective fit is not an option);
    /// * no active viewport — `CadError::Cancelled`, the host's "no surface"
    ///   shape;
    /// * a draw/measurement capture or a modal pan that owns the pointer —
    ///   `zoom.window.capture_busy` (nothing would ever start the rectangle).
    pub fn begin_zoom_window(&self) -> CadResult<()> {
        {
            let c = self.controller.borrow();
            let viewport = c
                .application
                .workspace
                .viewports
                .get(&c.viewport_id)
                .ok_or(CadError::Cancelled)?;
            if viewport.view_mode.kind() != cad_app::ProjectionKind::TwoD
                || !viewport.camera.projection.is_orthographic()
            {
                return Err(CadError::InvalidInput(
                    "zoom.window.requires_2d: ZOOM WINDOW is only defined in the 2D plan view; a \
                     perspective view has no window to fit (switch back to 2D first)"
                        .into(),
                ));
            }
        }
        if self.tool_owns_pointer() || self.pan_modal_active() {
            return Err(CadError::InvalidInput(
                "zoom.window.capture_busy: another capture owns the pointer; finish or cancel it \
                 before picking a ZOOM WINDOW rectangle"
                    .into(),
            ));
        }
        if !self.navigation.zoom_window_armed.replace(true) {
            // A fresh arm starts a fresh capture: a live band or hover tint from
            // an earlier gesture would describe a rectangle that is gone.
            self.clear_box_gesture();
            self.clear_hover();
        }
        Ok(())
    }

    /// Whether the `ZOOM WINDOW` two-corner capture is currently armed.
    pub fn zoom_window_armed(&self) -> bool {
        self.navigation.zoom_window_armed.get()
    }

    /// Drop an armed `ZOOM WINDOW` capture without dispatching anything.
    ///
    /// One entry for every non-zoom terminal: a cancel, a gesture clear, a
    /// multi-touch takeover, a capture/modal pan owning the pointer and a
    /// pan/orbit drag. Pure state — nothing was written while armed.
    pub(crate) fn disarm_zoom_window(&self) {
        self.navigation.zoom_window_armed.set(false);
    }

    /// Dispatch the release of a `ZOOM WINDOW` drag as one `ZoomWindow` payload.
    ///
    /// The rectangle is the drag's two corners in canvas **logical** pixels,
    /// canonicalised to `[min, max]` by the shared
    /// [`cad_app::canonical_logical_rect`] rule (the same rule the command
    /// validates with, so the host cannot disagree with it). A non-finite corner,
    /// or a drag thinner than [`ZOOM_WINDOW_MIN_DRAG_LOGICAL_PX`] on either axis,
    /// is **refused by name and dispatched not at all**: a one-pixel slip is not
    /// a window, and the command would refuse a degenerate rectangle anyway. The
    /// arm is consumed either way (one-shot capture).
    fn finish_zoom_window_gesture(&self, gesture: BoxGesture) -> CadResult<()> {
        self.disarm_zoom_window();
        let rect_logical = [gesture.anchor, gesture.current];
        if !rect_logical.iter().flatten().all(|value| value.is_finite()) {
            let _ = self.set_external_status("zoom.window.invalid_rect: non-finite rectangle");
            return Ok(());
        }
        let width = (gesture.current[0] - gesture.anchor[0]).abs();
        let height = (gesture.current[1] - gesture.anchor[1]).abs();
        if width < ZOOM_WINDOW_MIN_DRAG_LOGICAL_PX || height < ZOOM_WINDOW_MIN_DRAG_LOGICAL_PX {
            let _ = self.set_external_status(format!(
                "zoom.window.degenerate_rect: the drag is thinner than \
                 {ZOOM_WINDOW_MIN_DRAG_LOGICAL_PX} logical pixels on an axis"
            ));
            return Ok(());
        }
        match cad_app::canonical_logical_rect(rect_logical) {
            Ok(rect_logical) => {
                self.immediate_command(CommandId::Zoom, CommandPayload::ZoomWindow { rect_logical })
            }
            Err(error) => {
                let _ = self.set_external_status(crate::error_text(&error));
                Ok(())
            }
        }
    }

    /// The world-space rubber band for the live box gesture, or `None`.
    ///
    /// The rectangle's two logical corners are projected to the work plane with
    /// the viewport's own `screen_to_world` (the same mapping measurement picks
    /// use — never a hand-rolled second projection). A WINDOW rectangle emits its
    /// four solid edges; a CROSSING rectangle dashes them in **logical-pixel**
    /// screen space (nominal 5 px dash, 5 px gap) and converts each dash's
    /// endpoints, so the dash length stays uniform on screen regardless of zoom.
    /// For a perimeter large enough to exceed [`BOX_MAX_SEGMENTS`] the step grows
    /// uniformly, the final dash of each edge reaches its corner, and the count
    /// stays bounded — the rectangle is always closed, never truncated.
    pub(crate) fn box_selection_preview(&self) -> Option<BoxSelectionPreview> {
        // A live STRETCH lasso is the same transient gesture input: its traced path
        // is the CROSSING boundary the user is drawing, so it goes through the one
        // rubber-band overlay rather than a second preview channel.
        if let Some(preview) = self.freehand_preview() {
            return Some(preview);
        }
        if let Some(preview) = self.lasso_preview() {
            return Some(preview);
        }
        let gesture = *self.navigation.box_gesture.borrow();
        let gesture = gesture?;
        let c = self.controller.borrow();
        let viewport = c.application.workspace.viewports.get(&c.viewport_id)?;
        let size = viewport.logical_size;
        let anchor = gesture.anchor;
        let current = gesture.current;
        let corners = [
            anchor,
            [current[0], anchor[1]],
            current,
            [anchor[0], current[1]],
        ];
        // A `ZOOM WINDOW` capture is always a solid WINDOW rectangle: the
        // left-to-right CROSSING convention describes a *selection* semantic and
        // has no meaning for a zoom, so it never dashes the zoom band.
        let crossing = !gesture.window_zoom && current[0] < anchor[0];
        let mut segments: Vec<[Point3; 2]> = Vec::new();
        // The CROSSING dash/gap step is derived from the rectangle's
        // logical-pixel perimeter: the nominal 5 px dash / 5 px gap while the
        // perimeter fits the segment bound, growing uniformly beyond it so the
        // dashed perimeter is always fully covered and the count stays bounded
        // (ADR 0014 B.9). A fixed pattern truncated whole trailing edges on a
        // large window and drew an *open* rectangle.
        let step = if crossing {
            let perimeter: f64 = (0..4)
                .map(|index| {
                    let start = corners[index];
                    let end = corners[(index + 1) % 4];
                    let dx = end[0] - start[0];
                    let dy = end[1] - start[1];
                    (dx * dx + dy * dy).sqrt()
                })
                .filter(|length| length.is_finite())
                .sum();
            // Reserve room for the (at most) four edge-closing dashes so the
            // total never exceeds the cap. A non-finite perimeter yields an
            // infinite step, which degrades each edge to one solid segment
            // rather than looping.
            let cap = BOX_MAX_SEGMENTS.saturating_sub(8).max(1) as f64;
            (perimeter / cap).max(BOX_DASH_LOGICAL_PX + BOX_GAP_LOGICAL_PX)
        } else {
            0.0
        };
        for index in 0..4 {
            let start = corners[index];
            let end = corners[(index + 1) % 4];
            if crossing {
                let dx = end[0] - start[0];
                let dy = end[1] - start[1];
                let length = (dx * dx + dy * dy).sqrt();
                if !length.is_finite() || length <= 0.0 {
                    continue;
                }
                let (ux, uy) = (dx / length, dy / length);
                let dash = step / 2.0;
                let mut travelled = 0.0;
                while travelled < length {
                    // The final dash absorbs the trailing gap so the edge always
                    // reaches its corner: the rectangle is never drawn open and
                    // the last segment returns to the start point.
                    let dash_end = if length - travelled <= step {
                        length
                    } else {
                        travelled + dash
                    };
                    let from = [start[0] + ux * travelled, start[1] + uy * travelled];
                    let to = [start[0] + ux * dash_end, start[1] + uy * dash_end];
                    if let (Some(world_from), Some(world_to)) = (
                        viewport.screen_to_world(from, size),
                        viewport.screen_to_world(to, size),
                    ) {
                        segments.push([world_from, world_to]);
                    }
                    travelled += step;
                }
            } else if let (Some(world_from), Some(world_to)) = (
                viewport.screen_to_world(start, size),
                viewport.screen_to_world(end, size),
            ) {
                segments.push([world_from, world_to]);
            }
        }
        Some(BoxSelectionPreview { segments, crossing })
    }

    /// Whether a live **point/entity** capture owns pointer input.
    ///
    /// A capture waiting for its pre-selection (`HATCH`, `DIVIDE`, `SCALETEXT`)
    /// is deliberately **not** a point capture: its clicks are selections and a
    /// drag is a box selection, exactly like AutoCAD's "Select objects" phase.
    /// [`Self::tool_owns_pointer`] still reports it as an active tool for the
    /// decisions that must not compete with it (grip arming, `ZOOM WINDOW`).
    pub(crate) fn capturing(&self) -> bool {
        let c = self.controller.borrow();
        match &c.session.tool {
            ToolState::Drawing(capture) => !capture.tool.awaits_selection(),
            ToolState::Measuring(_) => true,
            ToolState::Idle | ToolState::Selecting | ToolState::Panning => false,
        }
    }

    /// Whether **any** active tool (point capture or pre-selection wait) owns the
    /// pointer for the purpose of excluding other gestures.
    pub(crate) fn tool_owns_pointer(&self) -> bool {
        matches!(
            &self.controller.borrow().session.tool,
            ToolState::Drawing(_) | ToolState::Measuring(_)
        )
    }

    /// Whether a typed `ToolState::Panning` modal pan currently owns the pointer.
    ///
    /// `BeginPan` replaces any capture with a modal pan (`cad_app`'s
    /// `begin_pan`); that pan owns the pointer, so a 2D primary drag must fall
    /// through to pan navigation rather than start a box selection (ADR 0014
    /// B.2).
    pub(crate) fn pan_modal_active(&self) -> bool {
        matches!(self.controller.borrow().session.tool, ToolState::Panning)
    }

    /// Whether the active view is in 3D navigation mode.
    ///
    /// Keyed off the session's [`cad_app::ViewMode2d3d`], never the camera
    /// projection, so a legitimate 3D view with an orthographic camera still
    /// orbits (the legacy adapter's `is_3d`). This also matches the application
    /// layer, whose `Orbit` command requires `view_mode.kind() == ThreeD`.
    ///
    /// Visible to the sibling input modules: grip arming refuses a 3D view for
    /// the same reason (no grip markers there and no 3D grip editing).
    pub(crate) fn mode_is_3d(&self) -> bool {
        let c = self.controller.borrow();
        c.application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .is_some_and(|viewport| viewport.view_mode.kind() == cad_app::ProjectionKind::ThreeD)
    }

    /// Wheel zoom: the same `ZoomAt` payload as the discrete `ZOOMIN`/`ZOOMOUT`
    /// steps, declared **continuous navigation**.
    ///
    /// The application cannot distinguish a wheel notch from a typed/discrete
    /// step — both are one `ZoomAt` — so the host states the difference here, at
    /// the single place that maps a scroll to a zoom: it remembers the history
    /// length, runs the ordinary command, and drops the one `ZOOM PREVIOUS` step
    /// that command recorded. A wheel notch is therefore never restorable by
    /// `ZOOM PREVIOUS` (the declared divergence documented in
    /// `cad_app::zoom_history`); pan and orbit need no such rule because they
    /// never record a step at all.
    ///
    /// Inside an explicit gesture bracket (a bracketed pinch's zoom half) the
    /// zoom is **not** discarded: the gesture owns one step and its first real
    /// change already recorded the pre-gesture view, so this sample must merge
    /// into that same step. Only the legacy stateless path (wheel notch, an
    /// unbracketed pinch) keeps the discard rule.
    pub(crate) fn zoom_continuously(&self, factor: f64, cursor: [f64; 2]) -> CadResult<()> {
        let bracketed = self.controller.borrow().navigation_gesture_is_open();
        let before = self.view_zoom_history_len();
        self.immediate_command(CommandId::Zoom, CommandPayload::ZoomAt { factor, cursor })?;
        if !bracketed && self.view_zoom_history_len() > before {
            let mut c = self.controller.borrow_mut();
            let id = c.viewport_id;
            if let Some(viewport) = c.application.workspace.viewports.get_mut(&id) {
                viewport.discard_last_view_snapshot();
            }
        }
        Ok(())
    }

    /// The active viewport's recorded `ZOOM PREVIOUS` depth (`0` without one).
    pub(crate) fn view_zoom_history_len(&self) -> usize {
        let c = self.controller.borrow();
        c.application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .map(|viewport| viewport.zoom_history_len())
            .unwrap_or(0)
    }

    /// Pan the view by a logical-pixel delta, converted to world units.
    ///
    /// The same `world_per_px` the renderer uses converts the delta, so a pan
    /// keeps the picked world point under the pointer.
    pub(crate) fn pan_by_logical_delta(&self, delta: [f64; 2]) -> CadResult<()> {
        if delta == [0.0, 0.0] {
            return Ok(());
        }
        let world_per_px = {
            let c = self.controller.borrow();
            c.application
                .workspace
                .viewports
                .get(&c.viewport_id)
                .ok_or(CadError::Cancelled)?
                .world_per_px()
        };
        self.immediate_command(
            CommandId::Pan,
            CommandPayload::Points(vec![Point3 {
                x: delta[0] * world_per_px,
                y: -delta[1] * world_per_px,
                z: 0.0,
            }]),
        )
    }
}
