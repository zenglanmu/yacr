#![allow(unused_imports, unused_macros)]
use super::*;

/// The bound on [`Shared::cad_pinches`].
///
/// A trackpad pinch sample is small and the owner tick drains the queue every
/// frame, so overflow means the tick is not running (GPU init, a paused window,
/// a carrier with no native session). The producer then keeps the **newest**
/// samples and reports the drop once, instead of growing without bound or
/// silently merging samples (their incremental `scale` cannot be summed).
pub const NATIVE_PINCH_CAP: usize = 64;
/// The app-side render telemetry, exposed to the command layer through a narrow
/// object-safe seam.
///
/// Only plain values cross this boundary (a string token and an input kind);
/// the shell never names `cad-render-wgpu`/`cad-engine` types. Implementations
/// live in the concrete app and **must never lock [`Shared`]**: that is what
/// makes the `Shared -> telemetry` lock order the only possible one.
pub trait ShellTelemetry: Send + Sync {
    /// The `pulled=` evidence token appended to the env-gated `cad_status` log
    /// line (`"-"` when no pulled organisation was observed).
    fn cad_status_evidence(&self) -> String;

    /// Account for one input the tracker accepted (the bounded post-load pan
    /// evidence driver counts admitted moves/ups and flags a concurrent resize).
    fn note_input_accepted(&self, kind: InputKind);
}
/// The platform side of the popup commands (ADR-0021 D1/D2, WP3).
///
/// The popup **state machine** and the four-trigger gate lifecycle are
/// `cad_ui_core::popup` / [`crate::popup`]. Since popups are in-DOM overlays, the
/// only platform work left is deriving the `textEdit` payload from the live CAD
/// session (a main-thread-only read), which stays in the concrete host. This
/// seam keeps `cad_open_popup`/`cad_close_popup` in the shared command layer
/// without moving that session read (or any GTK/Tauri type) into it.
///
/// Implementations must preserve the host's threading contract (the Linux
/// implementation marshals the whole open onto the GTK main thread). They must
/// not lock [`Shared`] while holding their own lock; the command clones the
/// seam out of `Shared` and releases the lock before calling it.
pub trait ShellPopupHost: Send + Sync {
    /// Open (or focus) the allowlisted popup for `kind`.
    fn open(&self, shared: &Arc<Mutex<Shared>>, kind: &str) -> Result<PopupAck, String>;

    /// Close the open popup (idempotent) and clear the modal gate.
    fn close(&self, shared: &Arc<Mutex<Shared>>) -> Result<(), String>;
}
/// The platform side of the recent-drawings commands.
///
/// Recent drawings are a **host file capability** (the durable list and the
/// reopen gesture and the pinned marker), not CAD document data: the
/// `CadSession` is `!Send` and owned by the owner thread, so the shared command
/// layer cannot read it directly. A host installs one seam that knows how to
/// marshal the three calls onto its session thread; a host that installs none
/// refuses by name
/// (`unsupported-runtime: cad_recent_files`), never with an empty list that
/// would look like "no recent drawings".
///
/// Implementations must not hold their own lock while waiting on the session
/// thread and must not lock [`Shared`] while holding a lock of their own; the
/// commands clone the seam out of `Shared` and release the lock before calling.
pub trait ShellRecentHost: Send + Sync {
    /// The real durable list, newest first (possibly empty).
    fn list(&self) -> Result<CadRecentFiles, String>;

    /// Start reopening one recorded entry by its opaque handle. `display_name`
    /// is the caller's row label; the host revalidates the handle against its
    /// own list and uses the stored name.
    fn open_recent(&self, opaque: &str, display_name: &str) -> Result<(), String>;

    /// Start opening one explicit filesystem path supplied by the caller (the
    /// Task Pane file explorer's file rows; the same funnel as an OS "open
    /// with"). The path is not a recent-row handle, so there is no list
    /// validation; the implementation enters the existing
    /// `CadSession::open_path` / `HostCore::open_path` funnel on its session
    /// thread. `PathOpenOutcome::Started` answers `Ok(())` (the document outcome
    /// still arrives through `cad_status`), `PathOpenOutcome::Busy` answers the
    /// stable `open.busy: …` refusal, and a platform/import error is returned
    /// unchanged. The command layer refuses an empty path before calling.
    fn open_path(&self, path: &str) -> Result<(), String>;

