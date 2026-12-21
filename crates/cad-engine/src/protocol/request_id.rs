#![allow(unused_imports, unused_macros)]
use super::*;

/// Engine-scoped monotonic request identity, distinct from domain/platform IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(pub u64);
/// Provenance of a request, recorded for tracing only. It is never a permission
/// or trust boundary: callers remain responsible for their own authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RequestOrigin {
    #[default]
    Ui,
    Api,
    Script,
    Platform,
}
#[allow(clippy::large_enum_variant)]
pub enum EngineRequest {
    Command(Command),
    Interaction(InteractionRequest),
    /// A controlled API request targeting a host document/database/viewport.
    Api {
        target: ApiTarget,
        request: ApiRequest,
    },
}
impl EngineRequest {
    /// Minimal classification for trace events; it exposes no business state.
    pub fn kind(&self) -> RequestKind {
        match self {
            EngineRequest::Command(_) => RequestKind::Command,
            EngineRequest::Interaction(_) => RequestKind::Interaction,
            EngineRequest::Api { .. } => RequestKind::Api,
        }
    }
}
/// Context used to detect requests targeting replaced or stale state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestContext {
    pub document: DocumentId,
    /// Independent host document epoch: increments only when the authoritative
    /// document is replaced, never on edits, tool changes or camera moves.
    pub document_generation: u64,
    pub viewport: ViewportId,
    pub tool_generation: Option<u64>,
    pub metrics_revision: Option<u64>,
    /// Host config revision; coordinate/gesture requests are validated against it.
    pub config_revision: u64,
}
pub struct RequestEnvelope {
    pub id: RequestId,
    /// Trace-only provenance; not a permission.
    pub origin: RequestOrigin,
    pub context: RequestContext,
    pub request: EngineRequest,
}
/// Immediate result of submission; it does not report request execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmissionReceipt {
    pub id: RequestId,
    pub status: SubmissionStatus,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmissionStatus {
    Queued,
}
#[derive(Debug, Clone)]
pub enum RequestResult {
    Command(Arc<CommandOutcome>),
    Interaction(InteractionOutcome),
    Api(Arc<ApiOutcome>),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractionOutcome {
    /// A tool capture started; this does not imply that any CAD command ran.
    ToolStarted,
    SelectionKindChanged,
    PanStarted,
    CursorCleared,
    PointCaptured,
    CursorMoved,
    /// The open text prompt's focus was dismissed (the first `Esc`); the tool
    /// stays active and still awaits its terminal text (ADR 0019 decision A.1).
    TextFocusDismissed,
    Confirmed,
    Cancelled,
    SelectionUpdated,
    PointerObserved,
    ScrollObserved,
    /// A continuous two-finger pinch was applied (pan and/or zoom). Navigation
    /// only: no tool captured anything and no box selection ran.
    PinchObserved,
}
/// Semantic refusal/failure. Acceptance is not a claim that work executed.
#[derive(Debug, Clone)]
pub enum RequestError {
    Cancelled,
    QueueFull,
    Busy,
    StaleContext,
    Execution(CadError),
    /// The request was coalesced away by a newer adjacent request. This is a
    /// terminal state: it still consumes quota until polled, and is neither an
    /// error to display nor a success.
    Superseded {
        by: RequestId,
    },
}
#[derive(Debug, Clone)]
pub struct RequestCompletion {
    pub id: RequestId,
    pub result: Result<RequestResult, RequestError>,
}
/// Shallow-cloneable shared completion result. Cloning never deep-copies a
/// `ChangeSet`: every payload is already behind an `Arc`.
pub type SharedRequestResult = Arc<Result<RequestResult, RequestError>>;
/// Result of one owner-thread pump pass.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PumpReport {
    /// Requests advanced (executed or moved to a terminal state) in this pass.
    pub processed: usize,
    /// Whether executable work is still queued after the pass. Unclaimed
    /// completions are not executable pending and do not set this.
    pub pending: bool,
}
/// Host-owned effective configuration snapshot shared with attached adapters.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigSnapshot {
    pub effective: ViewerConfig,
    pub revision: u64,
    pub preset: cad_app::viewer_config::Preset,
    pub effective_json: String,
}
/// One raw, locale-independent snap candidate for adapter presentation.
#[derive(Debug, Clone, PartialEq)]
pub struct SnapHint {
    /// Stable machine key (for example `endpoint`), not a localized label.
    pub kind: String,
    pub point: Point3,
    pub space: SpaceId,
    pub source: cad_domain::SelectionRef,
    pub secondary: Option<cad_domain::SelectionRef>,
    pub precision: Precision,
    pub logical_pixel_distance: f64,
}
/// Navigation state needed to mirror the authoritative viewport and snap hints.
#[derive(Debug, Clone, PartialEq)]
pub struct NavigationState {
    pub viewport: ViewportId,
    pub camera: Camera,
    pub mode: ProjectionKind,
    pub space: SpaceId,
    pub snap_hints: Vec<SnapHint>,
}
/// Availability flags as currently determined by host capabilities and loading state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HostCapabilitiesState {
    pub open: bool,
    pub new: bool,
    pub save: bool,
    pub plot: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawDiagnosticParameter {
    Object(ObjectId),
    Key(String),
    Identifier(String),
    Count(u64),
    Bytes(u64),
    Limit(u64),
    Depth(u64),
}
/// Diagnostic source data before any catalog lookup or UI formatting.
#[derive(Debug, Clone, PartialEq)]
pub struct RawDiagnostic {
    pub object: Option<ObjectId>,
    pub code: String,
    pub message: String,
    pub severity: Option<DiagnosticSeverity>,
    pub completeness: Option<Completeness>,
    pub parameters: Vec<RawDiagnosticParameter>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}
