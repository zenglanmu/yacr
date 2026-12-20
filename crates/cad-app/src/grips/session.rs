//! The live **grip session**: one (P0) hot grip plus the mode state the five
//! `Stretch → Move → Rotate → Scale → Mirror` modes and their options live in.
//!
//! ## What a session is, and what it is not
//!
//! A **hot** grip is a handle the user has *selected* but not yet dragged. The
//! reference interaction is explicit that a click on a handle does not edit
//! anything: it makes the handle hot (it is then drawn in the hot colour), and
//! the pointer — or the keyboard — decides what happens next. Copying that split
//! is the whole point of this type: [`GripSession`] holds *session* state (which
//! handles are hot, which mode is active, whether Copy is on, where the base
//! point is) and **no geometry at all**. Nothing here opens a transaction, writes
//! an entity, bumps a revision or records an undo entry; a commit is the host's
//! job, through the ordinary command funnel (one command = one transaction = one
//! undo step).
//!
//! ## One member for now (`P0`)
//!
//! [`GripSet`] is a set because multiple hot grips (`Shift`-select) are the
//! documented next step, and a set with one member is the same value as that
//! member. Every accessor is written against the set
//! ([`GripSession::hot_count`], [`GripSession::contains`],
//! [`GripSession::primary`]), so the multi-member path is a host-policy change
//! and not a rewrite of this model. [`GripSession::new`] takes exactly one handle
//! and that is today's only constructor: a *second* hot member cannot be
//! expressed yet, which is the honest P0 boundary rather than a set that silently
//! drops members.
//!
//! ## Which modes can actually be committed
//!
//! The five modes are all *model* modes (the cycle, the options and the base
//! point are complete). Committing them is a different claim, and this module
//! states it once instead of letting the host, the status projection and the
//! menu each guess:
//!
//! * [`GripMode::Stretch`] — wired: the existing single-handle drag
//!   (`GripStretch`) already commits it.
//! * [`GripMode::Move`] — wired: a real translation of the selection, through
//!   the existing `Move` command (one transaction for the whole selection); with
//!   `Copy` on, the same commit goes through the existing `Copy` command instead
//!   (the source is kept and one translated copy is added, still one
//!   transaction/undo step).
//! * [`GripMode::Rotate`] — wired: the whole selection rotates about the session
//!   base (`base → from` is the reference arm, see `grips::transform::rotate_angle`)
//!   through the existing `RotateEntities` command, whose `transform_selection`
//!   preflight refuses the whole selection before any transaction.
//! * [`GripMode::Scale`] — wired: the whole selection scales about the session
//!   base by the base→target XY distance in drawing units (see
//!   `grips::transform::scale_factor`) through `ScaleEntities`, with the same
//!   whole-selection preflight.
//! * [`GripMode::Mirror`] — wired: the axis is session base → drag target; the
//!   default **replaces** the sources (`erase_source = !copy`) and `Copy` keeps
//!   them, through `MirrorEntities` with the full `MirrorOptions` and the
//!   existing `mirror_geometry_with_options` preflight. The host writes the new
//!   entity ids back into the selection so no dead reference survives.
//!
//! All five modes are wired today ([`GRIP_MODE_WIRED`] is all `true`); the
//! pending answer ([`REASON_GRIP_MODE_PENDING`]) remains the capability answer
//! for a mode a host does not wire. A live ghost preview of the transformed
//! geometry is supplied separately by the host (`OverlayInputs::grip_ghost`) and
//! built read-only by `render_scene::grip_ghost_overlay`; the Rotate/Scale/Mirror
//! grip markers still stay on the real handle while the drag is armed, and the
//! ghost never replaces the release command's preflight or transaction.
//!
//! [`grip_mode_is_wired`] / [`GRIP_MODE_WIRED`] are that single answer, and every
//! consumer (the host commit path, `cad_status.gripSession`, the shortcut menu)
//! reads them.
//!
//! ## Copy and the base point
//!
//! `Copy` is a real option inside the mode state: the host toggles it. It is
//! wired for `Move` (the existing `Copy` command) and for `Mirror` (keep the
//! source: `erase_source = false`); `Mirror` with Copy off replaces the source.
//! Stretch's per-handle copy (duplicate the entity and stretch the copy) and the
//! Rotate/Scale copy forms are not wired: a commit with Copy on in `Stretch`,
//! `Rotate` or `Scale` refuses by name ([`REASON_GRIP_COPY_PENDING`]) instead of
//! silently editing the source. The base point is a real session value for
//! non-stretch modes: it defaults to the hot grip, can be armed for a point pick
//! ([`GripSession::begin_base_pick`]) and restored to the hot grip
//! ([`GripSession::reset_base_point`]). `Move`/`Rotate`/`Scale`/`Mirror` use it;
//! `Stretch` ignores it, exactly as the model has always stated.
//!
//! ## The two-level `Esc`
//!
//! The first `Esc` **ends the session** (hot grips, mode, copy and a picked base
//! point are all dropped); it does not cancel a tool and it never touches what
//! was already committed (each commit was its own transaction, so the edits are
//! ordinary undo entries). The second `Esc` is the ordinary cancel. The rule
//! lives here as [`GripSession::dismiss`]'s contract — the *state* half — while
//! the host decides which key press reaches it.

