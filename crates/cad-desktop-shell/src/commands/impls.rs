//! Command bodies of the desktop-only and because-tested `#[tauri::command]`
//! wrappers.
//!
//! The wrappers themselves must stay in [`super`] because `#[tauri::command]`
//! generates its `__cmd__*`/`__tauri_command_name_*` macros in the module that
//! declares them, and `tauri::generate_handler!` (also in [`super`]) expands to
//! calls of those macros. Everything that is *not* the attribute — the wire
//! projection, the seam calls and the admission gates — lives here as a plain
//! function, so the pieces the tests drive are the same ones the IPC path runs.

use std::sync::{Arc, Mutex};

use cad_ui_core::protocol::{InputKind, ProbeInput, ProbeInputAck, ProbeStatus};
use cad_ui_core::session::{
    wire, CadCommandAck, CadCommandAlias, CadFonts, CadLayers, CadRecentFiles, CadRecoveryFiles,
    CadSettings, CadYmodelResources, HostProfile, WireStatus,
};
use cad_ui_core::shell::{modal_gate_open, queue_cad_input, POPUP_MODAL_OPEN};

use crate::state::{lock, Shared};

/// Command body of [`super::probe_status`], without the Tauri state wrapper.
///
/// Split out so the wire-output goldens can call the **same** implementation
/// the IPC path runs (no duplicated projection in tests).
pub fn probe_status_impl(shared: &Arc<Mutex<Shared>>) -> ProbeStatus {
    lock(shared).shell.status.clone()
}

/// Command body of `cad_settings`, without the Tauri state wrapper.
///
/// Split out so the wire-shape tests read the **same** snapshot the IPC path
/// serves (no duplicated projection in tests).
pub fn cad_settings_impl(shared: &Arc<Mutex<Shared>>) -> Result<CadSettings, String> {
    wire::settings(&lock(shared).queue_reads())
}

/// Command body of `cad_set_setting`, without the Tauri state wrapper.
///
/// Split out so the wire-shape tests drive the **same** parse-and-admit path the
/// IPC command runs (never a re-implemented copy in the test).
pub fn cad_set_setting_impl(
    shared: &Arc<Mutex<Shared>>,
    key: &str,
    value: &serde_json::Value,
) -> Result<CadCommandAck, String> {
    let mut state = lock(shared);
    wire::set_setting(&mut state.queue_sink(), key, value)
}

/// Command body of `cad_layers`, without the Tauri state wrapper.
///
/// Split out so the wire-shape/golden tests can call the **same** implementation
/// the IPC path runs (no duplicated projection in tests).
pub fn cad_layers_impl(shared: &Arc<Mutex<Shared>>) -> Result<CadLayers, String> {
    wire::layers(&lock(shared).queue_reads())
}

/// Command body of `cad_fonts`, without the Tauri state wrapper.
///
/// Split out so the wire test can call the **same** implementation the IPC path
/// runs; the answer is the owner-tick mirror, never a read of the `!Send`
/// session.
pub fn cad_fonts_impl(shared: &Arc<Mutex<Shared>>) -> Result<CadFonts, String> {
    wire::fonts(&lock(shared).queue_reads())
}

/// Command body of `cad_bim_query`, without the Tauri state wrapper.
///
/// A **request-carrying** read (ADR-0042 D11): the filter and page window come
/// from the caller, so the answer is served by the host's generic
/// [`cad_ui_core::host_read::HostReadHost`] seam (the session is `!Send` and
/// owned by the owner thread) through
/// [`cad_ui_core::session::host_read::bim_query`]. One call answers the page
/// **and** the facet summary. A host that installs no seam keeps the shared
/// `unsupported-runtime: bimQuery` refusal — never an empty page.
pub fn cad_bim_query_impl(
    shared: &Arc<Mutex<Shared>>,
    filter: cad_ui_core::bim::BimFilterWire,
    offset: usize,
    limit: usize,
) -> Result<cad_ui_core::bim::BimQueryResponse, String> {
    cad_ui_core::session::host_read::bim_query(&lock(shared).queue_reads(), filter, offset, limit)
}

/// Command body of [`super::cad_recent_files`], without the Tauri state wrapper.
pub fn cad_recent_files_impl(shared: &Arc<Mutex<Shared>>) -> Result<CadRecentFiles, String> {
    // Clone the seam and release the shell lock before the (possibly blocking)
    // main-thread hop, per the `Shared` lock-order contract.
    let host = lock(shared).recent_host.clone();
    match host {
        Some(host) => host.list(),
        None => Err(format!(
            "unsupported-runtime: {}",
            cad_ui_core::session::RECENT_FILES_COMMAND
        )),
    }
}

