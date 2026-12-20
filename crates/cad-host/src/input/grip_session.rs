//! Host-side **grip session**: the click that makes a handle hot, the
//! `Space`/`Enter` mode cycle, the `Copy`/`Base point` options, the two-level
//! `Esc`, and the five-mode commit (`Stretch`, `Move`, `Rotate`, `Scale`,
//! `Mirror`; Copy on `Move`/`Mirror`).
//!
//! This is the host half of `cad_app::grips::session`. The model owns what a
//! session *is* ([`GripSession`], the hot set, the mode state, which modes are
//! wired); this module owns the three things only a host can decide:
//!
//! ## 1. A click makes a handle hot instead of writing
//!
//! [`HostCore::arm_grip_at`] still arms a drag on the press (the press is the
//! one gesture arbiter, see `input/grip_drag.rs`). What changes is the **release**:
//! [`HostCore::commit_grip_drag`] compares the release with the press and, when
//! the pointer never crossed `DRAG_THRESHOLD_LOGICAL_PX`, it **writes nothing**
//! and opens a session on that handle instead ([`HostCore::begin_grip_session`]).
//! The handle is then hot: it is drawn in the hot colour by the same marker
//! overlay, `Space`/`Enter` cycle it, and a later drag of the same handle commits
//! in the active mode. A drag that did cross the threshold commits exactly as
//! before (one `GripStretch`), so the existing drag contract is untouched.
//!
//! Both paths still set the click-suppression latch: a click on a handle must not
//! also re-select the entity (which would clear the very selection the grips come
//! from).
//!
//! ## `Shift`-click toggles additional hot handles
//!
//! With a session **open**, a `Shift` + primary click on a handle of the
//! selection toggles that handle in the hot set: an absent handle is added
//! ([`HostCore::toggle_grip_session`]) and an already hot one is removed. The
//! toggle is keyed by `GripId` only, so several handles of the same entity (and
//! handles of different selected entities) can be hot at once; a coincident
//! vertex at another index is a different id. Removing the primary handle
//! promotes the next member as the base, and removing the last hot handle ends
//! the session. **With no session open**, `Shift` + click keeps its ordinary
//! selection semantics: the press does not arm a grip drag and no session is
//! opened, so the selection adjust or toggle the chrome sends runs unchanged.
//! Window-selecting handles is not implemented (the reference interaction does
//! not offer it either).
//!
//! ## 2. `Space`/`Enter` cycle the mode; the cycle is never blocked
//!
//! [`HostCore::cycle_grip_mode`] is what `InteractionRequest::Confirm` becomes
//! while a session is hot (the same request Enter already sends; the chrome maps
//! `Space` to it too). It advances `Stretch → Move → Rotate → Scale → Mirror →
//! Stretch …` and writes **nothing**: no transaction, no revision, no undo entry,
//! and no command trace. Copy and a picked base point survive the step, because
//! they are options beside the mode rather than modes.
//!
//! ## 3. Two levels of `Esc`
//!
//! The first `Esc` ([`HostCore::dismiss_grip_session`]) ends the session — hot
//! handles, mode, Copy and a picked base point are dropped — and **keeps every
//! committed edit**, because each commit was its own transaction and therefore its
//! own undo entry. It does not cancel a tool. The second `Esc` is the ordinary
//! cancel, which is `InteractionRequest::Cancel`'s existing behaviour. The host
//! applies that ordering in `input/interaction/arms.rs`.
//!
//! ## 4. `Copy` and the base point are real options
//!
//! [`HostCore::toggle_grip_copy`] flips the session's `Copy` option (key `C` /
//! the shortcut menu's `Copy` row, sent as the `GRIPCOPY` selector) and writes
//! nothing. On a `Move` commit it switches the one command: `CopyEntities` with
//! the same `Copy { refs, delta }` payload the `COPY` command already uses, so
//! the source selection stays, one translated copy is inserted, and the edit is
//! still one transaction / one undo step. On a `Mirror` commit it chooses the
//! source policy: `Copy` off **replaces** the source (`erase_source = true`),
//! `Copy` on keeps it (`erase_source = false`). `Copy` is wired for `Move` and
//! `Mirror`; a `Stretch`, `Rotate` or `Scale` commit with Copy on refuses by
//! name (`grip.copy_pending`) instead of silently editing the source.
//!
//! [`HostCore::grip_base_point_option`] is the `Base point` option (key `B` /
//! the shortcut menu's `Base point` row, sent as `GRIPBASE`). With the default
//! selected-grip base it arms a pick: the next primary click resolves the world
//! point through the capture path's own snap/constrained-point pipeline (the same
//! one the drag target uses, with no `ORTHO` previous point) and stores it as the
//! session base. With a picked base it restores the selected grip. `Stretch`
//! ignores the base point entirely (it is a per-handle edit), so a picked base
//! never changes what a stretch drag writes.
//!
//! ## Committing: all five modes are real; only their Copy forms differ
//!
//! * `Stretch` — the existing drag commit (`GripStretch`, one transaction).
//!   With more than one hot handle the same command moves every hot handle by
//!   the drag displacement, each addressed by its own `kind`/`index` (a
//!   coincident vertex at another index is untouched), still one transaction /
//!   one undo entry with the whole preflight before the transaction.
//! * `Move` — [`HostCore::commit_grip_session_move`] translates the **whole
//!   selection** by `target - base` through the ordinary `Move` command: one
//!   transaction, one undo entry, and `transform_selection`'s own preflight
//!   refuses the whole command (writing nothing) when a selected entity cannot be
//!   transformed exactly. With `Copy` on it sends the same `refs`/`delta` to the
//!   ordinary `Copy` command instead (one transaction, one undo entry, source
//!   retained).
//! * `Rotate` — the whole selection rotates about the session base by the pure
//!   `grips::transform::rotate_angle(base, from, target)` through `RotateEntities`
//!   (one transaction / one undo entry, whole-selection preflight). A zero angle
//!   is a no-op with no transaction; `Copy` is refused by name.
//! * `Scale` — the whole selection scales about the session base by the pure
//!   `grips::transform::scale_factor(base, target)` (base→target XY distance in
//!   drawing units) through `ScaleEntities` (one transaction / one undo entry,
//!   whole-selection preflight). A zero or identity factor is a no-op with no
//!   transaction; `Copy` is refused by name.
//! * `Mirror` — the axis is session base → drag target; `MirrorOptions` carries
//!   `erase_source = !copy`, `mirrortext` from the session's `MIRRORTEXT`, and
//!   `MirrorEntities` runs the existing `mirror_geometry_with_options` preflight
//!   **before** its transaction, so a `Shape`/`Opaque`/`Compound` selection is
//!   refused by name with nothing written. On success the new entity ids are
//!   written back into the selection (no dead refs when the source was erased).
//!   A zero-length axis is a no-op with no transaction.
//!
//! All five modes are wired (`GRIP_MODE_WIRED` is all `true`); the pending
//! refusal (`grip.mode_pending`) remains for a mode a host does not wire. A live
//! ghost preview of the geometry a hot-session drag would commit is fed through
//! [`HostCore::grip_ghost_preview`] into the transient overlay; the
//! Rotate/Scale/Mirror grip markers still do not move while the drag is armed
//! (see `grip_marker_positions`), and the ghost never writes the database.
//!
//! **Multi-hot scope**: `Stretch` and `Move` are wired for multiple hot handles;
//! `Rotate`, `Scale` and `Mirror` are single-hot only, so a multi-hot drag in one
//! of them refuses by name (`grip.multi_mode_pending`) with nothing written.
//! A multi-hot `Stretch` drag publishes no ghost (the single-handle ghost would
//! promise only one handle's move) and a multi-hot transform publishes none
//! either; `Move` keeps its whole-selection ghost.
//!
//! Nothing here re-derives geometry: the mode answer comes from `cad_app`, the
//! commit goes through the command funnel, and the selection is the session's own.

