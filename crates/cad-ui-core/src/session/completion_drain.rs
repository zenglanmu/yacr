#![allow(unused_imports, unused_macros)]
use super::*;

/// Completions drained per poll. The queue's absolute capacity is 256, so this
/// always frees every outstanding completion (no quota leak).
pub(crate) const COMPLETION_DRAIN: usize = 256;
/// Bound on tracked receipt ids; the queue itself never holds more than 256.
pub(crate) const PENDING_RECEIPT_LIMIT: usize = 256;
/// The host's stable diagnostic code for a missing/unresolved resource.
pub(crate) const RESOURCE_MISSING_CODE: &str = "resource.missing";
/// The host's resource-install failure status key.
pub(crate) const RESOURCE_FAILED_STATUS: &str = "fonts.failed";
/// Owner-thread CAD session: host core + derived status + accounting.
pub struct CadSession {
    pub(crate) core: HostCore,
    /// The carrier's surface mode, from the same [`HostProfile`] the wire
    /// publishes. Defaults to [`HostSurfaceMode::NativeBelow`]; the `dom-canvas`
    /// carrier installs itself explicitly so a capability it lacks (currently
    /// `SHADOWS CAST ON`) is refused by name instead of silently writing a flag
    /// no shadow pass can honor.
    pub(crate) surface_mode: Cell<HostSurfaceMode>,
    /// Last real operation error (submit refusal, completion failure, tick),
    /// a technical string.
    pub(crate) error: RefCell<Option<String>>,
    /// Resource error projected from the host's update state (partial/missing
    /// images or a `resource.missing` diagnostic), technical.
    pub(crate) resource_error: RefCell<Option<String>>,
    /// Document generation whose stale render resource caches were already
    /// cleared after a failed install.
    pub(crate) resource_guard: Cell<Option<u64>>,
    /// Successful-import transition counter: the number of times the host
    /// published a replacement authoritative document from a successful import.
    /// Its key is `(document generation, import report identity)` — host
    /// replacement + import report — never the render session observing the
    /// incoming drawing.
    pub(crate) import_count: Cell<u64>,
    /// `(document generation, opened identity)` last counted, so a repeated
    /// snapshot never double-counts. Both components are import-only: the
    /// generation advances only on an authoritative document replacement, and
    /// the identity is the successful import report's own identity.
    pub(crate) last_import: RefCell<Option<(u64, DocumentIdentity)>>,
    /// Receipt ids submitted through this session and not yet observed terminal.
    pub(crate) pending: RefCell<VecDeque<RequestId>>,
    /// Last actual present count recorded through [`CadSession::note_frame`].
    pub(crate) frames: Cell<u64>,
    /// Press state of the single DOM pointer stream (the wire protocol carries
    /// no pointer id), so a release can be classified as a click or as the end
    /// of a navigation gesture (see [`plan_input`]).
    pub(crate) press: RefCell<Option<PointerPress>>,
    /// Session-only command-vocabulary overrides (`UNDEFINE`/`REDEFINE` and the
    /// runtime `ALIASEDIT` rows). Consulted **before** the static tables by
    /// [`CadSession::command`]; no drawing, preference or `cad-history` state.
    pub(crate) overrides: RefCell<CommandOverrides>,
    /// Action-recorder macros (ADR-0056): session-only, never document content.
    pub(crate) action_recorder: RefCell<action_recorder::ActionRecorderState>,
    /// Completed plugin-API mutation outcomes, waiting for the poll.
    ///
    /// Owned by the session because a synchronous carrier's sink is rebuilt per
    /// dispatch call, while the answer must survive until the client polls
    /// (`dom-canvas`). The desktop host does not use this queue: its owner tick
    /// publishes outcomes into `Shared::cad_api_results` instead. Bounded by
    /// [`api_call::CAD_API_RESULT_CAP`] (oldest dropped).
    pub(crate) api_outcomes: RefCell<Vec<api_call::CadApiOutcome>>,
    /// Session-only "Apply changes to existing references" switch
    /// (`BATTMAN SETTINGS APPLY ON|OFF`, default ON). It gates `BATTMAN APPLY`
    /// only; `ATTSYNC` deliberately ignores it. No drawing write, revision or
    /// undo step, and nothing is persisted to disk.
    pub(crate) attribute_apply_existing: Cell<bool>,
}
