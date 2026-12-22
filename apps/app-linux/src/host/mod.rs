//! Tauri host wiring: window + child webview + the GPU probe lifecycle.
//!
//! What this module builds depends on the installed `surfaceMode` (ADR 0024
//! D1/D2): `native-below` drives the native GPU presenter below the WebView,
//! while `dom-canvas` (X11/XWayland) builds **only** the window and the WebView —
//! the wasm session inside the page owns the pixels, so there is no native CAD
//! session, no GTK drawing area and no per-frame tick ([`surface`]).
//!
//! The probe is driven from the **Tauri event loop** (`RunEvent::MainEventsCleared`)
//! on the main thread; there is no second event loop.
//!
//! Ownership and threading (safety corrections):
//! - The GPU presenter is **main-thread-local** (a `thread_local` `RefCell`), not
//!   in the shared state: IPC commands run on worker threads and hold clones of
//!   that `Arc`, so a GPU object stored there could be dropped off the main
//!   thread. It is created, used and destroyed only on the main thread.
//! - Two mutexes are shared with worker threads after the WP1b split: the shell
//!   state ([`Shared`], in `cad-desktop-shell`) and [`RenderTelemetry`] (below).
//!   **Acquisition order is always `Shared` -> `RenderTelemetry`, never the
//!   reverse**; the [`ShellTelemetry`] implementation below only locks the
//!   telemetry mutex and therefore can never re-enter `Shared`.
//! - The shared state is **GPU-free**: only status and the input tracker cross
//!   threads, and the shell lock is never held across GPU work.
//! - The surface is explicitly stopped and released on `CloseRequested` and on
//!   `ExitRequested`/`Exit` (surface before window), not only after `Destroyed`
//!   (which arrives after the window is already gone, with no tick afterwards).
//!
//! Lifecycle:
//! - resize: the surface follows the window's physical size; a zero-size window
//!   (minimized/unmapped) **pauses** instead of reconfiguring to zero;
//! - minimize/restore: detected from the window state each tick and resumed when
//!   a non-zero size returns;
//! - GPU failure: recorded in [`ProbeStatus::error`], never a fabricated frame.

use std::cell::RefCell;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use cad_host::HostOptions;
use cad_platform::{ConfigStore, PlatformFiles};
use cad_render_wgpu::{ProbeStageTimings, PulledState};
use cad_ui_core::protocol::InputKind;
use cad_ui_core::session::CadSession;

mod admission;
mod host_read;
// The `dom-canvas` session descriptor relay (iron rule 8: the wasm session's own
// status, stored verbatim and relayed through `cad_status`). `pub(crate)` so the
// process-exit trigger in `crate::entry` can forget it.
pub(crate) mod canvas_session;
mod dispatch;
// The Options > Files folder chooser seam (portal on a worker thread; the owner
// tick drains the pending slot).
mod directory_host;
mod dom;
// The local file chooser seam for XREF Attach Browse (portal on a worker
// thread; the owner tick drains the pending slot).
mod file_host;
mod fonts;
mod init;
mod layers;
mod locale;
mod mcp;
mod options;
mod performance;
mod pinch_intake;
mod plugins;
mod popup;
mod postload;
mod presenter;
mod recent;
mod recovery_host;
mod release;
mod surface;
mod telemetry;
mod tick;
mod tick_evidence;
mod vendor;
mod ymodel_host;

#[cfg(test)]
mod tests;

// The shared Tauri command/state layer (the `#[tauri::command]` functions and
// the shell half of the former `Shared`) now lives in `cad-desktop-shell`; the
// `__cmd__*`/`__tauri_command_name_*` hidden macros moved with it, so no
// re-export shim remains here.
pub use cad_desktop_shell::commands::{
    cad_close_popup, cad_command, cad_commands, cad_open_popup, cad_set_selected_property,
    cad_set_selected_text, cad_set_setting, cad_set_tool_parameter, cad_set_tool_text,
    cad_set_view, cad_settings, cad_standard_view, cad_status, cad_tool_option, cad_tool_point,
    cad_tool_value, probe_input, probe_status, CadCommandAck,
};
pub(crate) use cad_desktop_shell::state::lock;
pub use cad_desktop_shell::state::new_shared;
pub use cad_desktop_shell::state::{ProbeShared, Shared, ShellPopupHost, ShellTelemetry};