use cad_domain::Point3;

use super::mode::{GripBasePoint, GripMode, GripModeState};
use super::reason_unsupported_kind::{Grip, GripId};

/// The refusal code for a mode whose commit is not wired yet.
///
/// Raised by the host when a gesture would otherwise commit a transform in a
/// [`grip_mode_is_wired`]-false mode. It names the mode so the sentence says
/// *which* one is missing; no transaction is opened and no geometry is written.
pub const REASON_GRIP_MODE_PENDING: &str = "grip.mode_pending";

/// The refusal code for a `Copy` commit that this build cannot perform.
///
/// `Copy` is wired for `Move` (through the ordinary `Copy` command) and for
/// `Mirror` (keep the source, `erase_source = false`). A `Stretch` drag with
/// `Copy` on would need a per-handle copy-and-stretch edit no existing command
/// performs, and the `Rotate`/`Scale` copy forms are not expressed by one
/// transaction yet; both refuse by name rather than silently editing the source.
pub const REASON_GRIP_COPY_PENDING: &str = "grip.copy_pending";

/// Which of the five modes can be **committed** today, in [`super::GRIP_MODE_ORDER`]
/// order (`Stretch`, `Move`, `Rotate`, `Scale`, `Mirror`).
///
/// All five are true: every mode reuses an existing command that already owns
/// its exactness preflight and one-transaction/one-undo shape, and the host
/// commit path passes the mode's own pure parameters. This array is the single
/// source of that answer.
pub const GRIP_MODE_WIRED: [bool; 5] = [true, true, true, true, true];

/// Whether `mode`'s commit is wired (see [`GRIP_MODE_WIRED`]).
///
/// This is a **capability** answer, not a permission one: an unwired mode is
/// still selectable in the cycle (the documented `Space`/`Enter` order has no
/// holes) and its state is still projected, but a commit in it is refused by
/// name instead of being approximated.
#[must_use]
pub const fn grip_mode_is_wired(mode: GripMode) -> bool {
    GRIP_MODE_WIRED[mode.index()]
}

/// The pending-mode refusal text for `mode`, or `None` when it is wired.
///
/// The caller that needs a `CadError` formats it from this; the model itself
/// never allocates.
#[must_use]
pub const fn grip_mode_pending_reason(mode: GripMode) -> Option<&'static str> {
    if grip_mode_is_wired(mode) {
        None
    } else {
        Some(REASON_GRIP_MODE_PENDING)
    }
}

/// One hot handle: the identity the geometry rules take, plus the position the
/// session measured when it became hot.
///
/// The position is kept because the base point of a non-stretch mode defaults to
/// it, and because a later commit can compare its handle's **current** position
/// with this one to notice that something else (undo, a property edit, a plugin)
/// moved the geometry out from under the session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HotGrip {
    /// The handle's identity (entity, kind, ordinal).
    pub id: GripId,
    /// The handle's stored position when it became hot.
    pub position: Point3,
}

impl HotGrip {
    /// The hot handle for `grip`, capturing its position.
    #[must_use]
    pub fn new(grip: Grip) -> Self {
        Self {
            id: grip.id,
            position: grip.position,
        }
    }

    /// Whether this hot handle still names `grip`.
    ///
    /// A same id with a different position is a **stale** session: the geometry
    /// moved without the session knowing, so the base point no longer means what
    /// the user picked.
    #[must_use]
    pub fn matches(&self, grip: Grip) -> bool {
        self.id == grip.id && self.position == grip.position
    }
}

/// The set of hot handles of one session.
///
/// P0 stores exactly one member; the type exists so a later multi-grip step
/// changes this file only, and so every consumer already asks the set questions
/// (`count`, `contains`, `primary`) rather than assuming a lone handle.
#[derive(Debug, Clone, PartialEq)]
pub struct GripSet {
    hot: Vec<HotGrip>,
}