/// Raw import report summary; identifiers and diagnostics stay machine-readable.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportState {
    pub identity: DocumentIdentity,
    pub capabilities: Vec<RawEntityCapability>,
    pub completeness: Completeness,
    pub diagnostics: Vec<Diagnostic>,
    pub parse_ms: Option<f64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawEntityCapability {
    pub type_key: String,
    pub read: cad_domain::SupportStatus,
    pub semantic: cad_domain::SupportStatus,
    pub render: cad_domain::SupportStatus,
    pub pick: cad_domain::SupportStatus,
    pub measure: cad_domain::SupportStatus,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontResourceState {
    pub catalog_entries: usize,
    pub requested: Vec<String>,
    pub planned: Vec<String>,
    pub registered: Vec<String>,
    pub failed: Vec<String>,
    pub unresolved: Vec<String>,
    pub default_face: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImageResourceState {
    pub requested: Vec<String>,
    pub loaded: Vec<String>,
    pub unresolved: Vec<String>,
    pub failed: Vec<String>,
    pub bytes: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedProxyState {
    pub record_type: u32,
    pub reason: String,
    pub bytes: usize,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProxyResourceState {
    pub decoded_records: usize,
    pub unsupported: Vec<UnsupportedProxyState>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResourceState {
    /// `None` means no report was available; an empty report remains `Some(empty)`.
    pub fonts: Option<FontResourceState>,
    pub images: Option<ImageResourceState>,
    pub proxy: Option<ProxyResourceState>,
    /// Resource keys from the active document, including a genuinely empty list.
    pub references: Option<Vec<String>>,
    pub images_modeled: bool,
}
/// Complete UI-independent state published by the host.
#[derive(Debug, Clone, PartialEq)]
pub struct HostState {
    pub capabilities: HostCapabilitiesState,
    pub document_name: String,
    pub mode: AppMode,
    pub history: HistoryAvailability,
    pub layer_rows: Vec<cad_app::layers::LayerRow>,
    pub selection_properties: SelectionProperties,
    pub layouts: Vec<LayoutDescriptor>,
    pub active_space: SpaceId,
    pub draw_preview: Option<DrawPreview>,
    /// `Some` only while a drawing tool is actively capturing; `None` when idle.
    /// Idle never falls back to a synthetic `Line`.
    pub selected_draw_kind: Option<DrawToolKind>,
    pub measurement_preview: Option<MeasurementPreview>,
    pub selected_measurement_kind: MeasurementToolKind,
    pub units: Option<cad_domain::UnitContext>,
    pub import_progress: Option<cad_app::ImportProgressSnapshot>,
    pub diagnostics: Vec<RawDiagnostic>,
    pub import: Option<ImportState>,
    pub resources: ResourceState,
}
/// Status payload remains raw until the UI resolves it through its active catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusMessage {
    Catalog {
        /// Existing catalog key, never localized by the engine.
        key: String,
        /// Preserve all current interpolation parameters in caller order.
        args: Vec<StatusArgument>,
    },
    /// Explicit text supplied by a platform or an already-rendered external source.
    ExternalText(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusArgument {
    pub key: String,
    pub value: String,
}
/// Raw backend lifecycle snapshot for incremental host-to-adapter updates.
///
/// `api` is the session's *actual* active backend label (or `None` before a
/// device exists); it is never derived from the requested preference. This
/// state is published on lifecycle transitions instead of forcing a full
/// `HostState` re-derivation.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderBackendState {
    pub outcome: Option<BackendOutcome>,
    pub api: Option<String>,
}
/// Incremental typed update batch. `None` means unchanged/not published, not empty.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HostUpdates {
    pub full: Option<HostState>,
    pub navigation: Option<NavigationState>,
    pub config: Option<ConfigSnapshot>,
    pub status: Option<StatusMessage>,
    /// Backend lifecycle delta; never implies a full `HostState` rebuild.
    pub backend: Option<RenderBackendState>,
}
/// Owner-thread engine surface consumed by the host/UI adapter.
///
/// `dispatch` stays the synchronous operation whose result describes work
/// performed/refused. P3 adds a bounded queue: `submit` admits work for later
/// execution, `pump` advances it, and `poll_completions` collects terminal
/// outcomes. The engine owns the queue and never invokes the waker itself.
pub trait EngineClient {
    /// Synchronous dispatch with the default `Ui` origin.
    fn dispatch(&self, request: EngineRequest) -> Result<RequestResult, RequestError>;
    fn request_context(&self) -> RequestContext;
    /// Derive and consume the pending dirty snapshot atomically; on `Err`, the
    /// producer must retain its dirty markers so callers can retry.
    fn take_updates(&self) -> CadResult<HostUpdates>;
    fn set_canvas_metrics(&self, metrics: CanvasMetrics) -> CadResult<()>;
    fn render_session(&self) -> RenderSessionHandle;
    fn config_snapshot(&self) -> ConfigSnapshot;
    fn set_config_json(&self, json: &str) -> CadResult<()>;
    fn update_config_json(&self, json: &str) -> CadResult<()>;
    fn apply_user_preference_json(&self, json: &str) -> CadResult<()>;
    /// Drop the stored user preference so the host defaults apply again.
    ///
    /// The default refuses explicitly: a client without a real preference store
    /// must never report a fake success. Implementers that own a store override
    /// this with a real clear.
    fn clear_user_preference(&self) -> CadResult<()> {
        Err(CadError::Unsupported(
            "clear_user_preference is not implemented by this engine client".into(),
        ))
    }
    /// Admit a request for later owner-thread execution (default `Ui` origin).
    /// Acceptance is not a claim that work executed: a rejected request
    /// allocates no identity and produces no completion.
    ///
    /// Required, not defaulted: an empty default would misrepresent queueing
    /// capability, so every implementer must be explicit.
    fn submit(
        &self,
        context: RequestContext,
        request: EngineRequest,
    ) -> Result<SubmissionReceipt, RequestError>;
    /// Advance owner-thread execution by one bounded pass.
    ///
    /// Required, not defaulted: an empty default would misrepresent capability.
    fn pump(&self) -> Result<PumpReport, RequestError>;
    /// Take at most `limit` terminal completions, freeing their quota.
    fn poll_completions(&self, limit: usize) -> Vec<RequestCompletion>;
    /// Register (or clear) the queue empty-to-nonempty wake callback. The engine
    /// must never invoke the waker while holding a queue borrow.
    fn set_request_waker(&self, waker: Option<Rc<dyn Fn()>>);

    // --- P4: origin-tagged requests and bounded event subscriptions ---
    /// Synchronous dispatch that records `origin` for tracing only. It is never
    /// a permission check.
    fn dispatch_with_origin(
        &self,
        origin: RequestOrigin,
        request: EngineRequest,
    ) -> Result<RequestCompletion, RequestError>;
    /// Queue a request carrying an explicit trace origin. `submit` is the `Ui`
    /// shorthand; neither is a permission check.
    fn submit_with_origin(
        &self,
        origin: RequestOrigin,
        context: RequestContext,
        request: EngineRequest,
    ) -> Result<SubmissionReceipt, RequestError>;
    /// Subscribe to the engine event ring at its current tail.
    fn subscribe(&self) -> CadResult<SubscriptionId>;
    /// Poll at most `limit` events for a subscription (`limit` is clamped to the
    /// ring maximum).
    fn poll_events(&self, id: SubscriptionId, limit: usize) -> CadResult<EventPoll>;
    /// Drop a subscription, freeing its slot.
    fn unsubscribe(&self, id: SubscriptionId) -> CadResult<()>;
    /// Current event-ring watermark, for host snapshots and resync.
    fn event_watermark(&self) -> EventWatermark;
}
