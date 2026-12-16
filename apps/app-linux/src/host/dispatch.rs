//! Host-owned IPC registration: the shared command list plus the `dom-canvas`
//! seam (ADR 0024 D1/D2/D5).
//!
//! Every desktop host registers the shared command list
//! (`cad_desktop_shell::commands::register_commands()`); a host whose every carrier
//! is `native-below` registers `vendor::register_commands_with_vendor()` instead,
//! which composes the same list with the three vendor commands. This host needs the
//! split because its `dom-canvas` branch must route those names to the wasm session
//! and refuse the native ones.
//!
//! The `dom-canvas` carrier needs two things that list cannot express, and both
//! are host policy, not shared state rules:
//!
//! 1. **the carrier must reach the UI**: every `cad_status` carries a typed
//!    `hostProfile` object (`cad_ui_core::session::HostProfile`). This host's
//!    `cad_status` answers the shared [`WireStatus`] envelope with
//!    [`HostProfile::dom_canvas`] plus the wasm session's descriptor; the
//!    `native-below` path answers the shared command's own envelope with
//!    [`HostProfile::native_below`]. The old story ("the field is present only on
//!    this carrier and absent on native-below") is dead: every carrier names
//!    itself in the same key.
//! 2. **a native-session command must refuse, not pretend**: on `dom-canvas` there
//!    is no native `CadSession`, so a command that would queue work for it is
//!    rejected **explicitly** (a rejected promise with a stable reason) instead of
//!    answering `{accepted:true}` for work nothing will ever drain (iron rule 8:
//!    the wasm session is the only `cad-db` authority, so the host must not grow a
//!    second queue as a "harmless" stand-in).
//! 3. **the chrome must be able to name the drawing without the shell mirroring
//!    document state**: the wasm session reports an opaque descriptor through
//!    `canvas_session_status` and this `cad_status` wrapper relays it as one extra
//!    `canvasSession` key ([`super::canvas_session`]). The value is the session's
//!    own report, stored verbatim; the host never opens, parses or derives
//!    anything from it. On `native-below` the command is refused — that carrier's
//!    native session already reports the document through the shared `cad_status`,
//!    and a second status path must not exist.
//!
//! 4. **the vocabulary must describe *this* carrier**: `cad_commands` and
//!    `cad_command_aliases` are shared commands, but their answer
//!    ([`command_vocabulary`], [`command_aliases`]) is table-driven and describes
//!    commands only the native `CadSession` can execute. On `dom-canvas` there is
//!    no such session — every one of those names is refused by
//!    [`native_session_refusal`] — so this host answers **empty** there. The chrome
//!    then refuses by name (`unsupported-runtime: <command>`) exactly as it does
//!    in a browser, instead of offering commands nothing can run.
//!
//! Registration is **not** duplicated: the shared handler is called for every
//! command it owns, so a command added to `cad-desktop-shell` is automatically
//! available here. Only the names in [`CANVAS_RUNTIME_FAILED_HOST_COMMAND`],
//! [`super::canvas_session::CANVAS_SESSION_STATUS_COMMAND`], [`CAD_STATUS_COMMAND`],
//! [`CAD_COMMANDS_COMMAND`], [`CAD_COMMAND_ALIASES_COMMAND`] and
//! [`NATIVE_SESSION_COMMANDS`] are decided here, and all of them are asserted
//! against the shared registry by a test.

use cad_desktop_shell::commands::CadCommandAlias;
use cad_ui_core::session::{HostProfile, WireStatus};
use tauri::ipc::Invoke;

use crate::backend::{surface_mode, SurfaceMode};

use super::canvas_session::{
    self, CanvasSessionAck, CanvasSessionDescriptor, CANVAS_SESSION_STATUS_COMMAND,
};
use super::ProbeShared;
use cad_desktop_shell::plugins::is_plugin_command;
use cad_desktop_shell::vendor::is_vendor_command;

/// Commands this module answers itself, with the carrier they are routed on.
///
/// `canvas_runtime_failed` is routed on **every** carrier: on `dom-canvas` it ends
/// the process, and on `native-below` it answers with an explicit "wrong carrier"
/// refusal instead of Tauri's generic "command not found" (the release asset never
/// calls it there, so the wire of a real run is unchanged).
///
/// `cad_status` is routed **only** on `dom-canvas`, because this host answers it
/// with the `dom-canvas` `hostProfile` plus the session descriptor; `native-below`
/// keeps the shared envelope (its own `native-below` profile, no canvas).
pub const CANVAS_RUNTIME_FAILED_HOST_COMMAND: &str = "canvas_runtime_failed";