impl GripSet {
    /// A set holding exactly `grip`.
    #[must_use]
    pub fn single(grip: Grip) -> Self {
        Self {
            hot: vec![HotGrip::new(grip)],
        }
    }

    /// The hot handles, in the order they became hot.
    #[must_use]
    pub fn hot(&self) -> &[HotGrip] {
        &self.hot
    }

    /// How many handles are hot (`1` while P0 is the only constructor).
    #[must_use]
    pub fn len(&self) -> usize {
        self.hot.len()
    }

    /// Whether the set is empty. Always `false` for a constructed set; it exists
    /// so a caller does not have to assume a member.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.hot.is_empty()
    }

    /// The **base** handle: the one a non-stretch mode measures from and whose
    /// drag the gesture tracks (the first member, which is the clicked handle).
    ///
    /// `None` only for a set that holds no member, which the constructors never
    /// produce; the accessor is total rather than panicking.
    #[must_use]
    pub fn primary(&self) -> Option<HotGrip> {
        self.hot.first().copied()
    }

    /// Whether `id` is one of the hot handles.
    #[must_use]
    pub fn contains(&self, id: GripId) -> bool {
        self.hot.iter().any(|hot| hot.id == id)
    }
}

/// The live grip session: the hot set and the mode state beside it.
///
/// Construction is the click path's result ("this handle is hot now"); every
/// other operation is a pure state step. The host holds one of these while a
/// handle is hot and drops it when the gesture ends (a commit, a second click, or
/// the first `Esc`).
#[derive(Debug, Clone, PartialEq)]
pub struct GripSession {
    set: GripSet,
    mode: GripModeState,
    base_pick_pending: bool,
}

impl GripSession {
    /// A fresh session for one hot handle: `Stretch`, no Copy, base point = the
    /// hot handle itself (the mode-state default).
    #[must_use]
    pub fn new(grip: Grip) -> Self {
        Self {
            set: GripSet::single(grip),
            mode: GripModeState::new(),
            base_pick_pending: false,
        }
    }

    /// The hot set.
    #[must_use]
    pub fn set(&self) -> &GripSet {
        &self.set
    }

    /// The base handle (the clicked one).
    #[must_use]
    pub fn primary(&self) -> Option<HotGrip> {
        self.set.primary()
    }

    /// How many handles are hot.
    #[must_use]
    pub fn hot_count(&self) -> usize {
        self.set.len()
    }

    /// Whether `id` is hot in this session.
    #[must_use]
    pub fn contains(&self, id: GripId) -> bool {
        self.set.contains(id)
    }

    /// The active mode.
    #[must_use]
    pub const fn mode(&self) -> GripMode {
        self.mode.mode()
    }

    /// The whole mode state (mode, copy flag, base-point choice).
    #[must_use]
    pub const fn mode_state(&self) -> GripModeState {
        self.mode
    }

    /// Whether Copy is on (an option **within** the mode, never a mode).
    #[must_use]
    pub const fn copy(&self) -> bool {
        self.mode.copy()
    }

    /// The base-point choice (the hot handle, or a picked point).
    #[must_use]
    pub const fn base(&self) -> GripBasePoint {
        self.mode.base()
    }

    /// The world point the non-stretch modes measure from.
    ///
    /// The picked point when one was set, otherwise the base hot handle's
    /// position. `None` only when the set holds no member.
    #[must_use]
    pub fn base_point(&self) -> Option<Point3> {
        self.primary()
            .map(|hot| self.mode.base_point_for(hot.position))
    }

    /// Whether the active mode's commit is wired ([`grip_mode_is_wired`]).
    #[must_use]
    pub const fn mode_is_wired(&self) -> bool {
        grip_mode_is_wired(self.mode.mode())
    }

    /// Whether the `Base point` option is waiting for a point pick.
    ///
    /// Arming is a pure state step: the next primary click in the drawing
    /// supplies the point (the host resolves it and calls
    /// [`GripSession::set_base_point`]). The flag is cleared by a successful
    /// pick, by [`GripSession::reset_base_point`], by
    /// [`GripSession::cancel_base_pick`] and by dismissing the session.
    #[must_use]
    pub const fn base_pick_pending(&self) -> bool {
        self.base_pick_pending
    }

    /// Arm the `Base point` option so the next click picks the base point.
    pub fn begin_base_pick(&mut self) {
        self.base_pick_pending = true;
    }

