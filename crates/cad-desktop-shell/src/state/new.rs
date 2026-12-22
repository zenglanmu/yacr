#![allow(unused_imports, unused_macros)]
use super::*;

impl Shared {
    /// Create the shared shell state with the parsed launch options.
    pub fn new(launch: LaunchOptions) -> Self {
        let cad_mode = !launch.probe_only;
        Self {
            shell: ShellState::new(cad_mode),
            window: None,
            events: EventBus::new(),
            events_prev: None,
            layout: LayoutTracker::new(),
            layout_revalidate: false,
            layout_bounds: None,
            launch,
            cad_tool_parameters: Vec::new(),
            cad_tool_inputs: std::collections::VecDeque::new(),
            cad_tool_texts: Vec::new(),
            cad_selected_texts: Vec::new(),
            cad_selected_properties: Vec::new(),
            cad_selection_requests: VecDeque::new(),
            cad_standard_views: VecDeque::new(),
            cad_set_views: VecDeque::new(),
            cad_orbits: VecDeque::new(),
            cad_pinches: VecDeque::new(),
            cad_setting_writes: VecDeque::new(),
            cad_embed_resources: None,
            cad_settings: None,
            cad_layer_writes: VecDeque::new(),
            cad_application_domains: VecDeque::new(),
            cad_layers: None,
            cad_fonts: None,
            cad_api_snapshot: None,
            cad_api_calls: VecDeque::new(),
            cad_api_results: Vec::new(),
            telemetry: None,
            popup_host: None,
            release_opener: None,
            recent_host: None,
            recovery_host: None,
            ymodel_host: None,
            host_read_host: None,
            directory_picker: None,
            file_picker: None,
            vendor: crate::vendor::VendorStore::default(),
            vendor_pending_representations: None,
            vendor_pending_semantics: None,
            vendor_last_ack: None,
            vendor_representations_clear: false,
            plugin_store: None,
            plugins_supported: false,
            plugins_session_active: None,
            mcp: crate::mcp::McpBridge::default(),
            performance: Default::default(),
        }
    }

    /// Queue one native (toolkit) pinch sample and report whether the oldest was
    /// dropped to make room.
    ///
    /// The caller logs the drop once per distinct state; this method stays a pure
    /// queue operation so it can be unit-tested without a toolkit.
    pub fn push_native_pinch(&mut self, pinch: NativePinch) -> bool {
        let dropped = self.cad_pinches.len() >= NATIVE_PINCH_CAP;
        if dropped {
            self.cad_pinches.pop_front();
        }
        self.cad_pinches.push_back(pinch);
        dropped
    }