    /// Set one recorded entry's pinned marker and answer the updated real list.
    /// The host validates the handle against its own durable list (an unknown
    /// or blank handle is refused without a write), persists the marker and
    /// rolls it back on a failed write; the list order/openedAt/cap are
    /// unchanged. A seam whose session has not started yet refuses by name
    /// (`unsupported-runtime: cad_set_recent_pinned`) rather than writing the
    /// durable file behind the host's back.
    fn set_pinned(
        &self,
        opaque: &str,
        display_name: &str,
        pinned: bool,
    ) -> Result<CadRecentFiles, String>;
}
/// The platform side of the recovery-snapshot commands.
///
/// A recovery snapshot is a carrier-private file (ADR-0037 D12), so the same
/// shape as [`ShellRecentHost`]: the store and the open live on the `!Send`
/// owner-thread session, and the shared command layer can only reach them through
/// a seam. The list is a **host file capability**, not document data; a host that
/// installs no seam refuses both commands by name
/// (`unsupported-runtime: cad_recovery_files` / `cad_open_recovery`), never with
/// an empty list that would look like "nothing to recover".
///
/// `open_recovery` takes the store's hex **key** only — the seam resolves the
/// path on the session thread — so no filesystem path ever crosses this boundary
/// in either direction.
///
/// Implementations must not hold their own lock while waiting on the session
/// thread and must not lock [`Shared`] while holding a lock of their own; the
/// commands clone the seam out of `Shared` and release the lock before calling.
pub trait ShellRecoveryHost: Send + Sync {
    /// Every snapshot the carrier offers, newest first (possibly empty).
    fn list(&self) -> Result<CadRecoveryFiles, String>;

