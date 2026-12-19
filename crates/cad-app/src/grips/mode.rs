//! Grip **modes** and the mode-session state — the pure, zero-write half of the
//! multi-mode grip interaction.
//!
//! ## The documented cycle
//!
//! A selected grip starts in [`GripMode::Stretch`]. Each `Space`/`Enter` advances
//! to the next mode of [`GRIP_MODE_ORDER`], and the cycle never ends:
//!
//! `Stretch → Move → Rotate → Scale → Mirror → Stretch → …`
//!
//! The order is the one recorded by the reference help ("the grip mode order
//! is: Stretch / Move / Rotate / Scale / Mirror", captured in `NOTES-ROUND15`
//! §1.3). It lives here, once, so a later host key path, status projection and
//! grip menu cannot drift from each other: [`GripMode::next`],
//! [`GripMode::previous`] and [`GRIP_MODE_ORDER`] are the same sequence in two
//! directions.
//!
//! ## Copy and the base point are **not** modes
//!
//! * **`Copy`** is an option *within* every mode, not a sixth mode: the reference
//!   help is explicit that "Copy is not a grip mode". [`GripMode`] therefore has
//!   no `Copy` variant, and [`GripModeState`] carries the copy flag beside the
//!   mode instead — entering another mode never turns copying on or off.
//! * **The base point** is the point a non-stretch mode is computed around. It
//!   defaults to the grip that was selected (the behaviour the current single
//!   drag already has: `GripDrag::from`), and the "Base point" option lets the
//!   user replace it with a picked point during any mode. That is
//!   [`GripBasePoint`] / [`GripModeState::set_base_point`], again a value beside
//!   the mode. `Copy` and the base point survive mode cycling.
//!
//! ## What this module deliberately does not do
//!
//! It is state only: no drawing, no transaction, no history, no marker, no host
//! event and no command. Cycling a mode here returns a value and writes nothing
//! (a contract test pins that only the in-memory state changes). The decisions
//! that need a host are recorded here and implemented there:
//!
//! * `Space`/`Enter` are what a host calls [`GripModeState::next_mode`] for. The
//!   host's routing lives in `cad-host` (`input/grip_session.rs`), where the
//!   session value beside this mode state is held.
//! * `Esc` discards the uncommitted session state and **keeps** edits already
//!   committed by a click (one commit = one transaction = one undo step, as the
//!   existing `GRIPSTRETCH` contract states). The two-level rule is implemented
//!   by the host, which owns the session; `grips/session.rs` holds the state
//!   half.
//! * A multi-selection whose objects share a coincident grip offers modes only,
//!   with no object- or grip-specific options. That rule is applied by
//!   `grips/menu.rs` to object-specific rows; the mode list itself is always the
//!   same five entries.
//!
//! [`GripModeState`] is `Copy`, so a caller can snapshot it before a pure step
//! (a key press, a preview) and keep the previous state for free. Nothing in this
//! module allocates, reads a clock, or depends on a session.

use cad_domain::Point3;

use super::REASON_NON_FINITE_TARGET;

/// One of the five grip modes, in the documented cycle order.
///
/// The variant order is the cycle order and is restated by [`GRIP_MODE_ORDER`];
/// `Stretch` is the mode every grip starts in. There is deliberately **no**
/// `Copy` variant and no `BasePoint` variant: those are options inside a mode
/// (see [`GripModeState`]), not modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GripMode {
    /// The default mode: dragging changes the geometry the way the single-handle
    /// rules in `grips/drag.rs` describe (a line endpoint, a vertex, a radius, …).
    Stretch,
    /// Translate the edited geometry by `to - base`.
    Move,
    /// Rotate the edited geometry around the base point.
    Rotate,
    /// Scale the edited geometry around the base point.
    Scale,
    /// Reflect the edited geometry about the base-point-to-target axis.
    Mirror,
}

/// The five modes in the documented order, `Stretch → Move → Rotate → Scale →
/// Mirror`.
///
/// This is the only place the order exists: [`GripMode::next`] and
/// [`GripMode::previous`] walk this array, so a menu that lists the modes and the
/// `Space`/`Enter` cycle can never disagree about the sequence.
pub const GRIP_MODE_ORDER: [GripMode; 5] = [
    GripMode::Stretch,
    GripMode::Move,
    GripMode::Rotate,
    GripMode::Scale,
    GripMode::Mirror,
];

