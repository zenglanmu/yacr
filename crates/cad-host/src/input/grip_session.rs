//! Host-side **grip session**: the click that makes a handle hot, the
//! `Space`/`Enter` mode cycle, the two-level `Esc`, and the `Move` commit.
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
//! ## Committing: `Stretch` and `Move` are real, the rest refuse by name
//!
//! * `Stretch` — the existing drag commit (`GripStretch`, one transaction).
//! * `Move` — [`HostCore::commit_grip_session_move`] translates the **whole
//!   selection** by `target - base` through the ordinary `Move` command: one
//!   transaction, one undo entry, and `transform_selection`'s own preflight
//!   refuses the whole command (writing nothing) when a selected entity cannot be
//!   transformed exactly.
//! * `Rotate`/`Scale`/`Mirror` — `grip_mode_is_wired` is false, so a gesture that
//!   would commit one is refused by name (`grip.mode_pending`) **before** any
//!   transaction. Their marker preview would have to show the transformed
//!   geometry, and this build has no ghost channel yet: a mode that moves the
//!   handle marker while the drawing stays put would be a lie, so the refusal is
//!   the honest answer until the preview exists.
//!
//! Nothing here re-derives geometry: the mode answer comes from `cad_app`, the
//! commit goes through the command funnel, and the selection is the session's own.

use super::*;
use crate::core::GripDrag;
use cad_app::grips::{
    grip_mode_is_wired, grips_for_entity, Grip, GripSession, REASON_GRIP_MODE_PENDING,
    REASON_STALE_HANDLE,
};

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

    /// The live session's handle, re-resolved against the entity's **current**
    /// geometry.
    ///
    /// `None` when the session's entity no longer exists or no longer exposes
    /// that handle at that position: the session is stale, and a commit must not
    /// apply a base point that describes a handle which moved without it.
    fn live_session_grip(&self, session: &GripSession) -> Option<Grip> {
        let hot = session.primary()?;
        let c = self.controller.borrow();
        let drawing = c.drawing()?;
        let entity = drawing.entity(hot.id.entity)?;
        let grip = grips_for_entity(entity)
            .into_iter()
            .find(|grip| grip.id == hot.id)?;
        session.matches(grip).then_some(grip)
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
    /// empty transaction and no empty undo entry exist.
    fn commit_grip_session_move(&self, delta: Point3) -> CadResult<()> {
        if delta.x == 0.0 && delta.y == 0.0 && delta.z == 0.0 {
            return Ok(());
        }
        let refs = self.controller.borrow().session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{REASON_STALE_HANDLE}: the grip session has no selection to move"
            )));
        }
        self.immediate_command(
            CommandId::MoveEntities,
            CommandPayload::Move { refs, delta },
        )
    }

    /// Commit the released drag in the hot session's active mode.
    ///
    /// `stretch` is the drag the existing single-handle commit builds; this is
    /// the one place the mode decides what that drag *means*:
    ///
    /// * `Stretch` (or no session at all — a drag that began before any click
    ///   stays exactly the documented single-handle drag) → the existing
    ///   `GripStretch`;
    /// * `Move` → [`Self::commit_grip_session_move`] by `to - base`;
    /// * `Rotate`/`Scale`/`Mirror` → the named pending refusal, before any
    ///   transaction.
    ///
    /// The session's handle is re-validated first: a handle that moved under the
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
            let result = self.commit_stretch(drag);
            if result.is_ok() {
                self.dismiss_grip_session();
            }
            return result;
        }
        if self.live_session_grip(&session).is_none() {
            return Err(CadError::InvalidInput(format!(
                "{REASON_STALE_HANDLE}: the hot grip no longer matches the geometry"
            )));
        }
        let mode = session.mode();
        if !grip_mode_is_wired(mode) {
            return Err(CadError::Unsupported(format!(
                "{REASON_GRIP_MODE_PENDING}: {mode:?} has no grip preview yet"
            )));
        }
        if mode == cad_app::grips::GripMode::Move {
            let base = session.base_point().unwrap_or(drag.from);
            let delta = Point3 {
                x: drag.to.x - base.x,
                y: drag.to.y - base.y,
                z: drag.to.z - base.z,
            };
            let result = self.commit_grip_session_move(delta);
            if result.is_ok() {
                self.dismiss_grip_session();
            }
            return result;
        }
        let result = self.commit_stretch(drag);
        if result.is_ok() {
            self.dismiss_grip_session();
        }
        result
    }

    /// The existing single-handle `GripStretch` commit, unchanged.
    fn commit_stretch(&self, drag: GripDrag) -> CadResult<()> {
        let result = self.immediate_command(
            CommandId::GripStretch,
            CommandPayload::GripStretch(Box::new(cad_app::GripStretchCommand {
                id: drag.id,
                to: drag.to,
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