/// Command body of [`super::cad_open_recent`], without the Tauri state wrapper.
pub fn cad_open_recent_impl(
    shared: &Arc<Mutex<Shared>>,
    opaque: &str,
    display_name: &str,
) -> Result<CadCommandAck, String> {
    let host = lock(shared).recent_host.clone();
    let Some(host) = host else {
        return Err(format!(
            "unsupported-runtime: {}",
            cad_ui_core::session::OPEN_RECENT_COMMAND
        ));
    };
    if opaque.trim().is_empty() {
        return Err(
            "recent.invalid_payload: the recent row has no file handle to reopen".to_string(),
        );
    }
    host.open_recent(opaque, display_name)?;
    Ok(CadCommandAck::accepted())
}

/// Command body of [`super::cad_open_path`], without the Tauri state wrapper.
///
/// A host without the seam refuses by name; a blank path is refused before the
/// seam is called. The seam enters the session's ordinary explicit-path open
/// funnel: `Started` becomes the admission ack, `Busy` surfaces the stable
/// `open.busy:` refusal and a platform/import error is returned unchanged. The
/// document outcome still arrives through `cad_status`, never here.
pub fn cad_open_path_impl(
    shared: &Arc<Mutex<Shared>>,
    path: &str,
) -> Result<CadCommandAck, String> {
    let host = lock(shared).recent_host.clone();
    let Some(host) = host else {
        return Err(format!(
            "unsupported-runtime: {}",
            cad_ui_core::session::OPEN_PATH_COMMAND
        ));
    };
    if path.trim().is_empty() {
        return Err(
            "openpath.invalid_payload: the file explorer row has no path to open".to_string(),
        );
    }
    host.open_path(path)?;
    Ok(CadCommandAck::accepted())
}

/// Command body of [`super::cad_set_recent_pinned`], without the Tauri state
/// wrapper.
///
/// A host without the recent seam refuses by name; a blank handle is refused
/// before the seam is called. The seam owns the durable-list validation, the
/// persistence and the rollback, and answers the updated real list.
pub fn cad_set_recent_pinned_impl(
    shared: &Arc<Mutex<Shared>>,
    opaque: &str,
    display_name: &str,
    pinned: bool,
) -> Result<CadRecentFiles, String> {
    let host = lock(shared).recent_host.clone();
    let Some(host) = host else {
        return Err(format!(
            "unsupported-runtime: {}",
            cad_ui_core::session::SET_RECENT_PINNED_COMMAND
        ));
    };
    if opaque.trim().is_empty() {
        return Err("recent.invalid_payload: the recent row has no file handle to pin".to_string());
    }
    host.set_pinned(opaque, display_name, pinned)
}

/// Command body of [`super::cad_recovery_files`], without the Tauri state wrapper.
pub fn cad_recovery_files_impl(shared: &Arc<Mutex<Shared>>) -> Result<CadRecoveryFiles, String> {
    // Clone the seam and release the shell lock before the (possibly blocking)
    // main-thread hop, per the `Shared` lock-order contract.
    let host = lock(shared).recovery_host.clone();
    match host {
        Some(host) => host.list(),
        None => Err(format!(
            "unsupported-runtime: {}",
            cad_ui_core::session::RECOVERY_FILES_COMMAND
        )),
    }
}

/// Command body of [`super::cad_open_recovery`], without the Tauri state wrapper.
pub fn cad_open_recovery_impl(
    shared: &Arc<Mutex<Shared>>,
    key: &str,
) -> Result<CadCommandAck, String> {
    let host = lock(shared).recovery_host.clone();
    let Some(host) = host else {
        return Err(format!(
            "unsupported-runtime: {}",
            cad_ui_core::session::OPEN_RECOVERY_COMMAND
        ));
    };
    if key.trim().is_empty() {
        return Err("recovery.invalid_payload: the recovery row has no key to open".to_string());
    }
    host.open_recovery(key)?;
    Ok(CadCommandAck::accepted())
}

/// Command body of [`super::cad_ymodel_resource_preview`], without the Tauri wrapper.
pub fn cad_ymodel_resource_preview_impl(
    shared: &Arc<Mutex<Shared>>,
) -> Result<CadYmodelResources, String> {
    // Clone the seam and release the shell lock before the (possibly blocking)
    // main-thread hop, per the `Shared` lock-order contract.
    let host = lock(shared).ymodel_host.clone();
    match host {
        Some(host) => host.preview(),
        None => Err(cad_ui_core::session::UNSUPPORTED_YMODEL.to_string()),
    }
}