impl GripMode {
    /// The next mode of the cycle; `Mirror` wraps to `Stretch`.
    ///
    /// Pure and total: the cycle is infinite in both directions by design, so a
    /// caller never has to special-case the last mode.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Stretch => Self::Move,
            Self::Move => Self::Rotate,
            Self::Rotate => Self::Scale,
            Self::Scale => Self::Mirror,
            Self::Mirror => Self::Stretch,
        }
    }

    /// The previous mode of the cycle; `Stretch` wraps to `Mirror`.
    ///
    /// The exact inverse of [`GripMode::next`]: `mode.previous().next() == mode`
    /// for every mode (a contract test pins it). A backwards cycle is not itself
    /// a documented key path; it exists so a future `Shift+Enter` or a menu that
    /// walks the list backwards can reuse the same table.
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::Stretch => Self::Mirror,
            Self::Move => Self::Stretch,
            Self::Rotate => Self::Move,
            Self::Scale => Self::Rotate,
            Self::Mirror => Self::Scale,
        }
    }

    /// The mode's position in [`GRIP_MODE_ORDER`], `0` for `Stretch`.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Stretch => 0,
            Self::Move => 1,
            Self::Rotate => 2,
            Self::Scale => 3,
            Self::Mirror => 4,
        }
    }

    /// The stable catalogue key for this mode's label.
    ///
    /// No i18n text is added by this module: these are the keys a later UI lane
    /// must map. Removing or renaming one is a wire change, not a local edit.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Stretch => "grip.mode.stretch",
            Self::Move => "grip.mode.move",
            Self::Rotate => "grip.mode.rotate",
            Self::Scale => "grip.mode.scale",
            Self::Mirror => "grip.mode.mirror",
        }
    }

    /// The locale-neutral **token** for this mode (`stretch`, `move`, …).
    ///
    /// This is the value `cad_status.gripSession.mode` carries: a status field is
    /// a fact about the host, not a translated label, so the chrome maps the token
    /// to its catalog entry (`grip.mode.<token>`) instead of receiving text the
    /// host had to localize. A token is part of the wire contract: renaming one is
    /// a wire change, exactly like [`Self::key`].
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Stretch => "stretch",
            Self::Move => "move",
            Self::Rotate => "rotate",
            Self::Scale => "scale",
            Self::Mirror => "mirror",
        }
    }
}

/// Where the non-stretch modes measure from.
///
/// The default is the grip that was selected, which is what the current
/// single-handle drag uses. The "Base point" option replaces it with a picked
/// point **without leaving the current mode**; the picked point is kept while
/// the mode cycles, and only a new gesture (or [`GripModeState::reset_base_point`])
/// returns to the selected grip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GripBasePoint {
    /// The selected grip's own position (the default).
    SelectedGrip,
    /// A finite point the user picked with the "Base point" option.
    Picked(Point3),
}

impl GripBasePoint {
    /// The actual base point for a gesture whose selected grip sits at `grip`.
    ///
    /// Pure: it does not test which mode is active, because the base point means
    /// the same thing in `Move`, `Rotate`, `Scale` and `Mirror`. `Stretch`
    /// ignores it (its rules are per-handle), and this model does not pretend
    /// otherwise by applying the base point to a stretch.
    #[must_use]
    pub fn resolve(self, grip: Point3) -> Point3 {
        match self {
            Self::SelectedGrip => grip,
            Self::Picked(point) => point,
        }
    }

    /// Whether the base point is still the selected grip (the default).
    #[must_use]
    pub const fn is_selected_grip(self) -> bool {
        matches!(self, Self::SelectedGrip)
    }

    /// The picked point, when the base point was changed.
    #[must_use]
    pub const fn picked(self) -> Option<Point3> {
        match self {
            Self::SelectedGrip => None,
            Self::Picked(point) => Some(point),
        }
    }
}

/// The live state of one grip session: the mode, the copy flag and the base
/// point.
///
/// This is the model a host will hold while a grip is hot. It has no notion of
/// "committed" or "cancelled" — those are transitions a host owns — but it does
/// fix the semantics that are easy to get wrong:
///
/// * the session starts in `Stretch`, not copying, on the selected grip;
/// * [`GripModeState::next_mode`] / [`GripModeState::previous_mode`] change the
///   mode **only** (copy and base point survive);
/// * [`GripModeState::set_copy`] / [`GripModeState::toggle_copy`] change the copy
///   flag **only** (the mode survives), because copy is not a mode;
/// * [`GripModeState::set_base_point`] refuses a non-finite point by name
///   ([`REASON_NON_FINITE_TARGET`]) and keeps the previous base point, so a
///   `NaN` pick cannot silently poison a later transform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GripModeState {
    mode: GripMode,
    copy: bool,
    base: GripBasePoint,
}

impl Default for GripModeState {
    fn default() -> Self {
        Self::new()
    }
}