use super::*;
use crate::core::GripDrag;
use cad_app::grips::{
    grip_mode_is_wired, grips_for_entity, mirror_axis_is_degenerate, rotate_angle, rotate_is_noop,
    scale_factor, scale_is_noop, Grip, GripMode, GripSession, REASON_GRIP_COPY_PENDING,
    REASON_GRIP_MODE_PENDING, REASON_GRIP_MULTI_MODE_PENDING, REASON_NON_FINITE_TARGET,
    REASON_STALE_HANDLE,
};
use cad_app::render_scene::GripGhostPreview;
use cad_domain::EntityId;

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
        if self.live_session_grips(&session).is_none() {
            return None;
        }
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

    /// Commit the hot session's **`Mirror`** mode as one transaction.
    ///
    /// The axis is the session base (first point) → drag target (second point).
    /// `MirrorOptions` follows the grip contract: with `Copy` off the source is
    /// **replaced** (`erase_source = true`); with `Copy` on the source is kept
    /// (`erase_source = false`). `mirrortext` reads the session's stored
    /// `MIRRTEXT` (the same value the typed `MIRROR TEXT` writes, default `0`).
    /// `MirrorEntities` runs the existing `mirror_geometry_with_options`
    /// preflight before its transaction, so an unmirrorable selection is refused
    /// by name with nothing written. On success the new entity ids are written
    /// back into the selection, so a replaced source never leaves dead refs.
    fn commit_grip_session_mirror(
        &self,
        base: Point3,
        target: Point3,
        copy: bool,
    ) -> CadResult<()> {
        if !is_point_finite(base) || !is_point_finite(target) {
            return Err(CadError::InvalidInput(format!(
                "{REASON_NON_FINITE_TARGET}: the Mirror grip drag needs a finite axis"
            )));
        }
        if mirror_axis_is_degenerate(base, target) {
            return Ok(());
        }
        let refs = self.grip_selection_refs("mirror")?;
        let (mirrortext, document, viewport) = {
            let c = self.controller.borrow();
            (
                c.session.modify_options.mirrortext(),
                c.document_id,
                c.viewport_id,
            )
        };
        let options = cad_app::MirrorOptions {
            refs,
            axis_start: base,
            axis_end: target,
            mirrortext,
            erase_source: !copy,
        };
        let command = Command {
            schema_version: 1,
            id: CommandId::MirrorEntities,
            document,
            viewport,
            payload: CommandPayload::MirrorOptions(Box::new(options)),
        };
        let outcome = self.execute_with_outcome(command)?;
        let created = outcome
            .map(|outcome| outcome.objects.clone())
            .unwrap_or_default();
        if created.is_empty() {
            return Err(CadError::Invariant(
                "grip mirror committed without reporting the mirrored entities".into(),
            ));
        }
        let refs = created
            .iter()
            .map(|object| cad_app::selection::model_ref(document, EntityId(object.0)))
            .collect();
        // Write the new entity ids back through the ordinary selection command
        // (read-only, no transaction/undo entry) so the render/status path sees
        // the replacement exactly like a click-select.
        self.immediate_command(CommandId::Select, CommandPayload::Selection(refs))
    }

    /// Commit the released drag in the hot session's active mode.
    ///
    /// `stretch` is the drag the existing single-handle commit builds; this is
    /// the one place the mode decides what that drag *means*:
    ///
    /// * `Stretch` (or no session at all — a drag that began before any click
    ///   stays exactly the documented single-handle drag) → the existing
    ///   `GripStretch`; with more than one hot handle the same command moves
    ///   every hot handle by the drag displacement
    ///   ([`Self::commit_multi_stretch`]);
    /// * `Move` → [`Self::commit_grip_session_move`] by `to - base`;
    /// * `Rotate`/`Scale`/`Mirror` → their own single-transaction commits over
    ///   the whole selection (see the three helpers above), single-hot only: a
    ///   multi-hot drag refuses by name (`grip.multi_mode_pending`).
    ///
    /// Every hot handle is re-validated first: a handle that moved under the
    /// session is `grip.stale_handle`, never a commit against a stale base point.
    pub(super) fn commit_grip_drag_in_mode(&self, drag: GripDrag) -> CadResult<()> {
        let session = self.navigation.grip_session.borrow().clone();
        let Some(session) = session else {
            return self.commit_stretch(drag);
        };
        // A drag of a handle that is not the hot one is its own single-handle
        // stretch: the session describes the *hot* handle, and re-targeting it to
        // another handle would move the base point the user picked. The commit
        // still ends the session, because a written edit can move the hot handle's
        // stored position (and every base point derived from it).
        if !session.contains(drag.id) {
            if session.copy() {
                return Err(Self::grip_copy_pending("Stretch"));
            }
            let result = self.commit_stretch(drag);
            if result.is_ok() {
                self.dismiss_grip_session();
            }
            return result;
        }
        if self.live_session_grips(&session).is_none() {
            return Err(CadError::InvalidInput(format!(
                "{REASON_STALE_HANDLE}: the hot grip no longer matches the geometry"
            )));
        }
        let mode = session.mode();
        if !grip_mode_is_wired(mode) {
            return Err(CadError::Unsupported(format!(
                "{REASON_GRIP_MODE_PENDING}: {mode:?} is not wired by this host"
            )));
        }
        if !session.mode_is_multi_wired() {
            return Err(CadError::Unsupported(format!(
                "{REASON_GRIP_MULTI_MODE_PENDING}: {mode:?} with {} hot grips is not \
                 wired; multi-hot commits in Stretch and Move only",
                session.hot_count()
            )));
        }
        let base = session.base_point().unwrap_or(drag.from);
        let copy = session.copy();
        let result = match mode {
            GripMode::Move => {
                let delta = Point3 {
                    x: drag.to.x - base.x,
                    y: drag.to.y - base.y,
                    z: drag.to.z - base.z,
                };
                self.commit_grip_session_move(delta, copy)
            }
            GripMode::Rotate => self.commit_grip_session_rotate(base, drag.from, drag.to, copy),
            GripMode::Scale => self.commit_grip_session_scale(base, drag.to, copy),
            GripMode::Mirror => self.commit_grip_session_mirror(base, drag.to, copy),
            GripMode::Stretch => {
                if copy {
                    Err(Self::grip_copy_pending("Stretch"))
                } else if session.hot_count() > 1 {
                    self.commit_multi_stretch(&session, drag)
                } else {
                    self.commit_stretch(drag)
                }
            }
        };
        if result.is_ok() {
            self.dismiss_grip_session();
        }
        result
    }

    /// Commit a multi-hot `Stretch`: one `GripStretch` carrying the dragged
    /// handle plus every other hot handle id as `others`.
    ///
    /// The command re-resolves each id against the current geometry and moves
    /// every hot handle by `to - the dragged handle's live position`, each
    /// addressed by its own `kind`/`index`; the whole preflight runs before one
    /// transaction / one undo entry, and a refusal writes nothing. A zero
    /// displacement is the model's documented no-op, mapped to `Ok` exactly like
    /// the single-handle path.
    fn commit_multi_stretch(&self, session: &GripSession, drag: GripDrag) -> CadResult<()> {
        let others = session
            .hot()
            .iter()
            .map(|hot| hot.id)
            .filter(|id| *id != drag.id)
            .collect();
        let result = self.immediate_command(
            CommandId::GripStretch,
            CommandPayload::GripStretch(Box::new(cad_app::GripStretchCommand {
                id: drag.id,
                to: drag.to,
                others,
            })),
        );
        match result {
            Err(CadError::InvalidInput(message))
                if message.starts_with(cad_app::grips::REASON_ZERO_DISPLACEMENT) =>
            {
                Ok(())
            }
            other => other,
        }
    }

    /// The existing single-handle `GripStretch` commit, unchanged.
    fn commit_stretch(&self, drag: GripDrag) -> CadResult<()> {
        let result = self.immediate_command(
            CommandId::GripStretch,
            CommandPayload::GripStretch(Box::new(cad_app::GripStretchCommand {
                id: drag.id,
                to: drag.to,
                others: Vec::new(),
            })),
        );
        match result {
            Err(CadError::InvalidInput(message))
                if message.starts_with(cad_app::grips::REASON_ZERO_DISPLACEMENT) =>
            {
                Ok(())
            }
            other => other,
        }
    }
}

/// Whether a world point is finite (no `NaN`, no infinity).
fn is_point_finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
