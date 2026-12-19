#![allow(unused_imports, unused_macros)]
use super::*;

/// Which document a host installs when the session is first built.
///
/// This only describes the window **before** the first open: a configured
/// `--open` drawing replaces the selected starting state in
/// [`HostCore::open_configured_drawing`], whatever the variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartDocument {
    /// No document at all — exactly the state `CLOSE` leaves behind.
    ///
    /// The user sees the start page (NEW/OPEN), not a CAD drawing: the canvas
    /// has no document, the status label is `None`, and the render side was
    /// never given a drawing. Production carriers use this so an unconfigured
    /// launch cannot present a freshly made empty drawing as if the user had
    /// asked for it.
    Empty,
    /// A real, empty `untitled` drawing (layer `0`, no geometry, default
    /// plan-view camera).
    ///
    /// The user sees an empty editable model space instead of the start page.
    Blank,
    /// The synthetic demo drawing (`yacr-demo`) with built-in geometry.
    ///
    /// The user sees demo geometry. Tests, perf baselines and headless fixtures
    /// keep this so their expectations do not move; it is never a production
    /// default.
    Demo,
}
/// Platform-general host options.
///
/// A host-specific options type (for example `LinuxOptions`, which also carries
/// a GPU selection and an acceptance output directory) projects onto this.
#[derive(Debug, Clone)]
pub struct HostOptions {
    /// Explicit `--font NAME=PATH` registrations.
    pub fonts: Vec<(String, PathBuf)>,
    /// Explicit CAD font directory (`--fonts-dir`).
    pub fonts_dir: Option<PathBuf>,
    /// Explicit raster-image directory (`--images-dir`).
    pub images_dir: Option<PathBuf>,
    pub headless: bool,
    /// A drawing to open at startup (`--open`) or the headless input.
    pub drawing: Option<PathBuf>,
    /// The document state the session starts in (see [`StartDocument`]).
    ///
    /// Production carriers use [`StartDocument::Empty`]: opening a session must
    /// not fabricate a document the user did not ask for, so the start page is
    /// what they see. [`StartDocument::Blank`] installs a real empty `untitled`
    /// drawing and [`StartDocument::Demo`] keeps the historical synthetic demo
    /// used by tests and headless fixtures. A configured `drawing` replaces the
    /// starting document in every case.
    pub document_at_start: StartDocument,
    pub size: [f64; 2],
}
/// The platform contracts a [`HostCore`] is built from.
///
/// All are single-threaded (`Rc`): the host core runs on one thread and the
/// traits carry no `Send`/`Sync` requirement.
pub struct HostPlatform {
    pub files: Rc<dyn PlatformFiles>,
    pub config_store: Rc<dyn ConfigStore>,
    pub surface: Rc<dyn SurfaceSource>,
    /// How the host resolves the drawing's shaping fonts and raster images
    /// (desktop sibling package, Android APK assets, browser fetch). The open
    /// funnel is platform-general; resource *resolution* is not.
    pub resources: Rc<dyn HostResources>,
    pub capabilities: HostCapabilities,
}
/// A cancel or an already-localized failure from a platform file interaction.
///
/// The reason string is already localized by the platform; the core shows it
/// verbatim rather than re-wrapping it in an error (which would double-format it).
#[derive(Debug, Clone)]
pub(crate) enum FileAbort {
    Cancelled,
    Failed(String),
}
/// A pending save result drained from the platform, with its purpose.
pub(crate) struct PendingSave {
    pub purpose: SavePurpose,
    pub result: Result<FileTarget, FileAbort>,
}
/// A live **freehand lasso** drag: the STRETCH crossing-window capture in its
/// lasso mode ([`cad_app::StretchWindowStep::LassoTrace`]).
///
/// Unlike [`BoxGesture`] — a rubber band between two corners — a lasso is the
/// free-form ring its drag traces, so the gesture records the sampled **path**.
/// It exists only for the window step of a lasso STRETCH capture: the press that
/// lands there starts it, every move appends a sample, and the release hands the
/// whole path to the capture ([`cad_host::HostCore::set_draw_window_ring`] as a
/// closed ring). A cancel or a multi-touch takeover drops it without committing —
/// nothing is written, no history is opened, and the capture keeps waiting for its
/// window.
#[derive(Debug, Clone)]
pub(crate) struct LassoGesture {
    /// The sampled pointer path in canvas logical pixels, in capture order.
    ///
    /// The first sample is the press and the last is the release; intermediate
    /// samples are decimated while dragging so a long freehand trace stays
    /// bounded without losing the shape (see
    /// [`LassoGesture::push_sample`]).
    pub path: Vec<[f64; 2]>,
}
/// Upper bound on the sampled points one lasso keeps.
///
/// A sample is appended only when the pointer moved at least
/// [`LassoGesture::MIN_SAMPLE_STEP_LOGICAL_PX`], and once the path reaches this
/// bound every second sample is dropped — so a long trace keeps its shape (the
/// ring is still closed and follows the hand) instead of growing without bound or
/// being truncated into a straight chord.
pub(crate) const LASSO_MAX_SAMPLES: usize = 1024;
impl LassoGesture {
    /// The minimum logical-pixel movement between two kept samples.
    ///
    /// Two logical pixels is below the canvas drag threshold and far finer than
    /// any hand movement that matters for a crossing window, so the ring follows
    /// the pointer without recording sub-pixel jitter.
    pub const MIN_SAMPLE_STEP_LOGICAL_PX: f64 = 2.0;