/// The frozen `cad_status` snapshot for in-crate evidence drivers.
///
/// The IPC command now answers the `WireStatus` envelope (frozen fields plus the
/// typed `hostProfile`); evidence code inspects the frozen `CadStatus` fields
/// directly, so it reads the same shared projection the command wraps instead of
/// unwrapping the envelope at every call site.
pub(crate) fn cad_status_snapshot(
    shared: tauri::State<'_, ProbeShared>,
) -> cad_ui_core::session::CadStatus {
    cad_desktop_shell::commands::cad_status_impl(&shared.0)
}

pub use init::init;
pub use options::{
    LaunchOptions, ANIMATION_STEP, FRAME_INTERVAL, INITIAL_HEIGHT, INITIAL_WIDTH, WEBVIEW_LABEL,
    WINDOW_LABEL,
};
pub use popup::PopupAck;
// The host's own `invoke_handler`: the shared command list plus the `dom-canvas`
// seam (the typed `hostProfile` on `cad_status`, the runtime refusal channel and
// the explicit native-session refusals). See [`dispatch`].
pub use dispatch::invoke_handler;
// The full-window composite shared by `cad_capture_full` and the
// `YACR_PROBE_CAPTURE_FULL` evidence driver. Main-thread only.
pub(crate) use host_read::complete_capture_png;
// MCP capability startup composition (marks native-below supported; the
// listener only starts on an explicit `cad_mcp_start`).
pub(crate) use mcp::configure as configure_mcp;
pub(crate) use plugins::configure as configure_plugins;
// What the resolved `surfaceMode` may construct on the native side (ADR 0024
// D1/D2). One pure value, read by `init` and `tick`.
pub(crate) use surface::current as surface_plan;
// Evidence-only accessors (`YACR_PROBE_POPUP_EVIDENCE`): the host-side
// open/close functions and the `textEdit` payload derivation. Never used by the
// command path.
pub(crate) use popup::{close_popup_for_probe, open_popup_for_probe, text_edit_payload_for_probe};
// Evidence-only: the **same** selected-text admission `cad_set_selected_text`
// runs, so the text-edit popup phase queues through the real path instead of
// calling `CadSession::set_selected_text` directly.
pub(crate) use cad_ui_core::session::admit_selected_text;
pub use postload::requested_exit_code;
pub(crate) use postload::resolve_process_exit;
pub use presenter::{
    close_presenter, force_realize, force_unrealize, release_presenter, request_stop,
};
pub use tick::tick;

use postload::{ActualRenderSummary, PostloadPanPhase, PostloadPanState};

/// Main-thread-only CAD platform pieces (built once in `init`).
///
/// Holds `Rc` handles, so it lives in a thread-local and is never shared.
struct CadEnv {
    files: std::rc::Rc<dyn PlatformFiles>,
    config: std::rc::Rc<dyn ConfigStore>,
    surface: crate::platform::ReactSurface,
    options: HostOptions,
}

thread_local! {
    /// The GTK overlay bridge (GTK widgets + GPU presenter), main-thread only.
    static BRIDGE: RefCell<Option<crate::gtk_bridge::GtkOverlayOwner>> =
        const { RefCell::new(None) };
    /// The child webview, kept for bounded DOM diagnostics (main thread only).
    static WEBVIEW: RefCell<Option<tauri::Webview>> = const { RefCell::new(None) };
    /// The CAD session (`!Send`): created, driven and dropped on the main thread.
    static CAD: RefCell<Option<CadSession>> = const { RefCell::new(None) };
    /// The main-thread CAD platform pieces (see [`CadEnv`]).
    static CAD_ENV: RefCell<Option<CadEnv>> = const { RefCell::new(None) };
}