/// The shared command this module re-implements on the `dom-canvas` carrier (the
/// typed `hostProfile` plus the optional session descriptor).
pub const CAD_STATUS_COMMAND: &str = "cad_status";

/// The shared vocabulary command, answered **empty** on `dom-canvas`.
pub const CAD_COMMANDS_COMMAND: &str = "cad_commands";

/// The shared alias-table command, answered **empty** on `dom-canvas`.
pub const CAD_COMMAND_ALIASES_COMMAND: &str = "cad_command_aliases";

/// The command vocabulary this host publishes on `mode`.
///
/// `native-below` is the shared table byte for byte
/// (`cad_ui_core::session::admissible_names`). `dom-canvas` is **empty**, and that
/// is a real answer, not a missing one: the desktop table describes commands only
/// the native `CadSession` can execute, this carrier has none (iron rule 8), and
/// every one of those names is refused by [`native_session_refusal`] anyway. An
/// empty list makes the chrome refuse by name — the vocabulary a browser and an
/// Android WebView already see, because theirs is the wasm session's.
///
/// Pure (no state, no environment), so the rule is unit-tested.
pub fn command_vocabulary(mode: SurfaceMode) -> Vec<&'static str> {
    match mode {
        SurfaceMode::NativeBelow => cad_ui_core::session::admissible_names(),
        SurfaceMode::DomCanvas => Vec::new(),
    }
}

/// The alias table this host publishes on `mode`; empty on `dom-canvas` for the
/// same reason as [`command_vocabulary`] (an alias is a suggestion that would
/// resolve onto a command this carrier refuses).
pub fn command_aliases(mode: SurfaceMode) -> Vec<CadCommandAlias> {
    match mode {
        SurfaceMode::NativeBelow => cad_desktop_shell::commands::cad_command_aliases_impl(),
        SurfaceMode::DomCanvas => Vec::new(),
    }
}

/// Shared commands that need the native `CadSession` this carrier does not have.
///
/// They all answer `{accepted:true}` (or a session read) for work performed by the
/// per-frame owner tick on the native session. On `dom-canvas` nothing drains
/// those queues, so an `accepted` answer would be a fake success; the dispatcher
/// rejects them with [`native_session_refusal`]'s reason instead.
///
/// Deliberately **not** in this list:
/// * `cad_settings` / `cad_open_popup` / `cad_close_popup` — the shell's
///   settings/popup-gate policy, which ADR 0024 D2 keeps on the host; without a
///   session they already refuse explicitly (`cad_waiting`, or the `textEdit`
///   payload derivation) rather than fabricating data;
/// * `cad_commands` / `cad_command_aliases` — shell policy too, but their answer is
///   the **vocabulary**, so refusing would leave the chrome with no way to learn
///   what this carrier cannot do. They are answered empty instead
///   ([`command_vocabulary`]): a real "nothing here", which the chrome turns into a
///   refusal by name;
/// * `probe_input` — no input lane exists on this carrier (the wasm session takes
///   the pointer directly), and the shared path already refuses with `cad_waiting`.
///
/// The layer commands **are** in this list: their rows and their mutations (the
/// three session-only ones plus the create/rename/delete table writes and the
/// `cad_set_layer_property` attribute write) are performed by the native
/// `CadSession` on the owner tick, and this carrier has none (the wasm session in
/// the WebView is the only CAD authority there). `cad_fonts` is here for the same
/// reason: the face registry lives on the native session.
pub const NATIVE_SESSION_COMMANDS: &[&str] = &[
    "cad_command",
    "cad_set_tool_parameter",
    "cad_tool_point",
    "cad_tool_option",
    "cad_tool_value",
    "cad_set_tool_text",
    "cad_set_selected_text",
    "cad_set_selected_property",
    "cad_standard_view",
    "cad_set_view",
    "cad_set_setting",
    "cad_layers",
    "cad_fonts",
    "cad_set_layer_visible",
    "cad_restore_layers",
    "cad_set_active_layer",
    "cad_create_layer",
    "cad_rename_layer",
    "cad_delete_layer",
    "cad_set_layer_property",
];