/// Command body of [`super::cad_set_embed_resources`], without the Tauri wrapper.
pub fn cad_set_embed_resources_impl(
    shared: &Arc<Mutex<Shared>>,
    embed: bool,
) -> Result<CadCommandAck, String> {
    let mut state = lock(shared);
    if state.ymodel_host.is_none() {
        return Err(cad_ui_core::session::UNSUPPORTED_EMBED_RESOURCES.to_string());
    }
    if !state.shell.cad_mode {
        return Err("CAD is disabled in probe mode".to_string());
    }
    // Last wins: the tick applies the newest choice once (`Option`, not a queue).
    state.cad_embed_resources = Some(embed);
    Ok(CadCommandAck::accepted())
}

/// Command body of [`super::cad_pick_directory`], without the Tauri wrapper or the await.
///
/// Split out so a test can assert the admission and the no-picker refusal without
/// running an async runtime.
pub fn cad_pick_directory_impl(
    shared: &Arc<Mutex<Shared>>,
) -> Result<crate::directory::DirectoryPickReceiver, String> {
    // Clone the seam and release the shell lock before starting the worker, per
    // the `Shared` lock-order contract.
    let picker = lock(shared).directory_picker.clone();
    match picker {
        Some(picker) => picker.begin(),
        None => Err(cad_ui_core::session::UNSUPPORTED_PICK_DIRECTORY.to_string()),
    }
}

/// Command body of [`super::cad_pick_file`], without the Tauri wrapper or the await.
///
/// Split out so a test can assert the no-picker refusal, the request validation
/// and the admission without running an async runtime. A carrier with no picker
/// refuses with the shared marker **before** validating the request: the
/// capability is the first fact, and an invalid filter on a carrier that cannot
/// pick at all must not hide that.
pub fn cad_pick_file_impl(
    shared: &Arc<Mutex<Shared>>,
    title: Option<String>,
    extensions: Option<Vec<String>>,
) -> Result<crate::file_pick::FilePickReceiver, String> {
    // Clone the seam and release the shell lock before starting the worker, per
    // the `Shared` lock-order contract.
    let picker = lock(shared).file_picker.clone();
    let Some(picker) = picker else {
        return Err(cad_ui_core::session::UNSUPPORTED_PICK_FILE.to_string());
    };
    let request = crate::file_pick::FilePickRequest::new(title, extensions)?;
    picker.begin(request)
}

/// Command body of `cad_create_layer`, without the Tauri state wrapper.
pub fn cad_create_layer_impl(
    shared: &Arc<Mutex<Shared>>,
    name: String,
) -> Result<CadCommandAck, String> {
    let mut state = lock(shared);
    wire::create_layer(&mut state.queue_sink(), &name)
}

/// Command body of `cad_rename_layer`, without the Tauri state wrapper.
pub fn cad_rename_layer_impl(
    shared: &Arc<Mutex<Shared>>,
    layer: String,
    name: String,
) -> Result<CadCommandAck, String> {
    let mut state = lock(shared);
    wire::rename_layer(&mut state.queue_sink(), &layer, &name)
}

/// Command body of `cad_delete_layer`, without the Tauri state wrapper.
pub fn cad_delete_layer_impl(
    shared: &Arc<Mutex<Shared>>,
    layer: String,
) -> Result<CadCommandAck, String> {
    let mut state = lock(shared);
    wire::delete_layer(&mut state.queue_sink(), &layer)
}

/// Command body of `cad_set_layer_property`, without the Tauri state wrapper.
pub fn cad_set_layer_property_impl(
    shared: &Arc<Mutex<Shared>>,
    layer: String,
    key: String,
    value: String,
) -> Result<CadCommandAck, String> {
    let mut state = lock(shared);
    wire::set_layer_property(&mut state.queue_sink(), &layer, &key, &value)
}

/// Command body of `cad_command_aliases`, without the Tauri command wrapper.
pub fn cad_command_aliases_impl() -> Vec<CadCommandAlias> {
    wire::aliases()
}

/// Command body of [`super::cad_status`], without the Tauri state wrapper.
///
/// Split out so the wire-output goldens can call the **same** implementation
/// the IPC path runs (no duplicated projection in tests).
pub fn cad_status_impl(shared: &Arc<Mutex<Shared>>) -> cad_ui_core::session::CadStatus {
    // One projection for both paths: the host error and the live popup are
    // applied by `events::project_current_status`, the same function the per-tick
    // event flush calls, so `cad_status` and `status-changed` cannot diverge.
    let (status, telemetry) = {
        let state = lock(shared);
        (
            crate::events::project_current_status(&state),
            state.telemetry.clone(),
        )
    };
    // Env-gated, evidence-only JSON dump of the exact payload the frontend
    // receives. No behavior change: disabled unless `YACR_PROBE_CAD_LOG` is set.
    // The pulled organisation state is appended as a separate token (the JSON is
    // unchanged and stays first) so a skipped accelerated organisation is visible
    // next to the status payload.
    //
    // Lock order: the shell guard is released before the telemetry seam runs, so
    // the app-side implementation only ever locks the telemetry mutex (it never
    // re-enters `Shared`).
    if std::env::var_os("YACR_PROBE_CAD_LOG").is_some() {
        let pulled = telemetry
            .as_ref()
            .map(|telemetry| telemetry.cad_status_evidence())
            .unwrap_or_else(|| "-".to_string());
        match serde_json::to_string(&status) {
            Ok(json) => eprintln!("[probe] cad_status {json} pulled={pulled}"),
            Err(error) => eprintln!("[probe] cad_status serialize failed: {error} pulled={pulled}"),
        }
    }
    status
}