    /// The **queue sink** over this host's own bounded queues.
    ///
    /// The IPC commands hand this to [`cad_ui_core::session::wire`], which applies
    /// the shared gate and then pushes here. The gate inputs (`cad_mode`, the
    /// modal popup gate) are read **once**, before the queues are borrowed — this
    /// is the only place the desktop reads them, exactly like the per-command
    /// bodies did before the shared wire layer existed.
    pub fn queue_sink(&mut self) -> QueueSink<'_> {
        let cad_mode = self.shell.cad_mode;
        let modal_open = modal_gate_open(&self.shell);
        QueueSink::new(
            cad_mode,
            modal_open,
            QueueFamily {
                commands: &mut self.shell.cad_commands,
                tool_parameters: &mut self.cad_tool_parameters,
                tool_inputs: &mut self.cad_tool_inputs,
                tool_texts: &mut self.cad_tool_texts,
                selected_texts: &mut self.cad_selected_texts,
                selected_properties: &mut self.cad_selected_properties,
                selection_requests: &mut self.cad_selection_requests,
                standard_views: &mut self.cad_standard_views,
                set_views: &mut self.cad_set_views,
                orbits: &mut self.cad_orbits,
                setting_writes: &mut self.cad_setting_writes,
                layer_writes: &mut self.cad_layer_writes,
                application_domains: &mut self.cad_application_domains,
                api_calls: &mut self.cad_api_calls,
                api_results: &mut self.cad_api_results,
            },
        )
        .with_runtime_aliases(&self.shell.command_aliases)
    }

    /// The [`cad_ui_core::session::ControlReads`] the desktop serves.
    ///
    /// Every answer is the **owner-tick mirror**: the session is `!Send`, so the
    /// IPC thread never reads it. `None` before the first tick (or in probe mode)
    /// is the explicit `cad_waiting` answer, never a fabricated default.
    pub fn queue_reads(&self) -> QueueReads<'_> {
        QueueReads::new(
            self.cad_settings.as_ref(),
            self.cad_layers.as_ref(),
            self.cad_fonts.as_ref(),
            self.cad_api_snapshot.as_ref(),
        )
        // Request-carrying reads: served by the session seam, not a mirror.
        .with_host_read_host(self.host_read_host.as_ref())
    }
}
/// The owner tick's plugin-API drain: answer queued submissions, publish every
/// completed prompt, then append both to the shared result queue.
///
/// The submission queue is taken under the lock (exactly like the other
/// owner-tick drains) and applied **outside** it on `session` — the `!Send`
/// owner-thread session. A submission that starts an `Editor` prompt has no
/// answer yet (the prompt's answer arrives on a later tick through
/// `CadSession::api_prompt_results`). A host with no session answers
/// `cad_waiting` for every submission instead of dropping it.
pub fn drain_api_calls(
    shared: &Arc<Mutex<Shared>>,
    session: Option<&cad_ui_core::session::CadSession>,
) {
    let calls: Vec<cad_ui_core::session::CadApiSubmission> = {
        let mut state = lock(shared);
        std::mem::take(&mut state.cad_api_calls)
            .into_iter()
            .collect()
    };
    let mut outcomes: Vec<cad_ui_core::session::CadApiOutcome> = Vec::new();
    for call in calls {
        if let Some(outcome) = cad_ui_core::session::api_submit_or_wait(session, call) {
            outcomes.push(outcome);
        }
    }
    if let Some(session) = session {
        outcomes.extend(session.api_prompt_results());
    }
    if outcomes.is_empty() {
        return;
    }
    let mut state = lock(shared);
    for outcome in outcomes {
        cad_ui_core::session::push_api_result(&mut state.cad_api_results, outcome);
    }
}
/// Managed Tauri state: a shared handle to [`Shared`].
pub struct ProbeShared(pub Arc<Mutex<Shared>>);
/// Create the shared probe state with the parsed launch options.
pub fn new_shared(launch: LaunchOptions) -> Arc<Mutex<Shared>> {
    Arc::new(Mutex::new(Shared::new(launch)))
}
/// Install the release-page platform seam (see
/// [`crate::release::ShellReleaseOpener`]).
///
/// Mirrors how the hosts install `telemetry`/`popup_host`: a host with a URL
/// opener calls this once during startup; a carrier without one simply never
/// calls it and the command keeps its explicit `unsupported-runtime` refusal.
pub fn configure_release_opener(
    shared: &Arc<Mutex<Shared>>,
    opener: Arc<dyn crate::release::ShellReleaseOpener>,
) {
    lock(shared).release_opener = Some(opener);
}
/// Install the recent-drawings platform seam (see [`ShellRecentHost`]).
///
/// Mirrors `configure_release_opener`: a host with a native session that owns a
/// durable recent list calls this once during startup; a host that never does
/// keeps the named refusal instead of an empty supported list.
pub fn configure_recent_host(shared: &Arc<Mutex<Shared>>, host: Arc<dyn ShellRecentHost>) {
    lock(shared).recent_host = Some(host);
}
/// Install the recovery-snapshot platform seam (see [`ShellRecoveryHost`]).
///
/// Same shape as [`configure_recent_host`]: a host whose session owns a recovery
/// store calls this once during startup; every other carrier keeps the named
/// refusal instead of a supported-but-empty list.
pub fn configure_recovery_host(shared: &Arc<Mutex<Shared>>, host: Arc<dyn ShellRecoveryHost>) {
    lock(shared).recovery_host = Some(host);
}
/// Install the ymodel-resource platform seam (see [`ShellYmodelHost`]).
///
/// Same shape as [`configure_recovery_host`]: only a carrier that installs a
/// `.ymodel` archive calls this. Every other carrier keeps the named refusals
/// (`unsupported-runtime: ymodel` / `unsupported-runtime: embed_resources`)
/// instead of a preview of resources no file on that carrier can carry.
pub fn configure_ymodel_host(shared: &Arc<Mutex<Shared>>, host: Arc<dyn ShellYmodelHost>) {
    lock(shared).ymodel_host = Some(host);
}
/// Install the request-carrying read seam (see [`HostReadHost`]).
///
/// A carrier whose native session owns the document calls this once during
/// startup, with a [`HostReadFn`] that injects its marshalling; a carrier that
/// never does keeps each kind's named refusal instead of an empty answer.
/// Adding a request kind does **not** add a configure function or a carrier file.
pub fn configure_host_read_host(shared: &Arc<Mutex<Shared>>, host: Arc<dyn HostReadHost>) {
    lock(shared).host_read_host = Some(host);
}
/// The one closure shape a carrier injects into [`HostReadFn`].
pub type HostReadFnBody = dyn Fn(&HostReadRequest) -> Result<HostReadAnswer, String> + Send + Sync;
/// The closure adapter behind [`HostReadHost`] (see [`cad_ui_core::host_read`]).
///
/// The carriers differ only in **how** the request reaches the `!Send` session
/// thread — `on_main_thread` on Linux/Windows/macOS, the bounded
/// `run_on_main_thread_timeout` on Android. Injecting that difference as a
/// closure keeps one implementation of the trait for every carrier, so a new
/// request kind never needs a per-carrier struct and method pair.
pub struct HostReadFn(pub Arc<HostReadFnBody>);
impl HostReadFn {
    /// Bind one carrier's marshalling closure.
    pub fn new(
        read: impl Fn(&HostReadRequest) -> Result<HostReadAnswer, String> + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self(Arc::new(read)))
    }
}
impl HostReadHost for HostReadFn {
    fn read(&self, request: &HostReadRequest) -> Result<HostReadAnswer, String> {
        (self.0)(request)
    }
}
/// Install the native folder picker (see [`crate::directory::DirectoryPicker`]).
///
/// Same shape as [`configure_ymodel_host`]: a carrier whose surface mode can read
/// a local directory calls this once during startup. Every other carrier never
/// does, so `cad_pick_directory` keeps its named `unsupported-runtime:
/// pick_directory` refusal instead of starting a chooser it cannot show.
pub fn configure_directory_picker(
    shared: &Arc<Mutex<Shared>>,
    picker: Arc<crate::directory::DirectoryPicker>,
) {
    lock(shared).directory_picker = Some(picker);
}
/// The owner tick's folder-pick drain (see [`crate::directory::DirectoryPicker`]).
///
/// Takes the finished terminal out of the pending slot and hands it to the
/// waiting `cad_pick_directory` call. A carrier with no picker is a no-op.
pub fn drain_directory_pick(shared: &Arc<Mutex<Shared>>) {
    // Clone the seam out and release the shell lock before touching it, per the
    // `Shared` lock-order contract.
    let picker = lock(shared).directory_picker.clone();
    if let Some(picker) = picker {
        picker.drain();
    }
}
/// Install the native file picker (see [`crate::file_pick::FilePicker`]).
///
/// Same shape as [`configure_directory_picker`]: a carrier whose surface mode can
/// read a local file calls this once during startup. Every other carrier never
/// does, so `cad_pick_file` keeps its named `unsupported-runtime: pick_file`
/// refusal instead of starting a chooser it cannot show.
pub fn configure_file_picker(
    shared: &Arc<Mutex<Shared>>,
    picker: Arc<crate::file_pick::FilePicker>,
) {
    lock(shared).file_picker = Some(picker);
}
/// The owner tick's file-pick drain (see [`crate::file_pick::FilePicker`]).
///
/// Takes the finished terminal out of the pending slot and hands it to the
/// waiting `cad_pick_file` call. A carrier with no picker is a no-op.
pub fn drain_file_pick(shared: &Arc<Mutex<Shared>>) {
    // Clone the seam out and release the shell lock before touching it, per the
    // `Shared` lock-order contract.
    let picker = lock(shared).file_picker.clone();
    if let Some(picker) = picker {
        picker.drain();
    }
}
/// The owner tick's application-domain drain (ADR-0053 D2).
///
/// Applies every queued token in admission order on the owner-thread session. A
/// host with no session this tick puts the tokens back (order preserved) for the
/// next tick instead of applying them against nothing; a session refusal is
/// printed and lands in `cad_status.error` (the session records it).
pub fn drain_application_domains(shared: &Arc<Mutex<Shared>>, session: Option<&CadSession>) {
    let tokens: Vec<String> = {
        let mut state = lock(shared);
        state.cad_application_domains.drain(..).collect()
    };
    let Some(session) = session else {
        let mut state = lock(shared);
        for token in tokens.into_iter().rev() {
            state.cad_application_domains.push_front(token);
        }
        return;
    };
    for token in tokens {
        if let Err(error) = session.set_application_domain(&token) {
            eprintln!("[probe] cad application domain rejected: {error}");
        }
    }
}
/// The owner tick's self-containment drain (ADR-0040 D3).
///
/// Takes the last-wins choice out of [`Shared`] under the lock and applies it on
/// the owner-thread session, exactly like [`drain_api_calls`]. A host with no
/// session leaves the choice queued for the next tick rather than applying it
/// against nothing; a session refusal is printed as its own technical reason and
/// also lands in `cad_status.error` (the session records it).
pub fn drain_embed_resources(shared: &Arc<Mutex<Shared>>, session: Option<&CadSession>) {
    let embed = {
        let mut state = lock(shared);
        state.cad_embed_resources.take()
    };
    let (Some(embed), Some(session)) = (embed, session) else {
        return;
    };
    if let Err(error) = session.set_embed_resources(embed) {
        eprintln!("[probe] cad embed resources rejected: {error}");
    }
}
/// Lock [`Shared`], recovering the guard from a poisoned mutex.
///
/// Lock order: callers must not hold the app-side render telemetry here (see the
/// module docs); the telemetry seam is never called with this guard held.
pub fn lock(shared: &Arc<Mutex<Shared>>) -> MutexGuard<'_, Shared> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