/// The explicit reason a native-session command is refused on `dom-canvas`.
///
/// Machine-readable and stable: it names the carrier and the command, so a caller
/// never has to guess why the request was not queued. Pure (no state, no
/// environment) so the refusal table is unit-tested.
pub fn native_session_refusal(command: &str, mode: SurfaceMode) -> Option<String> {
    if mode != SurfaceMode::DomCanvas || !NATIVE_SESSION_COMMANDS.contains(&command) {
        return None;
    }
    Some(format!(
        "unsupported_on_surface_mode: {command} needs a native CAD session, and surfaceMode={} \
         has none (the wasm session in the WebView is the only CAD authority)",
        mode.wire_name()
    ))
}

/// `cad_status` on the `dom-canvas` carrier: the real host snapshot + the typed
/// carrier profile + the session's reported descriptor.
///
/// The snapshot itself is the shared command's own output, so this wrapper cannot
/// drift from it (no duplicated projection). There is no native CAD session on
/// this path, so the snapshot is the explicit "no native document" one — the host
/// reports what *it* knows; document state lives in the wasm session and is not
/// mirrored here (ADR 0024 D2). `canvasSession` is that session's own report, not
/// a host-side document read.
///
/// The envelope is [`WireStatus`] (the shared definition), so this host no longer
/// keeps a look-alike `DomCanvasStatus`: the frozen `CadStatus` fields stay first,
/// then the always-present `hostProfile` ([`HostProfile::dom_canvas`]), then the
/// optional `canvasSession`. The old top-level `surfaceMode` key is gone.
#[tauri::command]
pub fn cad_status(
    shared: tauri::State<'_, ProbeShared>,
) -> WireStatus<'static, CanvasSessionDescriptor> {
    WireStatus::owned(
        cad_desktop_shell::commands::cad_status_impl(&shared.0),
        HostProfile::dom_canvas(),
        canvas_session::current_descriptor(),
    )
}

/// `canvas_runtime_failed` command: the `dom-canvas` transport cannot draw.
///
/// Wire shape `{ step, detail }`, exactly what
/// `apps/desktop-ui/src/canvas-host.ts` forwards. On the `dom-canvas` carrier this
/// ends the process through [`crate::canvas_runtime::refuse`] (marker first, i18n
/// diagnostic, exit code `6`); there is no blank-canvas success and no fallback.
///
/// On `native-below` the carrier does not exist, so a report is a programming error
/// in the caller: it is refused explicitly and the process keeps running (never a
/// silent success, and never the wrong fault domain's exit code).
#[tauri::command]
pub fn canvas_runtime_failed(step: String, detail: Option<String>) -> Result<(), String> {
    let mode = surface_mode();
    if mode != SurfaceMode::DomCanvas {
        return Err(format!(
            "unsupported_on_surface_mode: {} is a surfaceMode={} report, and this host runs {}",
            crate::canvas_runtime::CANVAS_RUNTIME_FAILED_COMMAND,
            SurfaceMode::DomCanvas.wire_name(),
            mode.wire_name()
        ));
    }
    crate::canvas_runtime::refuse(&step, detail.as_deref().unwrap_or(""))
}

/// `canvas_session_status` command: the wasm session reports its own descriptor.
///
/// The command exists **only** so the `dom-canvas` chrome can name the drawing
/// without the native shell mirroring document state (iron rule 8): the body is
/// the session's own report, stored verbatim by [`canvas_session`] and relayed
/// through `cad_status.canvasSession`. Routed on every carrier
/// (see [`invoke_handler`]); on `native-below` it rejects explicitly.
#[tauri::command]
pub fn canvas_session_status(request: tauri::ipc::Request<'_>) -> Result<CanvasSessionAck, String> {
    canvas_session::report_from_body(request.body())
}

/// `cad_commands` on this host: [`command_vocabulary`] for the installed carrier.
///
/// Registered here (not only in the shared handler) so the `dom-canvas` carrier
/// can answer **empty** instead of advertising the desktop table. `native-below`
/// answers exactly what the shared command answers.
#[tauri::command]
pub fn cad_commands() -> Vec<&'static str> {
    command_vocabulary(surface_mode())
}

/// `cad_command_aliases` on this host: [`command_aliases`] for the installed
/// carrier (empty on `dom-canvas`, see [`command_vocabulary`]).
#[tauri::command]
pub fn cad_command_aliases() -> Vec<CadCommandAlias> {
    command_aliases(surface_mode())
}