/// Read the durable `wgpu_backend` preference for the next presenter build.
///
/// The presenter is (re)built on the host main thread, so this reads once per
/// construction through the same `ConfigStore` every other user preference uses
/// — the renderer never does I/O and nothing is read per frame. `None` (platform
/// composition not built yet in probe-only runs, or an absent/unreadable
/// preference) maps to the renderer's `auto` default.
pub(crate) fn wgpu_backend_preference() -> Option<String> {
    CAD_ENV.with(|cell| {
        let env = cell.borrow();
        let env = env.as_ref()?;
        crate::platform::wgpu_backend_preference(env.config.as_ref())
    })
}

/// Apply the configured GPU-memory budget percentage to a render session.
///
/// The percentage is an **application policy**: the renderer resolves it against
/// the probed device-local VRAM (or an explicit `YACR_GPU_BUDGET_MB` cap), and
/// applies **no cap at all** when neither exists; it labels the result on
/// [`cad_render_wgpu::GpuMemoryReport::budget_source`]. The host never converts it
/// to bytes. The engine keeps the policy across device re-attach, because a
/// re-attach constructs a fresh renderer (see
/// [`cad_engine::render::RenderSessionHandle::set_gpu_budget_percent`]).
///
/// A value outside the renderer's accepted range is refused explicitly instead of
/// being truncated; the settings schema already validates `10..=100`.
pub(crate) fn apply_gpu_budget_percent(
    session: &cad_engine::render::RenderSessionHandle,
    percent: u32,
) -> bool {
    match u8::try_from(percent) {
        Ok(percent) => session.set_gpu_budget_percent(percent),
        Err(_) => {
            eprintln!("[probe] gpu budget ignored: {percent} is not a percentage in 0..=255");
            false
        }
    }
}

/// Apply one queued `cad_set_setting` write on the owner thread.
///
/// The session validates, persists and applies the change (its refusal is the real
/// error, surfaced through `cad_status`). When the write changed the effective
/// GPU-memory budget, the new percentage is installed on the live render session
/// immediately — a budget change must not wait for a restart, and it must not be
/// re-derived into bytes by the host.
pub(crate) fn apply_setting_write(
    session: &CadSession,
    key: cad_ui_core::session::CadSettingKey,
    value: cad_ui_core::session::CadSettingValue,
) {
    let before = session.settings().gpu_budget_percent;
    match session.apply_setting(key, value) {
        Ok(settings) if settings.gpu_budget_percent != before => {
            apply_gpu_budget_percent(&session.render_session(), settings.gpu_budget_percent);
        }
        Ok(_) => {}
        Err(error) => eprintln!("[probe] cad setting rejected: {error}"),
    }
}