    /// Drop a pending base-point pick without changing the base point.
    pub fn cancel_base_pick(&mut self) {
        self.base_pick_pending = false;
    }

    /// Cycle to the next mode (`Space`/`Enter`); copy and base point survive.
    pub fn next_mode(&mut self) -> GripMode {
        self.mode.next_mode()
    }

    /// Step back one mode; copy and base point survive.
    pub fn previous_mode(&mut self) -> GripMode {
        self.mode.previous_mode()
    }

    /// Set the mode directly; copy and base point survive.
    pub fn set_mode(&mut self, mode: GripMode) {
        self.mode.set_mode(mode);
    }

    /// Flip Copy and return the new value; the mode is untouched.
    pub fn toggle_copy(&mut self) -> bool {
        self.mode.toggle_copy()
    }

    /// Replace the base point with a picked point; a non-finite point is refused
    /// by name ([`super::REASON_NON_FINITE_TARGET`]) and the previous base point
    /// is kept. A successful pick ends a pending base-point pick.
    pub fn set_base_point(&mut self, point: Point3) -> Result<(), &'static str> {
        let result = self.mode.set_base_point(point);
        if result.is_ok() {
            self.base_pick_pending = false;
        }
        result
    }

    /// Return the base point to the hot handle and drop any pending pick.
    pub fn reset_base_point(&mut self) {
        self.mode.reset_base_point();
        self.base_pick_pending = false;
    }

    /// End the session (the first `Esc`): every piece of session state is
    /// dropped and **nothing** that was already committed is touched.
    ///
    /// Taking `self` by value is the contract: the value cannot be used after a
    /// dismissal, so a caller cannot "clear" a session and then keep committing
    /// in its stale mode. Committed edits live in the drawing's own undo history,
    /// which this model never reads or writes.
    #[must_use]
    pub fn dismiss(self) -> GripSessionEnd {
        GripSessionEnd {
            hot_count: self.set.len(),
            mode: self.mode.mode(),
            copy: self.mode.copy(),
        }
    }

    /// Whether this session's hot handle still names `grip` (identity **and**
    /// position), i.e. whether a commit may use it.
    ///
    /// A false answer is [`super::REASON_STALE_HANDLE`]'s situation: the geometry
    /// changed under the session, so the base point and the stored position no
    /// longer describe the same handle.
    #[must_use]
    pub fn matches(&self, grip: Grip) -> bool {
        self.primary().is_some_and(|hot| hot.matches(grip))
    }
}