    /// Start opening the snapshot filed under `key` (hex, validated by the host).
    fn open_recovery(&self, key: &str) -> Result<(), String>;
}
/// The platform side of the `cad_ymodel_resource_preview` command (ADR-0040 D17).
///
/// The preview is a read of the **open document** plus a filesystem probe of the
/// resources it references, so it needs the `!Send` owner-thread session. Same
/// shape as [`ShellRecoveryHost`]: a carrier that installs a `.ymodel` archive
/// installs one seam that marshals the read onto its session thread; every other
/// carrier installs none and both ymodel commands refuse by name
/// (`unsupported-runtime: ymodel` / `unsupported-runtime: embed_resources`)
/// instead of an empty preview that would read as "nothing to embed".
///
/// Implementations must not hold their own lock while waiting on the session
/// thread and must not lock [`Shared`] while holding a lock of their own; the
/// command clones the seam out of `Shared` and releases the lock before calling.
pub trait ShellYmodelHost: Send + Sync {
    /// What a save of the open document would embed right now.
    fn preview(&self) -> Result<CadYmodelResources, String>;
}
/// State shared with the IPC commands: deliberately **GPU-free and
/// renderer-free**.
///
/// The UI-framework-free part lives in [`ShellState`] (`cad-ui-core`) under the
/// explicit `shell` field; this struct adds the Tauri window handle, the DOM
/// layout tracker and the bounded typed queue family. The halves are accessed
/// explicitly (`state.shell.status`, `state.cad_tool_parameters`, …) — there is
/// deliberately no `Deref` bridge, so a future Windows host cannot inherit one
/// by accident.
///
/// Lock order: see the module docs. Never acquire this mutex while holding the
/// app-side render telemetry.
pub struct Shared {
    /// The UI-framework-free shared state (status, input, CAD admission/errors).
    pub shell: ShellState,
    /// The main window handle the app tick polls for size/state. Kept here
    /// because the public `Manager` trait does not expose plain windows by label.
    pub window: Option<tauri::Window>,
    /// The revisioned cad-event bus (semantic events + the per-frame
    /// `status-changed`). Transport sinks are registered lazily from
    /// [`crate::events`] once [`Self::window`] exists.
    pub events: EventBus,
    /// The previous flush's projected status, the baseline for
    /// [`crate::events`]'s semantic diff.
    pub events_prev: Option<CadStatus>,
    /// React-reported CAD layout (logical rect -> viewport insets), seq/generation
    /// guarded.
    pub layout: LayoutTracker,
    /// Set when a new GPU generation starts: the cached CAD rect must be
    /// re-validated against the current top geometry (not blindly re-applied).
    pub layout_revalidate: bool,
    /// The margin-receiving container bounds (logical px) last used for a layout
    /// decision. A change re-validates the cached DOM rect even without a new
    /// sequence (the container resized under an unchanged rect).
    pub layout_bounds: Option<(f32, f32)>,
    /// Startup/CLI options (drawing, font/image dirs, size, probe mode).
    pub launch: LaunchOptions,
    /// Bounded main-thread queue of typed tool-parameter requests (ADR 0016
    /// decision A): admitted by the `cad_set_tool_parameter` IPC command and
    /// drained by the owner tick into `CadSession::set_tool_parameter`. Typed and
    /// separate from `shell.cad_commands` (name-only) so the rejected command-line
    /// text-payload path is never reintroduced.
    pub cad_tool_parameters: Vec<(ToolParameter, ToolValue)>,
    /// Bounded main-thread queue of typed tool inputs (`cad_tool_point`,
    /// `cad_tool_option`): exact/relative coordinates and LINE Close/Undo.
    pub cad_tool_inputs: std::collections::VecDeque<cad_ui_core::session::wire::ToolInputRequest>,
    /// Bounded main-thread queue of terminal tool texts (ADR 0019 decision A.1):
    /// admitted by the dedicated `cad_set_tool_text` IPC and drained by the owner
    /// tick into `CadSession::set_tool_text`, which completes the command
    /// immediately.
    pub cad_tool_texts: Vec<String>,
    /// Bounded main-thread queue of replacement texts for the **current single
    /// selection** (ADR 0020 amendment B): admitted by `cad_set_selected_text`
    /// and drained by the owner tick into `CadSession::set_selected_text`.
    pub cad_selected_texts: Vec<String>,
    /// Bounded main-thread queue of property writes for the **current
    /// selection** (the docked panel's `SETENTITYPROPERTY` channel): admitted by
    /// `cad_set_selected_property` and drained into
    /// `CadSession::set_selected_property`.
    pub cad_selected_properties: Vec<(String, String)>,
    /// Bounded main-thread queue of selection replacements (`cad_select_entities`,
    /// the BIM panel's click action): admitted by that command and drained into
    /// `CadSession::select_entities`, which validates every id against the open
    /// document and replaces the selection atomically.
    ///
    /// The request carries ids only: the entity list is derived state, so the
    /// document binding is resolved on the owner thread at apply time.
    pub cad_selection_requests: VecDeque<Vec<EntityId>>,
    /// Bounded main-thread queue of typed standard-view requests: admitted by
    /// `cad_standard_view` and drained into `CadSession::standard_view`.
    pub cad_standard_views: VecDeque<StandardView>,
    /// Bounded main-thread queue of typed camera placements (`cad_set_view`):
    /// admitted by that channel and drained into `CadSession::set_view`.
    pub cad_set_views: VecDeque<ViewPlacement>,
    /// Bounded main-thread queue of typed orbit deltas (the ViewCube's
    /// `cad_orbit { yaw, pitch }`): admitted by `cad_orbit` and drained into
    /// `CadSession::orbit`.
    pub cad_orbits: VecDeque<OrbitDelta>,
    /// Bounded main-thread queue of **native** trackpad pinch samples
    /// ([`NativePinch`]): pushed by the carrier's own toolkit gesture (Linux:
    /// `gtk_bridge::pinch`) and drained by the owner tick, which converts them
    /// with that tick's own CSS↔toolkit mapping and appends them to the same
    /// ordered input batch as the DOM inputs.
    ///
    /// Bounded at [`NATIVE_PINCH_CAP`]; the producer drops the oldest sample and
    /// logs once when the queue overflows (a sample is never merged into
    /// another — the incremental `scale` semantics do not survive summing).
    pub cad_pinches: VecDeque<NativePinch>,
    /// Bounded main-thread queue of typed settings writes: admitted by
    /// `cad_set_setting` and drained into `CadSession::apply_setting`.
    pub cad_setting_writes: VecDeque<(CadSettingKey, CadSettingValue)>,
    /// The pending self-containment choice for the open document (ADR-0040 D3).
    ///
    /// `None` is "nothing queued". A toggle is a scalar, so the queue is
    /// last-wins: two writes in one tick must end at the second value, never
    /// replay an intermediate state nobody sees. The owner tick drains it into
    /// `CadSession::set_embed_resources` (the session is `!Send`, so the IPC
    /// thread never applies it) and the real refusal surfaces through
    /// `cad_status.error`.
    pub cad_embed_resources: Option<bool>,
    /// Latest effective settings snapshot mirrored from the owner-thread session,
    /// so the worker-thread `cad_settings` IPC read never touches the `!Send`
    /// session.
    pub cad_settings: Option<CadSettings>,
    /// Bounded main-thread queue of typed layer writes (the layer panel's
    /// `cad_set_layer_visible` / `cad_restore_layers` / `cad_set_active_layer`
    /// channels and its `cad_create_layer` / `cad_rename_layer` /
    /// `cad_delete_layer` table writes): admitted by those commands and drained by
    /// the owner tick into the matching `CadSession` funnel.
    pub cad_layer_writes: VecDeque<CadLayerWrite>,
    /// Bounded main-thread queue of document application-domain tokens
    /// (`cad_set_application_domain`, ADR-0053 D2): admitted by the shared sink
    /// and drained by the owner tick into `CadSession::set_application_domain`.
    pub cad_application_domains: VecDeque<String>,
    /// Latest layer projection mirrored from the owner-thread session, so the
    /// worker-thread `cad_layers` read never touches the `!Send` session.
    ///
    /// `None` before a session exists (the read refuses with `cad_waiting`);
    /// `Some(Err(..))` carries the session's own projection refusal rather than
    /// serving stale rows.
    pub cad_layers: Option<Result<CadLayers, String>>,
    /// Latest read-only font-registry report mirrored from the owner-thread
    /// session, so the worker-thread `cad_fonts` read never touches the `!Send`
    /// session. `None` before the first tick (the read refuses with
    /// `cad_waiting`); `Some(Err(..))` carries the session's own projection
    /// refusal rather than an empty registry.
    pub cad_fonts: Option<Result<CadFonts, String>>,
    /// Latest reflected plugin-API snapshot mirrored from the owner-thread
    /// session, so `cad_api_call` never touches the `!Send` session from the IPC
    /// thread.
    ///
    /// `None` means **no snapshot yet** (before the first owner tick): the read
    /// answers `cad_waiting`. `Some(CadApiSnapshot { document: None })` is the
    /// real "a session exists but no document is open" state, answered
    /// `{ "document": null }`. It is a **derived** snapshot of the authoritative
    /// `cad-db` document (never written back) and never a fabricated document.
    pub cad_api_snapshot: Option<cad_ui_core::session::CadApiSnapshot>,
    /// Bounded main-thread queue of plugin-API **mutation** requests
    /// (`cad_api_submit`). Admitted by the IPC command and drained by the owner
    /// tick into `CadSession::api_submit` — the session is `!Send`, so the IPC
    /// thread never applies a mutation.
    ///
    /// Empty is the state, not `None`: nothing queued. The bound is
    /// `cad_ui_core::session::CAD_API_SUBMIT_CAP`, enforced at admission.
    pub cad_api_calls: std::collections::VecDeque<cad_ui_core::session::CadApiSubmission>,
    /// Completed plugin-API mutation outcomes waiting for `cad_api_poll`, oldest
    /// first. Bounded by `CAD_API_RESULT_CAP` (the oldest is dropped), never a
    /// second authority: every entry is the answer the session produced.
    pub cad_api_results: Vec<cad_ui_core::session::CadApiOutcome>,
    /// The app-side render telemetry seam (see [`ShellTelemetry`]). `None`
    /// before the host registers it and in unit tests; `cad_status` then reports
    /// the same `"-"` token a host with no pulled state would.
    pub telemetry: Option<Arc<dyn ShellTelemetry>>,
    /// The platform popup seam (see [`ShellPopupHost`]). `None` before the host
    /// registers it; the popup commands then refuse explicitly instead of
    /// pretending a window exists.
    pub popup_host: Option<Arc<dyn ShellPopupHost>>,
    /// The platform release-page seam (see
    /// [`crate::release::ShellReleaseOpener`]). `None` before the host registers
    /// one, and permanently on a carrier with no browser (Android): the command
    /// then refuses with its stable `unsupported-runtime` marker instead of a
    /// fabricated acknowledgement.
    pub release_opener: Option<Arc<dyn crate::release::ShellReleaseOpener>>,
    /// The platform recent-drawings seam (see [`ShellRecentHost`]). `None`
    /// before the host registers one; the two commands then refuse by name
    /// (`unsupported-runtime: cad_recent_files`) instead of answering an empty
    /// list that would look like "nothing was ever opened".
    pub recent_host: Option<Arc<dyn ShellRecentHost>>,
    /// The platform recovery-snapshot seam (see [`ShellRecoveryHost`]). `None`
    /// before the host registers one and permanently on a carrier with no durable
    /// private directory; the two commands then refuse by name
    /// (`unsupported-runtime: cad_recovery_files`) instead of an empty list that
    /// would look like "nothing to recover".
    pub recovery_host: Option<Arc<dyn ShellRecoveryHost>>,
    /// The platform ymodel-resource seam (see [`ShellYmodelHost`]). `None` before
    /// the host registers one and permanently on a carrier with no `.ymodel`
    /// archive; `cad_ymodel_resource_preview` / `cad_set_embed_resources` then
    /// refuse by name instead of inventing a preview for a file that cannot carry
    /// resources.
    pub ymodel_host: Option<Arc<dyn ShellYmodelHost>>,
    /// The platform seam for **request-carrying reads** (see
    /// [`HostReadHost`]).
    ///
    /// A request-carrying read takes a caller-supplied request (a BIM filter and
    /// page window today), so unlike the element projections it cannot be mirrored
    /// ahead of time: the host marshals it onto the `!Send` session thread through
    /// this seam. `None` keeps every such command on its kind's named refusal
    /// (`unsupported-runtime: bimQuery` for a BIM query) — an honest "this carrier
    /// has no lane", never an empty answer that would read as "this document has
    /// no data".
    ///
    /// One seam serves every kind: a new request kind must not add a field or a
    /// per-carrier file (see [`cad_ui_core::host_read`]).
    pub host_read_host: Option<Arc<dyn HostReadHost>>,
    /// The native folder picker (see [`crate::directory::DirectoryPicker`]).
    ///
    /// A carrier with a local folder chooser installs one during startup; the
    /// `cad_pick_directory` command then starts a worker and the owner tick
    /// drains the pending slot. Every other carrier (`dom-canvas`, and the native
    /// carriers that have not wired one yet) keeps `None` and refuses with the
    /// stable `unsupported-runtime: pick_directory` marker instead of a `null`
    /// that would read as "the user cancelled".
    pub directory_picker: Option<Arc<crate::directory::DirectoryPicker>>,
    /// The native file picker (see [`crate::file_pick::FilePicker`]).
    ///
    /// A carrier with a local file chooser installs one during startup; the
    /// `cad_pick_file` command then starts a worker and the owner tick drains the
    /// pending slot. Every other carrier (`dom-canvas`, and the native carriers
    /// that have not wired one yet) keeps `None` and refuses with the stable
    /// `unsupported-runtime: pick_file` marker instead of a `null` that would read
    /// as "the user cancelled".
    pub file_picker: Option<Arc<crate::file_pick::FilePicker>>,
    /// The WebView vendor-decoding pass (pending → records → apply). Host
    /// transport state, not document state: it carries a token and bounded
    /// diagnostics, never geometry or a second `cad-db`.
    pub vendor: crate::vendor::VendorStore,
    /// A settled derived-representation snapshot waiting for the owner tick to
    /// install it on the render session. Display-only; never written to `cad-db`.
    pub vendor_pending_representations: Option<crate::vendor::PendingVendorRepresentation>,
    /// Vendor semantics rows the `cad_vendor_apply` command parsed from the
    /// plugin's `YANE` frame, waiting for the owner tick to resolve handles and
    /// persist them (ADR-0030 D7/D8). Not display data.
    pub vendor_pending_semantics: Option<(u64, u64, Vec<serde_json::Value>)>,
    /// The last settled vendor acknowledgement, for `openSummary` (ADR-0030 D9).
    /// Cleared when a new pass is staged or the document is replaced.
    pub vendor_last_ack: Option<crate::vendor::VendorAck>,
    /// Set by the next `set_vendor_representations(None)` the tick must apply
    /// (a new document has no derived geometry yet).
    pub vendor_representations_clear: bool,
    /// Durable plugin registry (policy + installed bundles). `None` before the
    /// host wires it, when the host has no config directory, or on a carrier
    /// that does not serve the plugin manager.
    pub plugin_store: Option<Arc<dyn cad_platform::plugins::PluginStore>>,
    /// Whether this **carrier** serves the plugin manager (`native-below` only).
    pub plugins_supported: bool,
    /// The decoder enabled when this process launched. Mutations persist the
    /// policy but never change this; the status compares the two.
    pub plugins_session_active: Option<String>,
    /// Local MCP bridge state (Streamable HTTP listener + WebView long-poll
    /// queue). Disabled by default; a `native-below` host starts it explicitly.
    pub mcp: crate::mcp::McpBridge,
    /// The owner-tick performance sampler behind `cad_status.performance`.
    ///
    /// Sampled at most once per second on the owner tick; the concrete host
    /// fills the GPU half through [`crate::performance::PerformanceState::record_gpu`].
    /// A carrier that never calls it leaves those fields `None`.
    pub performance: crate::performance::PerformanceState,
}