/// App-side render telemetry: the former renderer half of `Shared`.
///
/// These fields name `cad-render-wgpu`/`cad-engine` types, so they cannot live in
/// `cad-desktop-shell` (both crates are forbidden there). The command layer sees
/// only the narrow [`ShellTelemetry`] seam.
///
/// # Lock order (frozen)
///
/// Never lock this mutex while holding nothing and then lock [`Shared`] inside
/// the same critical section: the only legal order is `Shared` ->
/// `RenderTelemetry`. The [`ShellTelemetry`] implementation below locks **only**
/// this mutex, which makes the reverse order impossible. The tick acquires the
/// shell lock first whenever it needs both.
pub struct RenderTelemetry {
    /// The most recent frame's per-stage timings (evidence).
    last_timings: Option<ProbeStageTimings>,
    /// The redraw pump's single-pending flag: the tick clears it, so the pump
    /// never queues more than one outstanding wake.
    wake_pending: Arc<AtomicBool>,
    /// The redraw pump that keeps the single Tauri loop awake.
    redraw_pump: Option<crate::redraw::RedrawPump>,
    /// Wall-clock time of the last rendered frame (frame-rate throttle).
    last_frame: Option<Instant>,
    /// Wall-clock time of the last periodic status log line.
    last_log: Option<Instant>,
    /// When the probe started; drives the bounded DOM-diagnostic schedule.
    diag_start: Instant,
    /// How many bounded DOM diagnostics have run (max 2).
    diag_runs: u32,
    /// `YACR_PROBE_NO_GPU`: skip the GPU presenter (WM/lifecycle baseline).
    no_gpu: bool,
    /// Last emitted engine render-gate diagnostic (dedup for the cad-log line).
    last_render_diag: Option<cad_engine::render::RenderDiagnostics>,
    /// Wall-clock time of the last emitted render-gate diagnostic (≤1 Hz).
    last_render_diag_log: Option<Instant>,
    /// Wall-clock time of the last bounded GPU-memory status line (≤1 Hz). The
    /// renderer's report is never read per frame: a 60 Hz allocator query would
    /// be wasted work (the policy only changes on a settings write).
    last_gpu_memory_log: Option<Instant>,
    /// The most recent **actual** render (render_seq/view/device), for the
    /// post-load pan driver's readiness/final-frame admission.
    last_actual_render: Option<ActualRenderSummary>,
    /// Observable state of the accelerated pulled organisation from the most
    /// recent **actual** render (`cad_render_wgpu::PulledState`). Surfaced through
    /// the `ShellTelemetry` seam in the `cad_status` evidence line.
    last_pulled_state: Option<PulledState>,
    /// Bounded post-load pan evidence driver state (`YACR_PROBE_POSTLOAD_PAN`).
    postload_pan: Option<PostloadPanState>,
    /// App handle for the post-load driver's bounded natural exit.
    app_handle: Option<tauri::AppHandle>,
    /// The bounded post-load driver's requested process exit status, propagated
    /// to the OS by the entry point after the event loop returns (`AppHandle::exit`
    /// alone was observed to leave the OS status 0).
    postload_pan_exit: Option<i32>,
}

impl RenderTelemetry {
    pub(crate) fn new() -> Self {
        Self {
            last_timings: None,
            wake_pending: Arc::new(AtomicBool::new(false)),
            redraw_pump: None,
            last_frame: None,
            last_log: None,
            diag_start: Instant::now(),
            diag_runs: 0,
            no_gpu: std::env::var_os("YACR_PROBE_NO_GPU").is_some(),
            last_render_diag: None,
            last_render_diag_log: None,
            last_gpu_memory_log: None,
            last_actual_render: None,
            last_pulled_state: None,
            postload_pan: crate::evidence::postload_pan_enabled().then(PostloadPanState::new),
            app_handle: None,
            postload_pan_exit: None,
        }
    }
}

/// Create the app-side render telemetry.
pub fn new_render_telemetry() -> Arc<Mutex<RenderTelemetry>> {
    Arc::new(Mutex::new(RenderTelemetry::new()))
}

/// Lock [`RenderTelemetry`], recovering the guard from a poisoned mutex.
///
/// Lock order: never call this before locking [`Shared`] in the same critical
/// section (see [`RenderTelemetry`]).
pub(crate) fn lock_telemetry(
    telemetry: &Arc<Mutex<RenderTelemetry>>,
) -> MutexGuard<'_, RenderTelemetry> {
    telemetry
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The `ShellTelemetry` implementation: reads/writes **only** the app-side
/// telemetry. It never locks [`Shared`], so the `Shared -> telemetry` order
/// cannot invert.
struct AppTelemetry(Arc<Mutex<RenderTelemetry>>);

impl ShellTelemetry for AppTelemetry {
    fn cad_status_evidence(&self) -> String {
        lock_telemetry(&self.0)
            .last_pulled_state
            .as_ref()
            .map(PulledState::to_string)
            .unwrap_or_else(|| "-".to_string())
    }

    fn note_input_accepted(&self, kind: InputKind) {
        // Post-load pan driver accounting: count host-admitted gesture inputs,
        // and flag a concurrent resize (which would make any view change
        // unattributable to the pan).
        let mut telemetry = lock_telemetry(&self.0);
        if let Some(pan) = telemetry.postload_pan.as_mut() {
            match kind {
                InputKind::PointerMove => pan.admitted_moves += 1,
                InputKind::PointerUp => pan.admitted_ups += 1,
                InputKind::Resize => {
                    if matches!(
                        pan.phase,
                        PostloadPanPhase::Gesture | PostloadPanPhase::AwaitingFinal
                    ) {
                        pan.concurrent_resize = true;
                    }
                }
                _ => {}
            }
        }
    }
}