impl GripModeState {
    /// A fresh session: `Stretch`, not copying, base point = the selected grip.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            mode: GripMode::Stretch,
            copy: false,
            base: GripBasePoint::SelectedGrip,
        }
    }

    /// The current mode.
    #[must_use]
    pub const fn mode(self) -> GripMode {
        self.mode
    }

    /// Whether the copy option is on for this session.
    #[must_use]
    pub const fn copy(self) -> bool {
        self.copy
    }

    /// The current base-point choice.
    #[must_use]
    pub const fn base(self) -> GripBasePoint {
        self.base
    }

    /// Advance to the next mode and return it; copy and base point are kept.
    pub fn next_mode(&mut self) -> GripMode {
        self.mode = self.mode.next();
        self.mode
    }

    /// Step to the previous mode and return it; copy and base point are kept.
    pub fn previous_mode(&mut self) -> GripMode {
        self.mode = self.mode.previous();
        self.mode
    }

    /// Set the mode directly (the menu's "click a mode" path); copy and base
    /// point are kept.
    pub fn set_mode(&mut self, mode: GripMode) {
        self.mode = mode;
    }

    /// Set the copy flag; the mode is untouched.
    pub fn set_copy(&mut self, copy: bool) {
        self.copy = copy;
    }

    /// Flip the copy flag and return the new value; the mode is untouched.
    pub fn toggle_copy(&mut self) -> bool {
        self.copy = !self.copy;
        self.copy
    }

    /// Replace the base point with a picked point; the mode is untouched.
    ///
    /// Only a finite point is accepted. A non-finite pick returns
    /// [`REASON_NON_FINITE_TARGET`] and leaves the previous base point in place:
    /// the model never stores a point that would turn every later transform into
    /// `NaN`, and it never clamps one to a fabricated value.
    pub fn set_base_point(&mut self, point: Point3) -> Result<(), &'static str> {
        if !super::is_finite(point) {
            return Err(REASON_NON_FINITE_TARGET);
        }
        self.base = GripBasePoint::Picked(point);
        Ok(())
    }

    /// Return to the default base point (the selected grip).
    pub fn reset_base_point(&mut self) {
        self.base = GripBasePoint::SelectedGrip;
    }

    /// The base point actually used, given the selected grip's position.
    #[must_use]
    pub fn base_point_for(self, grip: Point3) -> Point3 {
        self.base.resolve(grip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    /// The order is the documented one, and `index` agrees with the array.
    #[test]
    fn the_mode_order_is_stretch_move_rotate_scale_mirror() {
        assert_eq!(
            GRIP_MODE_ORDER,
            [
                GripMode::Stretch,
                GripMode::Move,
                GripMode::Rotate,
                GripMode::Scale,
                GripMode::Mirror,
            ]
        );
        for (index, mode) in GRIP_MODE_ORDER.iter().enumerate() {
            assert_eq!(mode.index(), index, "{mode:?} has the wrong index");
        }
    }

    /// `next` walks the array and wraps; five steps return to the start.
    #[test]
    fn next_cycles_through_all_five_modes_and_wraps_to_stretch() {
        let mut mode = GripMode::Stretch;
        for (index, expected) in GRIP_MODE_ORDER.iter().enumerate() {
            assert_eq!(mode, *expected, "step {index} of the cycle");
            assert_eq!(
                mode.next(),
                GRIP_MODE_ORDER[(index + 1) % GRIP_MODE_ORDER.len()],
                "next from {mode:?}"
            );
            mode = mode.next();
        }
        assert_eq!(mode, GripMode::Stretch, "five steps return to Stretch");
    }

    /// `previous` is the exact inverse of `next` for every mode.
    #[test]
    fn previous_inverts_next_for_every_mode() {
        for mode in GRIP_MODE_ORDER {
            assert_eq!(mode.previous().next(), mode);
            assert_eq!(mode.next().previous(), mode);
            assert_eq!(
                mode.previous(),
                GRIP_MODE_ORDER[(mode.index() + GRIP_MODE_ORDER.len() - 1) % GRIP_MODE_ORDER.len()]
            );
        }
    }

    /// The label keys are distinct and stable, and each names its own mode.
    #[test]
    fn every_mode_has_a_distinct_stable_key() {
        let mut keys: Vec<&'static str> = GRIP_MODE_ORDER.iter().map(|mode| mode.key()).collect();
        assert_eq!(keys.len(), 5);
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 5, "two modes share a label key");
        assert_eq!(GripMode::Stretch.key(), "grip.mode.stretch");
        assert_eq!(GripMode::Mirror.key(), "grip.mode.mirror");
    }

    /// A fresh session is Stretch, not copying, based on the selected grip.
    #[test]
    fn a_new_session_starts_in_stretch_without_copy_on_the_selected_grip() {
        let state = GripModeState::new();
        assert_eq!(state, GripModeState::default());
        assert_eq!(state.mode(), GripMode::Stretch);
        assert!(!state.copy());
        assert_eq!(state.base(), GripBasePoint::SelectedGrip);
        assert!(state.base().is_selected_grip());
        assert_eq!(state.base().picked(), None);
        let grip = point(1.5, -2.25, 0.5);
        assert_eq!(state.base_point_for(grip), grip);
    }

    /// Cycling changes the mode only: copy and the picked base point survive.
    #[test]
    fn cycling_preserves_copy_and_the_picked_base_point() {
        let mut state = GripModeState::new();
        state.set_copy(true);
        let picked = point(9.5, -3.25, 1.0);
        state.set_base_point(picked).expect("finite pick");
        for _ in 0..GRIP_MODE_ORDER.len() {
            let expected = state.mode().next();
            assert_eq!(state.next_mode(), expected);
            assert!(state.copy(), "copy must survive mode cycling");
            assert_eq!(state.base(), GripBasePoint::Picked(picked));
            assert_eq!(state.base_point_for(point(0.0, 0.0, 0.0)), picked);
        }
        assert_eq!(state.mode(), GripMode::Stretch, "a full cycle returns");
        for _ in 0..GRIP_MODE_ORDER.len() {
            state.previous_mode();
            assert!(state.copy(), "copy must survive a backwards cycle");
            assert_eq!(state.base(), GripBasePoint::Picked(picked));
        }
    }

    /// Copy is not a mode: toggling it never moves the mode, and setting the
    /// mode never moves the flag.
    #[test]
    fn copy_is_not_a_mode() {
        let mut state = GripModeState::new();
        assert!(state.toggle_copy());
        assert!(state.copy());
        assert_eq!(state.mode(), GripMode::Stretch);
        assert!(!state.toggle_copy());
        assert!(!state.copy());
        state.set_mode(GripMode::Mirror);
        assert_eq!(state.mode(), GripMode::Mirror);
        assert!(!state.copy());
        state.set_copy(true);
        assert_eq!(state.mode(), GripMode::Mirror);
    }

    /// Setting the mode directly leaves copy and the base point untouched.
    #[test]
    fn setting_a_mode_keeps_copy_and_the_base_point() {
        let mut state = GripModeState::new();
        state.set_copy(true);
        let picked = point(-1.25, 2.5, 0.0);
        state.set_base_point(picked).expect("finite pick");
        state.set_mode(GripMode::Scale);
        assert_eq!(state.mode(), GripMode::Scale);
        assert!(state.copy());
        assert_eq!(state.base(), GripBasePoint::Picked(picked));
    }

    /// A non-finite pick is refused by name and the old base point is kept.
    #[test]
    fn a_non_finite_base_point_is_refused_and_keeps_the_previous_base() {
        let mut state = GripModeState::new();
        let picked = point(4.0, 5.0, 6.0);
        state.set_base_point(picked).expect("finite pick");
        let bad = point(f64::NAN, 0.0, 0.0);
        assert_eq!(
            state.set_base_point(bad),
            Err(REASON_NON_FINITE_TARGET),
            "a NaN base point must be refused, not stored or clamped"
        );
        assert_eq!(state.base(), GripBasePoint::Picked(picked));
        let infinite = point(0.0, f64::INFINITY, 0.0);
        assert_eq!(
            state.set_base_point(infinite),
            Err(REASON_NON_FINITE_TARGET)
        );
        assert_eq!(state.base(), GripBasePoint::Picked(picked));
    }

    /// Resetting returns to the selected grip after a picked point.
    #[test]
    fn resetting_the_base_point_returns_to_the_selected_grip() {
        let mut state = GripModeState::new();
        state
            .set_base_point(point(1.0, 2.0, 3.0))
            .expect("finite pick");
        assert!(!state.base().is_selected_grip());
        state.reset_base_point();
        assert!(state.base().is_selected_grip());
        let grip = point(7.5, 8.25, 9.125);
        assert_eq!(state.base_point_for(grip), grip);
    }

    /// The base point is a session value, not a document one: cycling and
    /// copying are pure state transitions (no drawing is involved at all).
    #[test]
    fn mode_state_steps_are_pure_state_transitions() {
        let before = GripModeState::new();
        let mut after = before;
        after.next_mode();
        after.toggle_copy();
        after
            .set_base_point(point(1.0, 1.0, 1.0))
            .expect("finite pick");
        assert_eq!(
            before,
            GripModeState::new(),
            "the previous snapshot is intact"
        );
        assert_ne!(before, after);
        assert_eq!(before.mode(), GripMode::Stretch);
        assert!(!before.copy());
        assert!(before.base().is_selected_grip());
    }
}