/// The exact `cad_status` wire object: the shared projection plus this carrier's
/// typed [`HostProfile`], with no `canvasSession` (native sessions report their
/// document through the shared snapshot itself).
///
/// Split out so the wire goldens serialize the **same** envelope the IPC command
/// returns; a native host cannot return references to its locally built values,
/// so the envelope owns them ([`WireStatus::owned`]).
pub fn cad_status_wire_impl(shared: &Arc<Mutex<Shared>>) -> WireStatus<'static> {
    WireStatus::owned(
        cad_status_impl(shared),
        HostProfile::native_below(),
        None::<serde_json::Value>,
    )
}

/// Whether the diagnostic input line is enabled.
///
/// Shares the host's existing evidence gate (`YACR_PROBE_CAD_LOG`) rather than
/// adding a second switch: evidence drivers already set it, and normal sessions
/// keep their stderr free of one line per pointer move.
fn input_trace_enabled() -> bool {
    crate::probe_log::evidence_log_enabled()
}

/// Command body of [`super::probe_input`], without the Tauri state wrapper.
///
/// Split out so the wire-output goldens can call the **same** implementation
/// the IPC path runs (no duplicated gate/queue logic in tests).
pub fn probe_input_impl(shared: &Arc<Mutex<Shared>>, input: ProbeInput) -> ProbeInputAck {
    let kind = input.kind;
    let sequence = input.sequence;
    // Modal popup gate (ADR-0021 D2): while a popup is open, every interaction
    // input is refused by name before the tracker sees it. `resize` still passes
    // because it carries no CAD intent and keeps the layout truthful while the
    // modal is up. This gate is host-owned, so the command line's blur path can
    // never release it.
    if !matches!(kind, InputKind::Resize) {
        let refused = {
            let state = lock(shared);
            modal_gate_open(&state.shell).then(|| state.shell.input.marker_offset())
        };
        if let Some(marker_offset) = refused {
            if input_trace_enabled() {
                eprintln!(
                    "[probe] input kind={} seq={sequence} accepted=false reason={POPUP_MODAL_OPEN}",
                    kind.as_str()
                );
            }
            return ProbeInputAck {
                accepted: false,
                sequence,
                marker_offset,
                terminal: kind.is_terminal(),
                reason: Some(POPUP_MODAL_OPEN.to_string()),
            };
        }
    }
    let ack = lock(shared).shell.input.apply(&input);
    // Evidence line: shows the real IPC path (invoke -> command -> tracker).
    // x/y/dx/dy/width are logged so the accepted input can be tied to real OS
    // coordinates (diagnosis only; identifiers stay English). Gated exactly like
    // the other probe evidence: a pointer move arrives at up to display rate, so
    // an always-on `eprintln!` is both log spam and avoidable main/IPC-thread work
    // in normal use. Evidence runs already set `YACR_PROBE_CAD_LOG=1`.
    if input_trace_enabled() {
        eprintln!(
            "[probe] input kind={} seq={} accepted={} marker={:.3} terminal={} reason={:?} x={:?} y={:?} dx={:?} dy={:?} width={:?}",
            kind.as_str(),
            sequence,
            ack.accepted,
            ack.marker_offset,
            ack.terminal,
            ack.reason,
            input.x,
            input.y,
            input.dx,
            input.dy,
            input.width,
        );
    }
    if !ack.accepted {
        return ack;
    }
    // Post-load pan driver accounting: count host-admitted gesture inputs, and
    // flag a concurrent resize (which would make any view change unattributable
    // to the pan). The app-side implementation locks only the telemetry mutex.
    let telemetry = lock(shared).telemetry.clone();
    if let Some(telemetry) = telemetry {
        telemetry.note_input_accepted(kind);
    }
    if matches!(kind, InputKind::Resize) {
        // The tick maps the accepted rect to GTK margins and canvas metrics.
        return ack;
    }
    let queued = {
        let mut state = lock(shared);
        queue_cad_input(&mut state.shell, &input)
    };
    match queued {
        Ok(()) => ack,
        Err(reason) => ProbeInputAck {
            accepted: false,
            sequence,
            marker_offset: ack.marker_offset,
            terminal: ack.terminal,
            reason: Some(reason),
        },
    }
}