/// The host-only commands of this module, as one handler.
///
/// Separate so the `generate_handler!` closure has a concrete return type to
/// infer its runtime parameter from.
fn host_commands<R: tauri::Runtime>() -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        canvas_runtime_failed,
        canvas_session_status,
        cad_status,
        cad_commands,
        cad_command_aliases,
        cad_desktop_shell::vendor::cad_vendor_records,
        cad_desktop_shell::vendor::cad_vendor_apply,
        cad_desktop_shell::vendor::cad_vendor_status,
        cad_desktop_shell::plugins::cad_plugin_status,
        cad_desktop_shell::plugins::cad_plugin_install,
        cad_desktop_shell::plugins::cad_plugin_enable,
        cad_desktop_shell::plugins::cad_plugin_uninstall,
        cad_desktop_shell::plugins::cad_plugin_read_entry,
        cad_desktop_shell::plugins::cad_plugin_config_read,
        cad_desktop_shell::plugins::cad_plugin_config_write,
        cad_desktop_shell::mcp::cad_mcp_status,
        cad_desktop_shell::mcp::cad_mcp_start,
        cad_desktop_shell::mcp::cad_mcp_stop,
        cad_desktop_shell::mcp::cad_mcp_poll,
        cad_desktop_shell::mcp::cad_mcp_respond,
        cad_desktop_shell::release::cad_open_release_page
    ]
}

/// Build the app's `invoke_handler`.
///
/// Every command not owned by this module goes to the shared handler unchanged, so
/// `native-below` keeps exactly the registration it had before this file existed.
pub fn invoke_handler<R: tauri::Runtime>() -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    let shared = cad_desktop_shell::commands::register_commands::<R>();
    let host = host_commands::<R>();
    move |invoke: Invoke<R>| {
        // Own the command name before `invoke` is moved into a handler.
        let command = invoke.message.command().to_string();
        let mode = surface_mode();
        if command == CANVAS_RUNTIME_FAILED_HOST_COMMAND {
            // Routed on every carrier: the command itself knows which one it runs
            // on and refuses explicitly (with no exit) when it is not `dom-canvas`.
            return host(invoke);
        }
        if command == CANVAS_SESSION_STATUS_COMMAND {
            // Routed on every carrier for the same reason: it stores the wasm
            // session's descriptor on `dom-canvas` and refuses explicitly on
            // `native-below` (no silent success, no second status path).
            return host(invoke);
        }
        if is_plugin_command(&command) {
            // Routed on every carrier: the command itself answers
            // `supported:false` / `accepted:false` with the stable carrier reason
            // on `dom-canvas`, so the chrome gets the frontend wire shape rather
            // than a Tauri "command not found".
            return host(invoke);
        }
        if cad_desktop_shell::mcp::is_mcp_command(&command) {
            // Same shell-capability routing: `cad_mcp_status` stays
            // `supported:false` with the named reason when no listener started.
            return host(invoke);
        }
        if cad_desktop_shell::release::is_release_command(&command) {
            // Shell capability with a fixed URL and no arguments. Routed on every
            // carrier before the surface-mode branch: it performs no CAD work, so
            // neither carrier has a reason to refuse it.
            return host(invoke);
        }
        if is_vendor_command(&command) {
            if mode == SurfaceMode::DomCanvas {
                // That carrier's wasm session serves the same pass from
                // `apps/app-web`; a native command here would have no document.
                invoke.resolver.reject(format!(
                    "unsupported_on_surface_mode: {command} is a native vendor pass command,                      and surfaceMode={} has none (the wasm session owns the document there)",
                    mode.wire_name()
                ));
                return true;
            }
            return host(invoke);
        }
        if mode == SurfaceMode::DomCanvas {
            if let Some(reason) = native_session_refusal(&command, mode) {
                // Explicit refusal: a rejected promise with a stable reason. No
                // queue entry, no `accepted:true`, no fabricated status.
                invoke.resolver.reject(reason);
                return true;
            }
            if command == CAD_STATUS_COMMAND
                || command == CAD_COMMANDS_COMMAND
                || command == CAD_COMMAND_ALIASES_COMMAND
            {
                // The status carries the carrier (and the session descriptor); the
                // two vocabulary answers must describe this carrier, not the
                // native one it does not have.
                return host(invoke);
            }
        }
        shared(invoke)
    }
}

#[cfg(test)]
mod tests;