    /// Start a lasso at its press position.
    pub fn new(press: [f64; 2]) -> Self {
        Self { path: vec![press] }
    }

    /// Append one pointer position if it is a new sample.
    ///
    /// A sample closer than [`Self::MIN_SAMPLE_STEP_LOGICAL_PX`] to the last one is
    /// the same hand position and is skipped; a non-finite position is never
    /// stored (the capture would refuse it and the ring would be poisoned). At
    /// [`LASSO_MAX_SAMPLES`] every second sample is dropped, halving the
    /// resolution instead of truncating the ring.
    pub fn push_sample(&mut self, point: [f64; 2]) {
        if !point.iter().all(|value| value.is_finite()) {
            return;
        }
        let Some(last) = self.path.last().copied() else {
            self.path.push(point);
            return;
        };
        let dx = point[0] - last[0];
        let dy = point[1] - last[1];
        if (dx * dx + dy * dy).sqrt() < Self::MIN_SAMPLE_STEP_LOGICAL_PX {
            return;
        }
        if self.path.len() >= LASSO_MAX_SAMPLES {
            let mut decimated: Vec<[f64; 2]> = self.path.iter().copied().step_by(2).collect();
            let last = self.path.last().copied();
            if let Some(last) = last {
                if decimated.last().copied() != Some(last) {
                    decimated.push(last);
                }
            }
            self.path = decimated;
        }
        self.path.push(point);
    }
}
/// A live box-selection drag (ADR 0014 decision B).
///
/// Single-contact only: it is created when a 2D primary-button drag crosses the
/// drag threshold and cleared on release/cancel. It is pure transient gesture
/// state — the host never writes the database, the revision or the history for
/// it; the selection itself is computed by `cad_app`'s `SelectInBox` command on
/// release.
///
/// The same record carries the **`ZOOM WINDOW`** capture: an armed window zoom
/// ([`NavInner::zoom_window_armed`]) turns the drag into a two-corner zoom
/// rectangle instead of a selection box, so both gestures share one arbitration
/// site and one rubber band.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BoxGesture {
    /// The press anchor in canvas logical pixels.
    pub anchor: [f64; 2],
    /// The latest pointer position in canvas logical pixels.
    pub current: [f64; 2],
    /// Whether Shift was held on the press (the release merges, i.e. `Add`).
    pub shift: bool,
    /// Whether this drag is a `ZOOM WINDOW` capture rather than a selection box.
    ///
    /// Recorded at gesture start from the armed flag, so the release can never
    /// be re-classified by a later command and the rectangle's crossing/merging
    /// semantics are not applied to a zoom.
    pub window_zoom: bool,
}
/// A live grip drag: one handle of one entity, from its stored position to the
/// current drag target.
///
/// Created by `HostCore::arm_grip_at` when a press lands on a handle of the
/// current selection, updated by `HostCore::track_grip_drag` and consumed by
/// `HostCore::commit_grip_drag` on release. It is pure transient gesture state:
/// nothing is written (no entity update, no revision bump, no undo entry) until
/// the commit, which is one `GripStretch` command — so a cancel is a pure state
/// drop.
///
/// `from` is the handle's **stored** position (all three coordinates, verbatim;
/// it is what the zero-displacement rule compares against) and `to` is the
/// current target. The host keeps `from.z` in `to`, because a plan-view drag
/// never changes an elevation (3D grip editing is NOT IMPLEMENTED).
#[derive(Debug, Clone, Copy)]
pub(crate) struct GripDrag {
    /// The dragged handle (entity, kind, ordinal).
    pub id: GripId,
    /// The handle's stored position at arm time.
    pub from: Point3,
    /// The current drag target; equal to `from` until the pointer moves.
    pub to: Point3,
}
/// Per-instance pointer navigation state.
///
/// The host owns the CAD gesture decisions (touch identity, drag threshold,
/// pan/orbit/box-select); the UI only delivers canvas-local logical positions
/// and the raw pointer phase. Because the typed request carries per-pointer
/// identity but no contact count, `active` is the contact set and its length is
/// the contact count the multi-touch rule keys off.
pub(crate) struct NavInner {
    /// Down-ordered active pointer ids.
    pub active: RefCell<Vec<PointerId>>,
    /// The single contact's down position, for the drag threshold.
    pub anchor: Cell<Option<[f64; 2]>>,
    /// Last position of the single-contact gesture (pan/orbit delta source).
    pub last: Cell<Option<[f64; 2]>>,
    /// Whether the single-contact gesture has crossed the drag threshold.
    pub dragged: Cell<bool>,
    /// Whether the current gesture navigates (pan/orbit) rather than taps.
    pub navigating: Cell<bool>,
    /// Last position of a multi-touch navigate gesture (pan delta source).
    pub nav_last: Cell<Option<[f64; 2]>>,
    /// The button the single contact went down with, for gesture arbitration
    /// (ADR 0014 B.2): a 2D primary drag boxes, a 3D primary drag orbits, and
    /// every other button pans. Recorded on the press because the UI reports no
    /// button change on a move.
    pub button: Cell<Option<PointerButton>>,
    /// The physical device of the single contact, recorded at press time (the
    /// wire `device` field; absent ⇒ [`PointerKind::Mouse`]).
    ///
    /// Gesture arbitration reads it: a `Touch` primary drag pans instead of
    /// drawing a box (one-finger pan), while `Mouse`/`Pen` keep the box rule
    /// (unless the `interaction.leftDragPans` preference is on). Recorded on the
    /// press for the same reason as `button`: a move need not repeat it, and a
    /// moving report could not change the device mid-gesture. Cleared with the
    /// gesture, and never inherited by a surviving contact after a partial
    /// release.
    pub contact_kind: Cell<Option<PointerKind>>,
    /// The modifiers of the press, kept for the gesture. Only `shift` is used
    /// today (ADR 0014 B.4): the release maps it to `SelectionMode::Add`.
    pub press_modifiers: Cell<Option<Modifiers>>,
    /// Whether Ctrl was held on the press. Kept past `pointer_up` (unlike
    /// [`Self::press_modifiers`]) so the click that follows can read it: the
    /// PressPull face pick uses it to mark a Ctrl copy. Reset on every press.
    pub press_control: Cell<bool>,
    /// The live box-selection drag, if a 2D primary drag is in progress.
    pub box_gesture: RefCell<Option<BoxGesture>>,
    /// The live freehand lasso of a STRETCH crossing-window capture, if its
    /// polygon/lasso mode is waiting for the ring.
    ///
    /// Mutually exclusive with [`Self::box_gesture`]: a lasso press belongs to the
    /// active capture, so it never also starts a selection box.
    pub lasso_gesture: RefCell<Option<LassoGesture>>,
    /// The live FREEHAND stroke, if the freehand tool owns the contact.
    ///
    /// Mutually exclusive with [`Self::box_gesture`] and
    /// [`Self::lasso_gesture`]: the press claims the contact for the stroke, so
    /// no selection box, lasso or pan competes for it. The same sampled-path type
    /// and decimation as the lasso, because both are freehand traces.
    pub freehand_gesture: RefCell<Option<LassoGesture>>,
    /// The live grip drag, if a press landed on a handle of the selection.
    ///
    /// Armed at press time by the single gesture arbiter (`pointer_down`), so no
    /// later phase has to re-decide between grip, box, pan and orbit. `None`
    /// whenever no grip is under the press.
    pub grip_drag: RefCell<Option<GripDrag>>,
    /// One-shot click-suppression latch.
    ///
    /// A release that ends a grip drag must not also select: the session emits
    /// `Pointer Up` **followed by** `SelectAt` for a click, so `pointer_up` sets
    /// this and `select_at_mode` consumes it. It is cleared by the next press (a
    /// drag that produced no click must never swallow a later one) and by every
    /// cancel/gesture-clear path.
    pub suppress_click: Cell<bool>,
    /// The live **grip session**, if a handle is hot.
    ///
    /// Opened by a click on a selection handle (`HostCore::begin_grip_session`,
    /// reached from the release in `input/grip_drag.rs`), cycled by
    /// `Space`/`Enter` (`HostCore::cycle_grip_mode`) and ended by the first `Esc`
    /// or by a commit. It holds session state only — hot handles, mode, Copy and
    /// the base point (`cad_app::grips::GripSession`) — so opening, cycling and
    /// dismissing it write nothing: no transaction, no revision, no undo entry.
    /// `cad-ui-core` projects it onto the additive `cad_status.gripSession`.
    pub grip_session: RefCell<Option<cad_app::grips::GripSession>>,
    /// Whether the one-shot `ZOOM WINDOW` two-corner capture is armed.
    ///
    /// Armed by the typed `ZOOM WINDOW` line ([`HostCore::begin_zoom_window`],
    /// which refuses a 3D view by name) and consumed by the next 2D primary drag,
    /// whose release dispatches exactly one `ZoomWindow` payload instead of a box
    /// selection. Dropped by a cancel, a gesture clear (document/metrics/config
    /// change), a multi-touch takeover, a capture or modal pan that owns the
    /// pointer, and any pan/orbit gesture — so a stale arm can never hijack a
    /// later selection. Pure transient gesture state: no command, no database
    /// write, no history entry.
    pub zoom_window_armed: Cell<bool>,
}
impl Default for NavInner {
    fn default() -> Self {
        Self {
            active: RefCell::new(Vec::new()),
            anchor: Cell::new(None),
            last: Cell::new(None),
            dragged: Cell::new(false),
            navigating: Cell::new(false),
            nav_last: Cell::new(None),
            button: Cell::new(None),
            contact_kind: Cell::new(None),
            press_modifiers: Cell::new(None),
            press_control: Cell::new(false),
            box_gesture: RefCell::new(None),
            lasso_gesture: RefCell::new(None),
            freehand_gesture: RefCell::new(None),
            grip_drag: RefCell::new(None),
            suppress_click: Cell::new(false),
            grip_session: RefCell::new(None),
            zoom_window_armed: Cell::new(false),
        }
    }
}
/// A resolved-but-not-yet-applied hover, awaiting the hover dwell deadline.
///
/// This models a deliberate deviation from AutoCAD (which has **no** hover
/// timer): the highlight is deferred so a fast pointer sweep never tints
/// anything. It exists only while the session's dwell is non-zero.
#[derive(Debug, Clone)]
pub(crate) struct PendingHover {
    /// The freshly resolved top-ranked ref that is not yet applied.
    pub reference: cad_domain::SelectionRef,
    /// The instant the ref was resolved; the dwell is measured from here.
    pub resolved_at: Instant,
}
/// Transient, entity-level hover state (ADR-0012 §10 S2).
///
/// Hover is **pure session state**: it never touches the database, the history
/// or the selection. It exists only so the host can feed the renderer's
/// `OverlayInputs::hovered` flags input (the same entity-flags mechanism as the
/// selection, with a lighter tint). It is host-local because no CAD authority,
/// command or property view reads it — the application layer and the UI see
/// only the derived status, which carries no hover field.
#[derive(Default)]
pub(crate) struct HoverState {
    /// The current hovered ref (the top-ranked pick), empty when nothing is
    /// hovered. A miss always clears it, so a stale tint can never survive.
    pub hovered: RefCell<cad_app::SelectionSet>,
    /// The resolved ref awaiting the dwell deadline, if any. Applied by
    /// [`HostCore::apply_due_hover`] from the per-frame tick, never by a timer
    /// thread.
    pub pending: RefCell<Option<PendingHover>>,
    /// The logical cursor position of the last executed hover query, so a move
    /// that stays inside the pickbox aperture re-runs no pick. `None` after any
    /// clear/suppression.
    pub last_query: Cell<Option<[f64; 2]>>,
    /// The identity the last hover query was resolved against: the drawing's
    /// [`cad_domain::SceneIdentity`] **plus** the session layer-override
    /// fingerprint ([`cad_app::layers::LayerOverrideSet::fingerprint`]). The
    /// cached `last_query` position is only reusable while both are unchanged,
    /// so a stayed-in-place cursor after an edit/undo — or after a layer
    /// visibility toggle, which changes the pick answer without touching the
    /// database revision — re-resolves instead of keeping a stale tint. `None`
    /// after any clear/suppression.
    pub last_query_identity: Cell<Option<(cad_domain::SceneIdentity, u64)>>,
    /// Number of hover pick queries actually executed. Observable behaviour for
    /// the throttle contract (a counter, not a wall-clock measurement); it is
    /// also what tells the profile log apart from a cached move.
    pub queries: Cell<u64>,
}
/// Transient selection-cycling state (`SELECTIONCYCLING`), never persisted.
///
/// Two facts the chrome's status block needs, both from the **real**
/// multi-candidate pick:
///
/// * `step` — the overlap stack the last `Shift+Space` resolved, with the
///   identity it was resolved against (document, viewport, drawing scene
///   identity, layer-override fingerprint and the logical point) plus the
///   candidate count and the selected index. It is what `cad_status.selectionCycling
///   .index` reports, and it is cleared by a click, `Esc`, the variable being
///   switched off or a tool takeover — a stale index must never outlive its
///   stack;
/// * `hover` — the overlap size under the live cursor, recorded by the hover
///   query while the variable is positive. It is the badge's real data (the
///   official "a badge displays when you hover over objects that overlap"), not
///   a re-query the chrome performs.
///
/// Pure session state: nothing here writes the database, a revision, a history
/// entry or a persisted preference.
#[derive(Default)]
pub(crate) struct SelectionCycleState {
    /// The live cycling step, if any.
    pub step: RefCell<Option<SelectionCycleStep>>,
    /// The overlap stack size the last hover query saw at the live cursor.
    pub hover: RefCell<Option<HoverOverlap>>,
}
/// One resolved cycling step: the stack identity and the selected index.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SelectionCycleStep {
    /// The document the stack was resolved in.
    pub document: cad_domain::DocumentId,
    /// The viewport whose camera produced the ray.
    pub viewport: cad_domain::ViewportId,
    /// The drawing's scene identity at resolution time.
    pub scene: cad_domain::SceneIdentity,
    /// The session layer-override fingerprint at resolution time.
    pub overrides: u64,
    /// The logical cursor point the stack was resolved at.
    pub point: [f64; 2],
    /// The `SELECTIONCYCLING` value in force when the step was taken. A later
    /// `SETVAR`/Ctrl+W write invalidates the step, so a stale index can never be
    /// reported (or continued) under a different setting.
    pub value: i16,
    /// The number of distinct candidates (always `>= 2` for a live step).
    pub candidates: usize,
    /// The zero-based index of the selected candidate.
    pub index: usize,
    /// The real candidate refs from the same multi-candidate pick, in pick
    /// order, so the status projection can label exactly this stack.
    pub stack: Vec<cad_domain::SelectionRef>,
}
/// The overlap stack size the last hover query resolved at one cursor point.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HoverOverlap {
    /// The logical cursor point the hover query ran at.
    pub point: [f64; 2],
    /// The number of distinct candidates under the pickbox.
    pub candidates: usize,
    /// The real candidate refs from the same multi-candidate pick, in pick
    /// order, so the badge/list labels exactly this stack.
    pub stack: Vec<cad_domain::SelectionRef>,
}
/// Registered queue empty-to-nonempty wake callback.
pub(crate) type RequestWaker = Rc<dyn Fn()>;
/// Timing and one-report-per-document bookkeeping for the recovery snapshot
/// (ADR-0037 D12).
///
/// Pure host state: the store itself is a carrier capability
/// ([`HostCore::set_persistence`]) and nothing here is authoritative document
/// content.
#[derive(Default)]
pub(crate) struct RecoveryState {
    /// The last snapshot attempt (successful or not), for the interval.
    ///
    /// `None` while the document is clean: the next edit arms a fresh interval
    /// instead of inheriting one that expired while there was nothing to save.
    pub last_attempt: Option<Instant>,
    /// The key whose snapshot write last failed, so a broken store is reported
    /// once per document instead of once per interval.
    pub failed_key: Option<cad_platform::RecoveryKey>,
    /// Whether `recovery.resources_omitted` was already published for this
    /// document (ADR-0040 D11). The recovery write repeats every interval; the
    /// fact that the snapshot does not pack resources is one fact per document,
    /// so it is reported once instead of on every snapshot.
    #[cfg(not(target_arch = "wasm32"))]
    pub resources_omitted_reported: bool,
    /// The background encoder (native only). Created lazily on the first due
    /// snapshot; a worker failure is reported once and disables the writer.
    #[cfg(not(target_arch = "wasm32"))]
    pub worker: Option<crate::recovery::RecoveryWorker>,
    /// The job currently being encoded/stored, if any.
    #[cfg(not(target_arch = "wasm32"))]
    pub in_flight: Option<crate::recovery::RecoveryInFlight>,
    /// Live progress shared with the worker; `None` when idle.
    #[cfg(not(target_arch = "wasm32"))]
    pub progress: Option<std::sync::Arc<std::sync::Mutex<crate::recovery::RecoveryProgress>>>,
    /// A worker creation failure was already published for this document.
    pub worker_failed: bool,
    /// Whether the one-per-document success line was published.
    #[cfg(not(target_arch = "wasm32"))]
    pub saved_reported: bool,
}
/// Monotonic millisecond clock source for the pump time budget.
///
/// Public because a host with **no** default clock (wasm32: `std::time::Instant`
/// panics there, so [`HostCore::new`] installs none) must inject its own platform
/// clock through [`HostCore::set_request_clock`]. Without one, queued work is
/// refused explicitly instead of being given a fabricated elapsed time.
pub type RequestClock = Rc<dyn Fn() -> f64>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_freehand_sampler_keeps_the_step_and_decimates_at_the_cap() {
        // The FREEHAND gesture and the lasso share this sampler, so the policy
        // pinned here is the one both use: sub-2px jitter is dropped, a finite
        // sample at or past the step is kept, a non-finite position never
        // poisons the path, and reaching the cap halves the resolution instead
        // of truncating the tail.
        let mut gesture = LassoGesture::new([0.0, 0.0]);
        gesture.push_sample([1.0, 0.0]);
        assert_eq!(gesture.path.len(), 1, "a sub-2px move is the same position");
        gesture.push_sample([2.0, 0.0]);
        assert_eq!(gesture.path.len(), 2, "a 2px move is a new sample");
        gesture.push_sample([f64::NAN, 0.0]);
        assert_eq!(gesture.path.len(), 2, "a non-finite sample is ignored");

        while gesture.path.len() < LASSO_MAX_SAMPLES {
            let last = *gesture.path.last().expect("the path is never empty");
            gesture.push_sample([last[0] + 2.0, last[1]]);
        }
        assert_eq!(gesture.path.len(), LASSO_MAX_SAMPLES);
        let tail = *gesture.path.last().expect("the path is never empty");
        let next = [tail[0] + 2.0, tail[1]];
        gesture.push_sample(next);
        assert!(
            gesture.path.len() <= LASSO_MAX_SAMPLES / 2 + 2,
            "the cap halves the path, got {}",
            gesture.path.len()
        );
        assert_eq!(
            *gesture.path.last().expect("the path is never empty"),
            next,
            "the newest sample survives the decimation"
        );
        assert_eq!(gesture.path[0], [0.0, 0.0], "the press is kept");
    }
}
