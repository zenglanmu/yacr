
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

/// The refusal code for `Rotate`/`Scale`/`Mirror` committed with more than one
/// hot handle.
///
/// Those modes have no multi-hot semantics wired yet (only `Stretch` moves every
/// hot handle and `Move` translates the whole selection); refusing by name keeps
/// a multi-hot drag from silently treating the set as one handle. No transaction
/// is opened and no geometry is written.
pub const REASON_GRIP_MULTI_MODE_PENDING: &str = "grip.multi_mode_pending";

/// Which of the five modes can be **committed** today, in [`super::GRIP_MODE_ORDER`]
/// order (`Stretch`, `Move`, `Rotate`, `Scale`, `Mirror`).
///
/// All five are true: every mode reuses an existing command that already owns
/// its exactness preflight and one-transaction/one-undo shape, and the host
/// commit path passes the mode's own pure parameters. This array is the single
/// source of that answer.
pub const GRIP_MODE_WIRED: [bool; 5] = [true, true, true, true, true];

/// Which modes have a wired **multi-hot** (more than one hot handle) commit, in
/// [`super::GRIP_MODE_ORDER`] order.
///
/// `Stretch` moves every hot handle by the same displacement (index-addressed)
/// and `Move` translates the whole selection; `Rotate`, `Scale` and `Mirror` are
/// single-hot only and refuse by name
/// ([`REASON_GRIP_MULTI_MODE_PENDING`]) when more than one handle is hot.
pub const GRIP_MODE_MULTI_WIRED: [bool; 5] = [true, true, false, false, false];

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

/// Whether `mode` has a wired commit with **more than one** hot handle (see
/// [`GRIP_MODE_MULTI_WIRED`]).
#[must_use]
pub const fn grip_mode_multi_is_wired(mode: GripMode) -> bool {
    GRIP_MODE_MULTI_WIRED[mode.index()]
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

/// The set of hot handles of one session (one or more, ordered by becoming hot).
///
/// Members are keyed by [`GripId`]: a coincident vertex at another index is
/// another member, and adding an id already present is a no-op rather than a
/// duplicate. See the module doc for the multi-hot contract.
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

    /// An empty set (no hot handle). The host dismisses a session whose set
    /// becomes empty; the model keeps the accessors total either way.
    #[must_use]
    pub fn empty() -> Self {
        Self { hot: Vec::new() }
    }

    /// The hot handles, in the order they became hot.
    #[must_use]
    pub fn hot(&self) -> &[HotGrip] {
        &self.hot
    }

    /// How many handles are hot (one after a plain click, more after the host's
    /// `Shift`-click toggles; zero only after the last member was removed).
    #[must_use]
    pub fn len(&self) -> usize {
        self.hot.len()
    }

    /// Whether the set is empty (possible after removing the last hot handle;
    /// the host then drops the session).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.hot.is_empty()
    }

    /// The **base** handle: the one a non-stretch mode measures from and whose
    /// drag the gesture tracks (the first member, which is the clicked handle).
    ///
    /// Removing it promotes the next member; `None` only for an empty set, which
    /// the host treats as the end of the session. The accessor is total rather
    /// than panicking.
    #[must_use]
    pub fn primary(&self) -> Option<HotGrip> {
        self.hot.first().copied()
    }

    /// Whether `id` is one of the hot handles.
    #[must_use]
    pub fn contains(&self, id: GripId) -> bool {
        self.hot.iter().any(|hot| hot.id == id)
    }

    /// Add `grip` if its id is not hot yet; returns whether it was added.
    ///
    /// An id already present is left untouched (no duplicate, no repositioning)
    /// — callers that need the "remove" half call [`GripSet::toggle`].
    pub fn insert(&mut self, grip: Grip) -> bool {
        if self.contains(grip.id) {
            return false;
        }
        self.hot.push(HotGrip::new(grip));
        true
    }

    /// Remove the handle with `id`; returns whether it was hot.
    pub fn remove(&mut self, id: GripId) -> bool {
        let before = self.hot.len();
        self.hot.retain(|hot| hot.id != id);
        self.hot.len() != before
    }

    /// Add `grip` when its id is not hot, otherwise remove it; returns whether
    /// the handle is hot afterwards (`true` = added, `false` = removed).
    pub fn toggle(&mut self, grip: Grip) -> bool {
        if self.remove(grip.id) {
            false
        } else {
            self.hot.push(HotGrip::new(grip));
            true
        }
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

    /// The hot handles, in the order they became hot (the first is the primary /
    /// base handle). Empty only after the last hot handle was removed.
    #[must_use]
    pub fn hot(&self) -> &[HotGrip] {
        self.set.hot()
    }

    /// Add a second/next hot handle (`Shift`-click); returns whether it was
    /// added. An id already hot is left unchanged.
    pub fn add_hot(&mut self, grip: Grip) -> bool {
        self.set.insert(grip)
    }

    /// Remove one hot handle by id; returns whether it was hot.
    pub fn remove_hot(&mut self, id: GripId) -> bool {
        self.set.remove(id)
    }

    /// Toggle a hot handle (`Shift`-click): add when absent, remove when
    /// present; returns whether it is hot afterwards.
    pub fn toggle_hot(&mut self, grip: Grip) -> bool {
        self.set.toggle(grip)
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

    /// Whether the active mode's commit is wired for the **current hot count**
    /// (`GripMode::Move`/`Stretch` for one or more hot handles; the transform
    /// modes only while exactly one handle is hot).
    #[must_use]
    pub fn mode_is_multi_wired(&self) -> bool {
        self.set.len() <= 1 || grip_mode_multi_is_wired(self.mode.mode())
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

    /// Whether this session's **primary** (base) hot handle still names `grip`
    /// (identity **and** position). The host validates every hot member through
    /// [`GripSet::hot`] before a multi-hot commit; this single check is the click
    /// path's "same handle keeps the mode" predicate.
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