/// The platform popup seam for the shared `cad_open_popup`/`cad_close_popup`
/// commands.
///
/// Popups are in-DOM overlays, so there is no window to create, focus or
/// destroy. The main-thread `textEdit` payload derivation stays in [`popup`];
/// this adapter only marshals the command onto the GTK main thread (through
/// [`crate::main_thread`]) and calls the shared lifecycle. It holds no `Shared`
/// handle (no reference cycle) and never locks the shell state itself.
struct AppPopupHost {
    app: tauri::AppHandle,
}

impl ShellPopupHost for AppPopupHost {
    fn open(&self, shared: &Arc<Mutex<Shared>>, kind: &str) -> Result<PopupAck, String> {
        let app = self.app.clone();
        let shared = shared.clone();
        let kind = kind.to_string();
        crate::main_thread::on_main_thread(&app, move || {
            popup::open_popup(&shared, &kind, &popup::HostPopupOps)
        })
    }

    fn close(&self, shared: &Arc<Mutex<Shared>>) -> Result<(), String> {
        let app = self.app.clone();
        let shared = shared.clone();
        crate::main_thread::on_main_thread(&app, move || popup::close_popup(&shared))
    }
}

/// Register the app-side seams on the shared shell state.
///
/// Called once during Tauri `setup`, before the frontend can invoke a command.
pub(crate) fn register_seams(
    app: &tauri::AppHandle,
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
) {
    {
        let mut state = lock(shared);
        state.telemetry = Some(Arc::new(AppTelemetry(telemetry.clone())));
        state.popup_host = Some(Arc::new(AppPopupHost { app: app.clone() }));
    }
    // Shell capability, not document state: the release page opener only knows how
    // to hand a fixed URL to the OS. Installed after the shell lock is released so
    // the configure helper takes it exactly once, like `telemetry`/`popup_host`.
    cad_desktop_shell::state::configure_release_opener(
        shared,
        Arc::new(release::XdgOpenReleaseOpener),
    );
    // Recent drawings: the durable list is on the main-thread CAD session, so the
    // shared commands reach it through this seam (a plain clone; no shell lock is
    // held across the main-thread hop).
    cad_desktop_shell::state::configure_recent_host(
        shared,
        recent::AppRecentHost::new(app.clone()),
    );
    // Recovery snapshots (ADR-0037 D12): the store and the open funnel live on
    // the same main-thread session, so the shared commands reach them through a
    // second seam of exactly that shape. The key is the whole open request; this
    // side resolves the path.
    cad_desktop_shell::state::configure_recovery_host(
        shared,
        recovery_host::AppRecoveryHost::new(app.clone()),
    );
    // The save dialog's self-containment preview (ADR-0040 D17): a read of the
    // open document plus its resource files, so it marshals onto the same
    // main-thread session. Only a carrier that installs a `.ymodel` archive has
    // this seam, and only `native-below` has that session.
    cad_desktop_shell::state::configure_ymodel_host(
        shared,
        ymodel_host::AppYmodelHost::new(app.clone()),
    );
    // Request-carrying reads (ADR-0042 D11): the caller supplies the request (a
    // BIM filter today), so the answer cannot be mirrored; one generic seam
    // marshals every kind onto the same main-thread session.
    cad_desktop_shell::state::configure_host_read_host(
        shared,
        host_read::host_read_host(app.clone(), shared.clone()),
    );
    // The Options > Files folder chooser: `native-below` only, because the
    // `dom-canvas` carrier has no local directory (the wasm session owns the
    // document there and its adapter refuses by name).
    directory_host::register(shared);
    // The local file chooser: `native-below` only, for the same reason as the
    // folder chooser. Other native carriers and `dom-canvas` leave the picker
    // unset and refuse `cad_pick_file` by marker.
    file_host::register(shared);
}