/// What a dismissed session was, for the host's own bookkeeping (nothing here is
/// persisted or projected).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GripSessionEnd {
    /// How many handles were hot when it ended.
    pub hot_count: usize,
    /// The mode it ended in.
    pub mode: GripMode,
    /// Whether Copy was on when it ended.
    pub copy: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grips::mode::GRIP_MODE_ORDER;
    use crate::grips::reason_unsupported_kind::GripKind;
    use crate::grips::REASON_NON_FINITE_TARGET;
    use cad_domain::EntityId;

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn grip(index: u8, position: Point3) -> Grip {
        Grip {
            id: GripId {
                entity: EntityId(7),
                kind: GripKind::Endpoint,
                index,
            },
            position,
        }
    }

    /// A new session is one hot handle in `Stretch`, not copying, based on it.
    #[test]
    fn a_new_session_holds_one_hot_grip_in_stretch() {
        let at = point(2.0, -3.0, 0.5);
        let session = GripSession::new(grip(0, at));
        assert_eq!(session.hot_count(), 1);
        assert_eq!(session.mode(), GripMode::Stretch);
        assert!(!session.copy());
        assert_eq!(session.base(), GripBasePoint::SelectedGrip);
        assert_eq!(session.base_point(), Some(at));
        assert!(session.contains(grip(0, at).id));
        assert!(
            !session.contains(grip(1, at).id),
            "the other handle is not hot"
        );
        assert!(session.mode_is_wired(), "Stretch is wired");
    }

    /// The cycle visits all five modes and keeps Copy and the picked base point.
    #[test]
    fn cycling_keeps_copy_and_the_base_point() {
        let at = point(1.0, 2.0, 0.0);
        let mut session = GripSession::new(grip(0, at));
        assert!(session.toggle_copy());
        let picked = point(9.0, -4.0, 1.5);
        session.set_base_point(picked).expect("a finite pick");
        for expected in GRIP_MODE_ORDER.iter().skip(1) {
            assert_eq!(session.next_mode(), *expected);
            assert!(session.copy(), "copy survives the cycle");
            assert_eq!(session.base_point(), Some(picked));
            assert_eq!(session.hot_count(), 1);
        }
        assert_eq!(session.next_mode(), GripMode::Stretch, "the cycle wraps");
    }

    /// `Enter`/`Space` step is a state step only: the geometry is not involved.
    #[test]
    fn the_cycle_is_a_pure_state_step() {
        let at = point(0.0, 0.0, 0.0);
        let before = GripSession::new(grip(0, at));
        let mut after = before.clone();
        after.next_mode();
        after.toggle_copy();
        assert_eq!(before, GripSession::new(grip(0, at)));
        assert_ne!(before, after);
    }

    /// All five modes are wired; none reports pending.
    #[test]
    fn all_five_modes_can_be_committed() {
        assert_eq!(GRIP_MODE_WIRED, [true, true, true, true, true]);
        for mode in GRIP_MODE_ORDER {
            assert!(grip_mode_is_wired(mode), "{mode:?}");
            assert_eq!(grip_mode_pending_reason(mode), None, "{mode:?} is wired");
        }
        let mut session = GripSession::new(grip(0, point(0.0, 0.0, 0.0)));
        for mode in GRIP_MODE_ORDER {
            session.set_mode(mode);
            assert!(session.mode_is_wired(), "{mode:?}");
        }
    }

    /// A stale handle (same id, moved position) does not match the session.
    #[test]
    fn a_moved_handle_no_longer_matches_the_session() {
        let at = point(5.0, 5.0, 0.0);
        let session = GripSession::new(grip(0, at));
        assert!(session.matches(grip(0, at)));
        assert!(!session.matches(grip(0, point(6.0, 5.0, 0.0))), "moved");
        assert!(!session.matches(grip(1, at)), "another handle");
    }

    /// Dismissing reports what ended and cannot be reused afterwards.
    #[test]
    fn dismissing_reports_the_ended_state() {
        let mut session = GripSession::new(grip(0, point(1.0, 1.0, 0.0)));
        session.next_mode();
        session.toggle_copy();
        let end = session.dismiss();
        assert_eq!(end.hot_count, 1);
        assert_eq!(end.mode, GripMode::Move);
        assert!(end.copy);
    }

    /// The Base point option arms a pick, the pick clears it, and restoring the
    /// selected grip also drops a pending pick.
    #[test]
    fn the_base_point_pick_is_a_pending_state_with_an_explicit_restore() {
        let at = point(1.0, 2.0, 0.0);
        let mut session = GripSession::new(grip(0, at));
        assert!(!session.base_pick_pending());
        session.begin_base_pick();
        assert!(session.base_pick_pending());
        assert_eq!(session.base(), GripBasePoint::SelectedGrip);

        let picked = point(4.0, 5.0, 0.0);
        session.set_base_point(picked).expect("a finite pick");
        assert!(
            !session.base_pick_pending(),
            "a successful pick ends the arm"
        );
        assert_eq!(session.base(), GripBasePoint::Picked(picked));

        session.begin_base_pick();
        session.reset_base_point();
        assert!(session.base().is_selected_grip());
        assert!(
            !session.base_pick_pending(),
            "restore drops the pending pick"
        );
        assert_eq!(session.base_point(), Some(at));

        session.begin_base_pick();
        session.cancel_base_pick();
        assert!(!session.base_pick_pending());
        assert!(session.base().is_selected_grip());
    }

    /// A non-finite pick is refused without losing the pending arm or the old
    /// base point.
    #[test]
    fn a_refused_base_point_pick_keeps_the_pending_arm() {
        let at = point(0.0, 0.0, 0.0);
        let mut session = GripSession::new(grip(0, at));
        session.begin_base_pick();
        assert_eq!(
            session.set_base_point(point(f64::NAN, 0.0, 0.0)),
            Err(REASON_NON_FINITE_TARGET)
        );
        assert!(session.base_pick_pending());
        assert_eq!(session.base_point(), Some(at));
    }

    /// Stretch ignores a picked base point while Move/Copy have a stable reason
    /// for the one copy form this build cannot commit yet.
    #[test]
    fn the_copy_pending_reason_is_a_stable_grip_code() {
        assert_eq!(REASON_GRIP_COPY_PENDING, "grip.copy_pending");
        assert!(REASON_GRIP_COPY_PENDING.starts_with("grip."));
    }
}
