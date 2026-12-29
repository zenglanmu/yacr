impl HostCore {
    /// Whether a grip is **hot** right now (a session is open).
    ///
    /// Public because `cad-ui-core` projects it onto
    /// `cad_status.gripSession`/the badge, and because the chrome's Escape/Enter
    /// routing must know that a session — not a tool — owns those keys.
    pub fn grip_session_active(&self) -> bool {
        self.navigation.grip_session.borrow().is_some()
    }

    /// The live session, if one is open.
    ///
    /// A clone, so the caller can read mode/copy/base without holding the
    /// `RefCell` borrow across a command dispatch (a dispatch can touch the same
    /// slot on its terminal paths).
    pub fn grip_session(&self) -> Option<GripSession> {
        self.navigation.grip_session.borrow().clone()
    }

    /// The live ghost-preview input for the armed grip drag, or `None`.
    ///
    /// A ghost exists only for a **2D drag of the hot handle inside a hot
    /// session**; no session, no drag, a drag of another handle, a 3D view, or
    /// a mode whose `Copy` form the release commit refuses all return `None`.
    /// That keeps the preview from promising a write the release would reject.
    /// A multi-hot `Stretch` (whose single-handle ghost would promise only one
    /// handle's move) and a multi-hot `Rotate`/`Scale`/`Mirror` (refused by
    /// name) also return `None`; a multi-hot `Move` keeps its whole-selection
    /// ghost.
    ///
    /// Pure state read: nothing is written, no transaction is opened, and the
    /// release still commits through the ordinary command preflight. The grip
    /// marker list keeps its own `Rotate`/`Scale`/`Mirror` stay-put gate.
    pub(crate) fn grip_ghost_preview(&self) -> Option<GripGhostPreview> {
        if self.mode_is_3d() {
            return None;
        }
        let drag = self.navigation.grip_drag.borrow().as_ref().copied()?;
        let session = self.navigation.grip_session.borrow().clone()?;
        if !session.contains(drag.id) {
            return None;
        }
        // A stale hot handle (something else moved the geometry) would make the
        // release refuse with `grip.stale_handle`; do not promise its preview.
        self.live_session_grips(&session)?;
        let mode = session.mode();
        let copy = session.copy();
        if session.hot_count() > 1 && (!session.mode_is_multi_wired() || mode == GripMode::Stretch)
        {
            return None;
        }
        if copy && matches!(mode, GripMode::Stretch | GripMode::Rotate | GripMode::Scale) {
            return None;
        }
        let base = session.base_point().unwrap_or(drag.from);
        Some(GripGhostPreview {
            mode,
            base,
            from: drag.from,
            target: drag.to,
            copy,
            grip: drag.id,
        })
    }

    /// Whether the `Base point` option is waiting for a point pick.
    ///
    /// Public because the pointer path (`input/pointer/pointer_2.rs`) lets the
    /// next primary click supply that point, and `cad-ui-core` projects it onto
    /// `cad_status.gripSession.basePicking` so the chrome can show the prompt.
    pub fn grip_base_pick_pending(&self) -> bool {
        self.navigation
            .grip_session
            .borrow()
            .as_ref()
            .is_some_and(GripSession::base_pick_pending)
    }

    /// Flip the hot session's `Copy` option and return the new value.
    ///
    /// The `GRIPCOPY` selector (key `C`, shortcut-menu `Copy` row) calls this.
    /// Pure state: no command, no transaction, no undo entry. Only an idle or
    /// selecting session (the states a grip can be hot in) accepts it, because an
    /// active capture owns the keyboard and `Enter`/`Space`.
    pub fn toggle_grip_copy(&self) -> CadResult<bool> {
        self.require_grip_session_option("toggle Copy")?;
        let mut slot = self.navigation.grip_session.borrow_mut();
        let session = slot
            .as_mut()
            .ok_or_else(|| CadError::InvalidInput("grip.no_session: no grip is hot".into()))?;
        Ok(session.toggle_copy())
    }

    /// Apply the `Base point` option: arm a pick when the base is the selected
    /// grip, cancel a pending pick, or restore the selected grip when a point was
    /// picked.
    ///
    /// The `GRIPBASE` selector (key `B`, shortcut-menu `Base point` row) calls
    /// this. Pure state: no command, no transaction, no undo entry.
    pub fn grip_base_point_option(&self) -> CadResult<()> {
        self.require_grip_session_option("choose a base point")?;
        let mut slot = self.navigation.grip_session.borrow_mut();
        let session = slot
            .as_mut()
            .ok_or_else(|| CadError::InvalidInput("grip.no_session: no grip is hot".into()))?;
        if session.base_pick_pending() {
            session.cancel_base_pick();
        } else if session.base().picked().is_some() {
            session.reset_base_point();
        } else {
            session.begin_base_pick();
        }
        Ok(())
    }

    /// Refuse a grip option when no session exists or an active capture owns the
    /// keyboard (the same `no_capture` gate the mode cycle uses).
    fn require_grip_session_option(&self, action: &str) -> CadResult<()> {
        if !self.grip_session_active() {
            return Err(CadError::InvalidInput(format!(
                "grip.no_session: click a grip before trying to {action}"
            )));
        }
        let no_capture = {
            let c = self.controller.borrow();
            matches!(&c.session.tool, ToolState::Idle | ToolState::Selecting)
        };
        if !no_capture {
            return Err(CadError::InvalidInput(format!(
                "grip.session_busy: the active tool owns the keys, so the grip cannot {action}"
            )));
        }
        Ok(())
    }

    /// Drop a pending base-point pick without ending the session (a pointer
    /// cancel/blur interrupts the pick, not the hot grip).
    pub(crate) fn cancel_grip_base_pick(&self) {
        if let Some(session) = self.navigation.grip_session.borrow_mut().as_mut() {
            session.cancel_base_pick();
        }
    }

    /// Resolve a canvas-local click into the base point it picks.
    ///
    /// The point comes from the viewport's own `screen_to_world` on the work
    /// plane, then the capture path's OSNAP resolver and `constrained_point` with
    /// no previous point (so grid snap applies and `ORTHO` has no axis to
    /// constrain). The picked point keeps the hot grip's `z`: grip editing is 2D
    /// in this build, so a plan-view pick never introduces a z delta.
    fn resolve_grip_base_pick(&self, logical: [f64; 2]) -> CadResult<Point3> {
        let c = self.controller.borrow();
        let viewport = c
            .application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .ok_or_else(|| {
                CadError::InvalidInput("grip.base_point_unresolved: no active viewport".into())
            })?;
        let world = viewport
            .screen_to_world(logical, viewport.logical_size)
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "grip.base_point_unresolved: the click cannot be projected".into(),
                )
            })?;
        if !is_point_finite(world) {
            return Err(CadError::InvalidInput(
                "grip.base_point_unresolved: the projected point is not finite".into(),
            ));
        }
        let z = self
            .navigation
            .grip_session
            .borrow()
            .as_ref()
            .and_then(GripSession::primary)
            .map_or(world.z, |hot| hot.position.z);
        let raw = Point3 {
            x: world.x,
            y: world.y,
            z,
        };
        let snapped = match c.resolve_snap(raw) {
            Ok(Some(candidate)) => Point3 {
                x: candidate.point.x,
                y: candidate.point.y,
                z,
            },
            Ok(None) => raw,
            Err(error) => return Err(error),
        };
        if !is_point_finite(snapped) {
            return Err(CadError::InvalidInput(
                "grip.base_point_unresolved: the snapped point is not finite".into(),
            ));
        }
        let target = c.session.constrained_point(None, snapped);
        if !is_point_finite(target) {
            return Err(CadError::InvalidInput(
                "grip.base_point_unresolved: the constrained point is not finite".into(),
            ));
        }
        Ok(target)
    }

    /// Commit the pending `Base point` pick at the released click.
    pub(super) fn commit_grip_base_pick(&self, logical: [f64; 2]) -> CadResult<()> {
        let point = self.resolve_grip_base_pick(logical)?;
        let mut slot = self.navigation.grip_session.borrow_mut();
        let session = slot
            .as_mut()
            .ok_or_else(|| CadError::InvalidInput("grip.no_session: no grip is hot".into()))?;
        session
            .set_base_point(point)
            .map_err(|reason| CadError::InvalidInput(format!("{reason}: invalid base point")))?;
        Ok(())
    }

    /// Open a session on `grip` (the click path). Writes nothing.
    ///
    /// A session on the **same** handle keeps its mode: clicking a hot handle
    /// again must not silently reset a mode the user already cycled to. A session
    /// on a **different** handle is replaced by a fresh `Stretch` session — a new
    /// gesture on another handle is a new session.
    pub(super) fn begin_grip_session(&self, grip: Grip) {
        let mut slot = self.navigation.grip_session.borrow_mut();
        match slot.as_mut() {
            Some(session) if session.matches(grip) => {}
            _ => *slot = Some(GripSession::new(grip)),
        }
    }

    /// Toggle one handle in the open session's hot set (`Shift`-click).
    ///
    /// An absent id is added ([`GripSession::add_hot`]) and an already hot id is
    /// removed ([`GripSession::remove_hot`]); the set is keyed by `GripId`, so
    /// another handle of the same entity and a handle of another selected entity
    /// both work. Removing the last hot handle drops the session (an empty
    /// session has no base point or key context). The mode, `Copy` and a picked
    /// base point survive a toggle while at least one handle stays hot. No
    /// session open is an ordinary `Shift`-click selection and never reaches this
    /// path (the press does not arm a grip drag with no session).
    pub(super) fn toggle_grip_session(&self, grip: Grip) {
        let mut slot = self.navigation.grip_session.borrow_mut();
        let empty = match slot.as_mut() {
            Some(session) => {
                if session.contains(grip.id) {
                    session.remove_hot(grip.id);
                } else {
                    session.add_hot(grip);
                }
                session.hot_count() == 0
            }
            None => {
                *slot = Some(GripSession::new(grip));
                false
            }
        };
        if empty {
            *slot = None;
        }
    }

    /// End the session: the first `Esc`'s whole effect. Writes nothing, keeps
    /// every committed edit (they are ordinary undo entries in the drawing's
    /// history, which this never touches).
    pub(crate) fn dismiss_grip_session(&self) -> bool {
        // `GripSession::dismiss` consumes the value, so a dismissed session
        // cannot be reused: the state is dropped here and the summary it returns
        // is only bookkeeping (nothing is persisted or projected from it).
        let taken = self.navigation.grip_session.borrow_mut().take();
        match taken {
            Some(session) => {
                let _ended = session.dismiss();
                true
            }
            None => false,
        }
    }

    /// Advance the hot session's mode (`Space`/`Enter`); `false` when no session
    /// is open.
    ///
    /// Pure state: no command, no transaction, no trace. Copy and a picked base
    /// point survive, because they are options beside the mode.
    pub(crate) fn cycle_grip_mode(&self) -> bool {
        let mut slot = self.navigation.grip_session.borrow_mut();
        match slot.as_mut() {
            Some(session) => {
                session.next_mode();
                true
            }
            None => false,
        }
    }

    /// Every hot handle of the session, re-resolved against its entity's
    /// **current** geometry.
    ///
    /// `None` when any hot entity no longer exists or no longer exposes that
    /// handle at the stored position: the whole session is stale, and a commit
    /// must not apply a base point or a displacement that describes a handle
    /// which moved without it. All members are validated, so a stale second hot
    /// handle refuses the multi-grip commit too.
    fn live_session_grips(&self, session: &GripSession) -> Option<Vec<Grip>> {
        let c = self.controller.borrow();
        let drawing = c.drawing()?;
        let mut live = Vec::with_capacity(session.hot_count());
        for hot in session.hot() {
            let entity = drawing.entity(hot.id.entity)?;
            let grip = grips_for_entity(entity)
                .into_iter()
                .find(|grip| grip.id == hot.id)?;
            if !hot.matches(grip) {
                return None;
            }
            live.push(grip);
        }
        Some(live)
    }

    /// Commit the hot session's **`Move`** mode by `delta`, as one transaction.
    ///
    /// The whole current selection moves — a grip-mode `Move` is a selection
    /// translation around the base point, not a per-handle edit — through the
    /// ordinary `Move` command, whose `transform_selection` already refuses the
    /// entire command (and writes nothing) when any selected entity cannot be
    /// transformed exactly. The session ends when the commit succeeds.
    ///
    /// A zero delta is the model's documented no-op: nothing is dispatched, so no
    /// empty transaction and no empty undo entry exist. With `copy` on, the same
    /// `refs`/`delta` goes to the existing `Copy` command (source retained, one
    /// translated copy, one transaction/undo step).
    fn commit_grip_session_move(&self, delta: Point3, copy: bool) -> CadResult<()> {
        if delta.x == 0.0 && delta.y == 0.0 && delta.z == 0.0 {
            return Ok(());
        }
        let refs = self.grip_selection_refs("move")?;
        if copy {
            self.immediate_command(
                CommandId::CopyEntities,
                CommandPayload::Copy { refs, delta },
            )
        } else {
            self.immediate_command(
                CommandId::MoveEntities,
                CommandPayload::Move { refs, delta },
            )
        }
    }

    /// The current selection refs a non-stretch mode transform applies to, or a
    /// named refusal when the selection is empty (the session's hot handle
    /// always belongs to an entity, so an empty selection means it is stale).
    fn grip_selection_refs(&self, action: &str) -> CadResult<Vec<SelectionRef>> {
        let refs = self.controller.borrow().session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{REASON_STALE_HANDLE}: the grip session has no selection to {action}"
            )));
        }
        Ok(refs)
    }

    /// The named refusal for a `Copy` commit this build cannot perform in one
    /// transaction. Copy is wired for `Move` and `Mirror` only.
    fn grip_copy_pending(mode: &str) -> CadError {
        CadError::Unsupported(format!(
            "{REASON_GRIP_COPY_PENDING}: Copy is not wired for the {mode} grip mode; \
             it commits in Move and Mirror"
        ))
    }

    /// Commit the hot session's **`Rotate`** mode as one transaction.
    ///
    /// The whole selection rotates about the session base by the pure
    /// [`rotate_angle`] of `base → from` to `base → target` (radians, CCW about
    /// `+Z`). A zero angle is the documented no-op (no command, no empty
    /// transaction); the Rotate Copy form is not wired and refuses by name.
    fn commit_grip_session_rotate(
        &self,
        base: Point3,
        from: Point3,
        target: Point3,
        copy: bool,
    ) -> CadResult<()> {
        if !is_point_finite(base) || !is_point_finite(from) || !is_point_finite(target) {
            return Err(CadError::InvalidInput(format!(
                "{REASON_NON_FINITE_TARGET}: the Rotate grip drag needs a finite base and target"
            )));
        }
        let angle = rotate_angle(base, from, target);
        if !angle.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "{REASON_NON_FINITE_TARGET}: the Rotate grip angle is not finite"
            )));
        }
        if rotate_is_noop(angle) {
            return Ok(());
        }
        if copy {
            return Err(Self::grip_copy_pending("Rotate"));
        }
        let refs = self.grip_selection_refs("rotate")?;
        self.immediate_command(
            CommandId::RotateEntities,
            CommandPayload::Rotate { refs, base, angle },
        )
    }

    /// Commit the hot session's **`Scale`** mode as one transaction.
    ///
    /// The whole selection scales uniformly about the session base by the pure
    /// [`scale_factor`]: the base→target XY distance in drawing units (the
    /// implicit reference length is `1`). A collapsed (zero) or identity (`1`)
    /// factor is the documented no-op; the Scale Copy form is not wired and
    /// refuses by name.
    fn commit_grip_session_scale(&self, base: Point3, target: Point3, copy: bool) -> CadResult<()> {
        if !is_point_finite(base) || !is_point_finite(target) {
            return Err(CadError::InvalidInput(format!(
                "{REASON_NON_FINITE_TARGET}: the Scale grip drag needs a finite base and target"
            )));
        }
        let factor = scale_factor(base, target);
        if !factor.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "{REASON_NON_FINITE_TARGET}: the Scale grip factor is not finite"
            )));
        }
        if scale_is_noop(factor) {
            return Ok(());
        }
        if copy {
            return Err(Self::grip_copy_pending("Scale"));
        }
        let refs = self.grip_selection_refs("scale")?;
        self.immediate_command(
            CommandId::ScaleEntities,
            CommandPayload::Scale { refs, base, factor },
        )
    }
}
