//! Generic host shell state and CAD admission (UI-framework-free).
//!
//! A native UI host shares a single GPU-free state object between its main
//! thread and any IPC workers: status, the input tracker, the bounded CAD
//! command/input queues and the host-side error model. This module owns that
//! state and the admission helpers so every host applies the **same** bounded
//! queue semantics and the **same** error projection.
//!
//! It carries no windowing toolkit and no GPU: the concrete host wraps
//! [`ShellState`] and adds its own toolkit-specific fields (windows, redraw
//! pumps, telemetry). A host that keeps its probe/Tauri fields in the same
//! struct can deref to [`ShellState`] so its existing field accesses resolve
//! here.

// `std::time::Instant::now()` panics on wasm32-unknown-unknown ("time not
// implemented on this platform"); `web-time` re-exports std elsewhere, so this
// is a no-op off wasm.
use std::time::Duration;

use web_time::Instant;

use crate::protocol::{InputTracker, ProbeInput, ProbeStatus};
use crate::session::{
    canonical_command_name, shell_setting_argument, typed_command_argument,
    unsupported_command_reason, unsupported_status, CadPopup, CadStatus, ARGUMENT_SELECTORS,
    SHELL_SETTING_SELECTORS,
};

/// Bounded main-thread CAD command queue capacity (admission only, not completion).
pub const CAD_COMMAND_CAP: usize = 256;
/// Bounded ordered main-thread CAD input queue capacity.
pub const CAD_INPUT_CAP: usize = 512;

/// Minimum interval between presented frames while the host is **idle**
/// (bounds CPU/GPU work to ~60 fps).
pub const FRAME_INTERVAL: Duration = Duration::from_millis(16);
/// Minimum interval while pointer/command input is active.
///
/// A 16 ms gate is 62.5 Hz: against a 60 Hz display every ~10th frame lands in
/// the same refresh, and the input queue can wait a full gate (0–16 ms) before
/// the crosshair moves. Matching each native host's 8 ms redraw pump while input
/// is live gives the presenter a fresh cursor position for every refresh (the
/// presenter still drops surplus frames), and the queue wait drops to ≤8 ms.
/// Idle frames keep the 16 ms cap, so a still window is unchanged.
pub const FRAME_INTERVAL_ACTIVE: Duration = Duration::from_millis(8);
/// How long after the last admitted input the host stays on the active cadence.
///
/// Two idle frame periods: a 60 Hz pointer stream arrives every ~16.7 ms, so
/// this keeps the gate open for the whole gesture without staying hot forever.
pub const INPUT_ACTIVE_WINDOW: Duration = Duration::from_millis(32);

/// Whether input currently owns the frame cadence: queued work or an input
/// admitted within [`INPUT_ACTIVE_WINDOW`].
///
/// Pure so every native carrier's tick gate is contract-testable without an
/// event loop.
pub fn input_active(pending: bool, last_input_age: Option<Duration>) -> bool {
    pending || last_input_age.is_some_and(|age| age <= INPUT_ACTIVE_WINDOW)
}

/// The frame gate for this tick (active vs idle).
pub fn frame_interval(active: bool) -> Duration {
    if active {
        FRAME_INTERVAL_ACTIVE
    } else {
        FRAME_INTERVAL
    }
}

/// Stable refusal reason while a modal popup holds the host input gate
/// (ADR-0021 D2). The gate is host-owned: it is **not** the UI's
/// `suspendPointer`, so an external click that releases that suspension can
/// never un-gate CAD input.
pub const POPUP_MODAL_OPEN: &str = "popup.modal_open";

/// The kind of a host-side (transport) CAD error.
///
/// A good event clears only its **own** kind, so a successful present never
/// hides an open failure and a successful bind never hides a present error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostErrorKind {
    /// `set_render_session` (device attach) failed.
    Bind,
    /// A CAD frame present/render failed.
    Present,
    /// The owner-thread CAD tick failed.
    Tick,
    /// The webview renderer process failed (the UI can no longer render).
    ///
    /// Recorded by trigger ③ of the popup lifecycle on the way to clearing the
    /// modal gate, so a crash is visible in `cad_status.error` instead of only
    /// releasing input silently.
    Renderer,
}

/// A host-side CAD error (technical caption + kind). Never UI prose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostError {
    pub kind: HostErrorKind,
    pub text: String,
}

/// GPU-free state shared with a host's IPC commands.
///
/// Deliberately carries **no** toolkit or GPU object: only status, the input
/// tracker, the bounded CAD queues and the transport error cross threads.
#[derive(Debug)]
pub struct ShellState {
    /// The probe status returned to the frontend.
    pub status: ProbeStatus,
    /// Input/sequence tracker (marker offset and interaction state).
    pub input: InputTracker,
    /// Set by destroy/exit handling; the tick performs the stop and release.
    pub stop_requested: bool,
    /// Whether the presenter has been stopped and released.
    pub stopped: bool,
    /// Whether the last tick paused (minimized / zero-size) the probe.
    pub paused: bool,
    /// Count of ticks that passed the frame-rate throttle (diagnostic).
    pub ticks: u64,
    /// Chosen present mode label (evidence).
    pub present_mode: Option<String>,
    /// Whether the CAD session path is enabled (false in `--probe` mode).
    pub cad_mode: bool,
    /// Whether the main-thread CAD session has been created.
    pub cad_ready: bool,
    /// Bounded main-thread CAD command queue (admission only; not completion).
    pub cad_commands: Vec<String>,
    /// Owner-tick mirror of the session's runtime `ALIASEDIT ADD` rows.
    ///
    /// The session is `!Send` and the IPC thread admits commands before the
    /// owner tick applies them, so the gate needs its own copy of the rows to
    /// admit a user-defined alias and normalize it to the canonical target before
    /// it reaches [`Self::cad_commands`]. The tick refreshes it from
    /// `CadSession::runtime_command_aliases`; empty means "the build's static
    /// alias table only".
    pub command_aliases: Vec<(String, String)>,
    /// Bounded ordered main-thread CAD input queue.
    pub cad_inputs: Vec<ProbeInput>,
    /// Bounded per-input IPC receive time (`seq -> Instant`), for the env-gated
    /// drag-latency telemetry. Kept separate from the input queue (no queue
    /// change) and capped at [`CAD_INPUT_CAP`].
    pub cad_input_recv: Vec<(u64, Instant)>,
    /// Latest `cad_status` snapshot (main-thread derived; cloned for IPC).
    pub cad_status: Option<CadStatus>,
    /// Last real **host-side** (transport) CAD error (bind/present/tick). CAD
    /// business/open failures live in the CadSession snapshot instead.
    pub cad_host_error: Option<HostError>,
    /// The presenter generation whose bind attempt failed. A bind is attempted
    /// **once** per generation: until the generation changes (a new device) no
    /// further attempt is made, so there is no per-tick initialization loop.
    pub cad_bind_failed_generation: Option<u64>,
    /// The open modal popup, or `None` while none is open (ADR-0021 D1/D2).
    ///
    /// This is the host's **input gate** as well as the value projected onto
    /// `cad_status.popup`: while it is `Some`, [`admit_command`] and
    /// [`queue_cad_input`] refuse with [`POPUP_MODAL_OPEN`]. It is set only
    /// after a fully validated open request and cleared by exactly four
    /// triggers: an explicit close/Esc, a UI reload, a renderer process failure
    /// and process exit. It is therefore independent of any UI-side pointer
    /// suspension, which a blur can release at any time.
    pub popup: Option<CadPopup>,
}

impl ShellState {
    /// A fresh shell state for a host whose CAD session path is `cad_mode`.
    ///
    /// When the CAD session is disabled (probe mode) the initial status is an
    /// explicit "CAD is disabled" snapshot, never a fabricated document.
    pub fn new(cad_mode: bool) -> Self {
        Self {
            status: ProbeStatus::default(),
            input: InputTracker::new(),
            stop_requested: false,
            stopped: false,
            paused: false,
            ticks: 0,
            present_mode: None,
            cad_mode,
            cad_ready: false,
            cad_commands: Vec::new(),
            command_aliases: Vec::new(),
            cad_inputs: Vec::new(),
            cad_input_recv: Vec::new(),
            cad_status: if cad_mode {
                None
            } else {
                Some(unsupported_status(Some(
                    "CAD is disabled in probe mode".into(),
                )))
            },
            cad_host_error: None,
            cad_bind_failed_generation: None,
            popup: None,
        }
    }

    /// Whether input currently owns the frame cadence for this shell: queued CAD
    /// work, or an input admitted within [`INPUT_ACTIVE_WINDOW`] of `now`.
    ///
    /// This is the shared input-hot frame gate every native carrier's tick uses;
    /// the rule itself lives in the free [`input_active`] (one implementation).
    pub fn input_active(&self, now: Instant) -> bool {
        let pending = !self.cad_inputs.is_empty() || !self.cad_commands.is_empty();
        let last_age = self
            .cad_input_recv
            .last()
            .map(|(_, received)| now.saturating_duration_since(*received));
        input_active(pending, last_age)
    }
}

/// Record a host-side error of `kind` (replacing any previous host error).
pub fn note_host_error(state: &mut ShellState, kind: HostErrorKind, text: String) {
    state.cad_host_error = Some(HostError { kind, text });
}

/// Clear the host error **only** if it is of `kind` (never a different kind, and
/// never a CadSession business error, which lives in the snapshot).
pub fn clear_host_error(state: &mut ShellState, kind: HostErrorKind) {
    if state
        .cad_host_error
        .as_ref()
        .is_some_and(|error| error.kind == kind)
    {
        state.cad_host_error = None;
    }
}

/// Project the CadSession snapshot plus the host-side error into the status the
/// frontend reads.
///
/// No false clear: when the host error is absent the snapshot's own (business /
/// open) error is preserved; when both exist they are both shown.
pub fn projected_status(mut snapshot: CadStatus, host_error: Option<&str>) -> CadStatus {
    snapshot.error = match (host_error, snapshot.error.take()) {
        (Some(host), Some(business)) => Some(format!("{host}; {business}")),
        (Some(host), None) => Some(host.to_string()),
        (None, business) => business,
    };
    snapshot
}

/// Project the host's live modal-popup state onto a status snapshot.
///
/// The session never owns a window, so `popup` is `None` in every snapshot it
/// assembles; the host applies its real value here when it answers
/// `cad_status` (ADR-0021 D1/D2). Passing `None` clears the block, so a closed
/// popup is never reported as still open.
pub fn projected_popup(mut snapshot: CadStatus, popup: Option<&CadPopup>) -> CadStatus {
    snapshot.popup = popup.cloned();
    snapshot
}

/// Whether the host's modal input gate is set (ADR-0021 D2).
///
/// Independent from any UI-side pointer suspension: it is cleared only by the
/// popup lifecycle (explicit close, reload, renderer crash, process exit),
/// never by a DOM `blur`.
pub fn modal_gate_open(state: &ShellState) -> bool {
    state.popup.is_some()
}

/// Whether a bind may be attempted: never once ready, and never again for the
/// generation that already failed (fail-stop until the generation changes).
pub fn bind_allowed(ready: bool, failed_generation: Option<u64>, owner_generation: u64) -> bool {
    !ready && failed_generation != Some(owner_generation)
}

/// The gate of the `cad_command` channel: the modal popup gate, the command
/// vocabulary (a name outside it is refused before the queue is touched), CAD
/// mode, then the bound.
///
/// Returns the **normalized line to store** — the canonical selector, or
/// `"<SELECTOR> <argument>"` for an argument form — so the queue never carries
/// an alias. Shared by [`admit_command`] and
/// [`crate::session::wire::command`], so the desktop queue and a synchronous sink
/// answer identically.
///
/// Argument forms are admitted by their base selector and queued **with** the
/// argument, because the session — not this gate — validates the value (`ZOOM
/// 0`, `SETVAR PDMODE abc` and `NAVVCUBEDISPLAY 7` are refused there with a
/// reason recorded for `cad_status.error`). The drawing argument forms are
/// [`crate::session::ARGUMENT_SELECTORS`]; the five appearance/navigation
/// selectors (`NAVBAR`, `NAVVCUBE`, `NAVVCUBEDISPLAY`, `DISPLAYVIEWCUBEIN2D`,
/// `DISPLAYVIEWCUBEIN3D`) are settings writes, so they come from their own
/// table ([`shell_setting_argument`]). A name outside both stays unsupported
/// (`LINE 2`).
pub fn check_command(
    cad_mode: bool,
    modal_open: bool,
    pending: usize,
    command: &str,
) -> Result<String, String> {
    check_command_with_aliases(cad_mode, modal_open, pending, command, &[])
}

/// [`check_command`] with the session's runtime alias rows.
///
/// The rows are `(ALIAS, CANONICAL_TARGET)` pairs from `ALIASEDIT ADD` (uppercased
/// alias, canonical target). They are consulted **before** the static tables so a
/// runtime alias really shadows a built-in selector, exactly like the session's
/// own resolution. The queued line is always the canonical target — the queue
/// never carries an alias, matching the static names it already normalizes.
///
/// A disabled name (`UNDEFINE`) needs no special case here: it is still a static
/// name, so the gate admits it and the session refuses it at dispatch with
/// `command.undefined: <NAME>` (the frontend may keep offering the name). Only a
/// **new** runtime alias spelling needs this hook, because the static gate would
/// otherwise refuse it as unknown before the session could resolve it.
pub fn check_command_with_aliases(
    cad_mode: bool,
    modal_open: bool,
    pending: usize,
    command: &str,
    aliases: &[(String, String)],
) -> Result<String, String> {
    // The modal gate comes first: while a popup owns input, *every* CAD command
    // is refused by name (even one the router would otherwise reject), and the
    // refusal never depends on the UI having stopped forwarding.
    if modal_open {
        return Err(POPUP_MODAL_OPEN.into());
    }
    let queued = if let Some(normalized) = runtime_alias_line(command, aliases) {
        normalized
    } else if let Some(normalized) = canonical_command_name(command) {
        normalized.to_string()
    } else if let Some((selector, argument)) = typed_command_argument(command) {
        format!("{selector} {argument}")
    } else if let Some((selector, argument)) = shell_setting_argument(command) {
        // The five appearance/navigation selectors are settings writes, not
        // `CommandId` dispatches, so they are not drawing-argument selectors —
        // but a typed `NAVVCUBEDISPLAY 3` / `DISPLAYVIEWCUBEIN2D OFF` is a real
        // line the session resolves. Without this branch the gate refused the
        // line before the queue existed, so the selectors worked only when
        // driven straight into `CadSession::command` (the host unit tests) and
        // never from the command line or a ribbon button on a real host.
        format!("{selector} {argument}")
    } else {
        return Err(unsupported_command_reason(command));
    };
    if !cad_mode {
        return Err("CAD is disabled in probe mode".into());
    }
    if pending >= CAD_COMMAND_CAP {
        return Err("CAD command queue is full".into());
    }
    Ok(queued)
}

/// Normalize a runtime-alias line to its canonical target, if one applies.
///
/// Two shapes are supported, mirroring the static gate: a name-only alias
/// (`QQ` → `FIT`) and an alias whose target takes a typed argument
/// (`Z2 2` → `ZOOM 2`, only when the target is a real argument selector). An
/// alias whose target is name-only keeps the static refusal for `QQ 2`, never a
/// fabricated argument.
fn runtime_alias_line(command: &str, aliases: &[(String, String)]) -> Option<String> {
    if aliases.is_empty() {
        return None;
    }
    let trimmed = command.trim();
    let key = trimmed.to_ascii_uppercase();
    if let Some((_, target)) = aliases.iter().find(|(alias, _)| *alias == key) {
        return Some(target.clone());
    }
    let split = trimmed.find([' ', '\t'])?;
    let name = trimmed[..split].to_ascii_uppercase();
    let argument = trimmed[split..].trim();
    if argument.is_empty() {
        return None;
    }
    let (_, target) = aliases.iter().find(|(alias, _)| *alias == name)?;
    let target = target.as_str();
    (ARGUMENT_SELECTORS.contains(&target) || SHELL_SETTING_SELECTORS.contains(&target))
        .then(|| format!("{target} {argument}"))
}

/// Admit a command into the bounded main-thread queue (unknown refused first).
///
/// A name outside the command vocabulary is refused with a stable reason before
/// the queue is touched; a disabled CAD session and a full queue are refused
/// explicitly. The canonical selector is stored, so the queue never carries an
/// alias. See [`check_command`] for the exact gate order and the argument forms.
pub fn admit_command(state: &mut ShellState, command: &str) -> Result<(), String> {
    let queued = check_command_with_aliases(
        state.cad_mode,
        modal_gate_open(state),
        state.cad_commands.len(),
        command,
        &state.command_aliases,
    )?;
    state.cad_commands.push(queued);
    Ok(())
}

/// Queue one ordered CAD input, or refuse explicitly (not ready / full).
pub fn queue_cad_input(state: &mut ShellState, input: &ProbeInput) -> Result<(), String> {
    // Host-side second refusal while a modal popup owns input (ADR-0021 D2):
    // this does not rely on the UI's own suspend switch, which a blur can
    // release at any time.
    if modal_gate_open(state) {
        return Err(POPUP_MODAL_OPEN.into());
    }
    if !state.cad_mode {
        // Probe marker path keeps the tracker semantics.
        return Ok(());
    }
    if !state.cad_ready {
        return Err("cad_waiting".into());
    }
    if state.cad_inputs.len() >= CAD_INPUT_CAP {
        return Err("input_queue_full".into());
    }
    state.cad_inputs.push(input.clone());
    // Record the IPC receive time for the env-gated drag-latency telemetry.
    state.cad_input_recv.push((input.sequence, Instant::now()));
    if state.cad_input_recv.len() > CAD_INPUT_CAP {
        state.cad_input_recv.remove(0);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::InputKind;
    use crate::session::{CadActiveSpace, CadSelection};

    #[test]
    fn input_activity_opens_the_faster_frame_gate_only_for_live_input() {
        // Idle: no queued work and no recent input keeps the 16 ms cap.
        assert!(!input_active(false, None));
        assert_eq!(frame_interval(false), FRAME_INTERVAL);

        // Pending work is active regardless of age.
        assert!(input_active(true, None));
        assert!(input_active(
            true,
            Some(INPUT_ACTIVE_WINDOW + Duration::from_secs(1))
        ));

        // The exact window boundary is still active; one nanosecond past it is
        // idle (the rule is inclusive).
        assert!(input_active(false, Some(INPUT_ACTIVE_WINDOW)));
        assert!(!input_active(
            false,
            Some(INPUT_ACTIVE_WINDOW + Duration::from_nanos(1))
        ));

        // The active cadence is strictly faster than idle (and matches the pump).
        assert_eq!(frame_interval(true), FRAME_INTERVAL_ACTIVE);
        assert!(
            FRAME_INTERVAL_ACTIVE < FRAME_INTERVAL,
            "input must never be slower than idle"
        );
    }

    #[test]
    fn shell_input_active_reads_the_real_queues_and_receive_times() {
        let mut state = ShellState::new(true);
        let now = Instant::now();
        assert!(!state.input_active(now));

        // A queued command/input is pending regardless of receive age.
        state.cad_commands.push("OPEN".into());
        assert!(state.input_active(now));
        state.cad_commands.clear();

        // A recent admitted input keeps the gate open until the window elapses.
        state.cad_input_recv.push((1, now));
        assert!(state.input_active(now));
        let past_window = now + INPUT_ACTIVE_WINDOW + Duration::from_nanos(1);
        assert!(!state.input_active(past_window));
    }

    fn input(kind: InputKind) -> ProbeInput {
        ProbeInput {
            sequence: 1,
            kind,
            x: Some(1.0),
            y: Some(2.0),
            dx: None,
            dy: None,
            scale: None,
            width: None,
            height: None,
            dpr: None,
            button: None,
            shift: None,
            device: None,
        }
    }

    fn sample_status(error: Option<&str>) -> CadStatus {
        CadStatus {
            document_label: Some("demo".into()),
            entity_count: Some(1),
            loading: false,
            import_progress: None,
            open_progress: None,
            document_ready: true,
            open_summary: None,
            opened_source: None,
            application_domain: Some("cad2d".into()),
            visual_style: Some("SHADED".into()),
            guide_style: None,
            body_edges: None,
            body_edge_color: None,
            error: error.map(str::to_string),
            can_new: true,
            can_open: true,
            can_save: true,
            can_plot: true,
            can_fit: true,
            backend: Some("vulkan".into()),
            adapter: Some("P600".into()),
            camera: None,
            selection: CadSelection::empty(),
            constraint_glyphs: Vec::new(),
            constraint_count: 0,
            layouts: Vec::new(),
            active_space: CadActiveSpace::Model,
            drawing_bom: None,
            references: Vec::new(),
            blocks: Vec::new(),
            groups: Vec::new(),
            images: Vec::new(),
            tool: None,
            hover_preview: false,
            snap_enabled: false,
            grid_enabled: false,
            snap_grid_enabled: false,
            snap_spacing: cad_app::DEFAULT_SNAP_SPACING,
            ortho_enabled: false,
            text_screen: false,
            tray_settings: true,
            ibl_enabled: true,
            snap_kind: None,
            crosshair: false,
            cursor_world: None,
            import_count: 0,
            frame_count: 0,
            command_log: Vec::new(),
            popup: None,
            grip_drag: false,
            performance: None,
            theme: "dark".into(),
            view: None,
            units: None,
            navigation: crate::session::CadNavigation::default(),
            pending_prompt: None,
        }
    }

    #[test]
    fn unsupported_status_is_explicit_and_not_fake() {
        let status = unsupported_status(None);
        assert_eq!(status.document_label, None);
        assert_eq!(status.entity_count, None);
        assert_eq!(status.camera, None);
        assert!(!status.can_open && !status.can_fit && !status.loading);
        assert!(
            !status.can_new && !status.can_save && !status.can_plot,
            "a snapshot with no session advertises no NEW/SAVE/PLOT either"
        );
        assert_eq!(status.import_count, 0);
        assert_eq!(status.frame_count, 0);
        assert!(
            !status.snap_enabled,
            "no session means no installed switch to advertise"
        );
        assert!(
            !status.grid_enabled,
            "no session means no installed display-grid switch either"
        );
        assert!(
            !status.snap_grid_enabled,
            "no session means no installed grid-snap switch either"
        );
        assert_eq!(
            status.snap_spacing,
            cad_app::DEFAULT_SNAP_SPACING,
            "the spacing field is always a usable positive number (the documented \
             default); `snap_grid_enabled: false` says nothing is snapping"
        );
        assert!(
            !status.ortho_enabled,
            "no session means no installed ORTHO switch either"
        );
        // The selection block is present and honest: nothing can be selected
        // when no CAD session exists.
        assert_eq!(status.selection, CadSelection::empty());
        assert_eq!(status.selection.count, 0);
        assert!(status.selection.empty);
        let with_error = unsupported_status(Some("boom".into()));
        assert_eq!(with_error.error.as_deref(), Some("boom"));
    }

    #[test]
    fn command_admission_normalizes_and_is_bounded() {
        assert_eq!(canonical_command_name(" open "), Some("OPEN"));
        assert_eq!(canonical_command_name("FIT"), Some("FIT"));
        assert_eq!(canonical_command_name("line"), Some("LINE"));
        for rejected in ["", "BOGUS", "OPEN FIT", "OPENX"] {
            assert_eq!(canonical_command_name(rejected), None, "{rejected:?}");
        }

        let mut state = ShellState::new(true);
        assert!(state.cad_mode && !state.cad_ready);
        assert!(admit_command(&mut state, "BOGUS").is_err());
        assert!(admit_command(&mut state, "OPEN").is_ok());
        assert_eq!(state.cad_commands, vec!["OPEN".to_string()]);
        for _ in 1..CAD_COMMAND_CAP {
            admit_command(&mut state, "FIT").unwrap();
        }
        assert_eq!(state.cad_commands.len(), CAD_COMMAND_CAP);
        assert!(
            admit_command(&mut state, "FIT").is_err(),
            "the command queue is bounded at {CAD_COMMAND_CAP}"
        );
    }

    #[allow(deprecated)] // the frozen `cad_status` wire label
    fn about_popup() -> CadPopup {
        CadPopup {
            kind: "about".into(),
            label: "popup-1".into(),
            modal: true,
        }
    }

    #[test]
    fn modal_popup_refuses_commands_and_input_until_cleared() {
        let mut state = ShellState::new(true);
        state.cad_ready = true;
        // No popup: the normal admission path applies.
        assert!(admit_command(&mut state, "OPEN").is_ok());
        assert!(queue_cad_input(&mut state, &input(InputKind::PointerDown)).is_ok());
        assert!(!modal_gate_open(&state));

        state.popup = Some(about_popup());
        assert!(modal_gate_open(&state));
        // Every command/input is refused by the named modal reason — including
        // an unknown command, which never reaches the router behind the gate.
        assert_eq!(
            admit_command(&mut state, "BOGUS").unwrap_err(),
            POPUP_MODAL_OPEN
        );
        assert_eq!(
            admit_command(&mut state, "OPEN").unwrap_err(),
            POPUP_MODAL_OPEN
        );
        assert_eq!(
            queue_cad_input(&mut state, &input(InputKind::PointerDown)).unwrap_err(),
            POPUP_MODAL_OPEN
        );
        assert_eq!(state.cad_commands, vec!["OPEN".to_string()]);
        assert_eq!(state.cad_inputs.len(), 1);

        // Clearing the host gate (an explicit close) admits both paths again
        // without any UI-side action.
        state.popup = None;
        assert!(!modal_gate_open(&state));
        assert!(admit_command(&mut state, "FIT").is_ok());
        assert!(queue_cad_input(&mut state, &input(InputKind::PointerDown)).is_ok());
    }

    #[test]
    fn projected_popup_reports_the_real_state_and_clears_it() {
        let status = projected_popup(unsupported_status(None), None);
        assert_eq!(status.popup, None);

        let popup = about_popup();
        let status = projected_popup(unsupported_status(None), Some(&popup));
        assert_eq!(status.popup, Some(popup.clone()));

        // After a close the block is `null` again, never a stale popup.
        let status = projected_popup(status, None);
        assert_eq!(status.popup, None);
    }

    #[test]
    fn input_queue_waits_for_cad_then_bounds() {
        let mut state = ShellState::new(true);
        // Before the CAD session exists an input is refused explicitly.
        assert_eq!(
            queue_cad_input(&mut state, &input(InputKind::PointerDown)).unwrap_err(),
            "cad_waiting"
        );
        state.cad_ready = true;
        for _ in 0..CAD_INPUT_CAP {
            queue_cad_input(&mut state, &input(InputKind::PointerMove)).unwrap();
        }
        assert_eq!(state.cad_inputs.len(), CAD_INPUT_CAP);
        assert_eq!(
            queue_cad_input(&mut state, &input(InputKind::PointerMove)).unwrap_err(),
            "input_queue_full"
        );
    }

    #[test]
    fn probe_mode_reports_cad_unsupported() {
        let state = ShellState::new(false);
        assert!(!state.cad_mode);
        let status = state.cad_status.clone().expect("probe status present");
        assert!(status.error.is_some());
        assert!(!status.can_open && !status.can_fit);
        assert_eq!(status.import_count, 0);
    }

    #[test]
    fn bind_error_is_visible_and_never_marks_ready() {
        let mut state = ShellState::new(true);
        assert!(!state.cad_ready);
        note_host_error(
            &mut state,
            HostErrorKind::Bind,
            "cad bind failed: attach".into(),
        );
        // A bind failure never marks the session ready.
        assert!(!state.cad_ready);
        let projected = projected_status(
            sample_status(None),
            state.cad_host_error.as_ref().map(|e| e.text.as_str()),
        );
        assert_eq!(projected.error.as_deref(), Some("cad bind failed: attach"));
        assert!(
            projected.can_fit,
            "the session document capability is preserved"
        );
        assert!(projected.can_open);
    }

    #[test]
    fn present_failure_is_visible_without_business_error_then_clears() {
        let mut state = ShellState::new(true);
        note_host_error(
            &mut state,
            HostErrorKind::Present,
            "cad present failed: gpu".into(),
        );
        let projected = projected_status(
            sample_status(None),
            state.cad_host_error.as_ref().map(|e| e.text.as_str()),
        );
        assert_eq!(projected.error.as_deref(), Some("cad present failed: gpu"));
        clear_host_error(&mut state, HostErrorKind::Present);
        let projected = projected_status(
            sample_status(None),
            state.cad_host_error.as_ref().map(|e| e.text.as_str()),
        );
        assert_eq!(projected.error, None);
    }

    #[test]
    fn open_failure_persists_despite_present_success() {
        let mut state = ShellState::new(true);
        // While both exist they are both shown.
        note_host_error(
            &mut state,
            HostErrorKind::Present,
            "cad present failed: gpu".into(),
        );
        let projected = projected_status(
            sample_status(Some("read failed")),
            state.cad_host_error.as_ref().map(|e| e.text.as_str()),
        );
        assert_eq!(
            projected.error.as_deref(),
            Some("cad present failed: gpu; read failed")
        );
        // A successful present clears only the present error; the open failure stays.
        clear_host_error(&mut state, HostErrorKind::Present);
        let projected = projected_status(
            sample_status(Some("read failed")),
            state.cad_host_error.as_ref().map(|e| e.text.as_str()),
        );
        assert_eq!(projected.error.as_deref(), Some("read failed"));
    }

    #[test]
    fn host_error_clear_is_kind_specific() {
        let mut state = ShellState::new(true);
        note_host_error(&mut state, HostErrorKind::Bind, "cad bind failed: x".into());
        clear_host_error(&mut state, HostErrorKind::Present);
        assert!(
            state.cad_host_error.is_some(),
            "a present clear never clears a bind error"
        );
        clear_host_error(&mut state, HostErrorKind::Bind);
        assert!(state.cad_host_error.is_none());
    }

    #[test]
    fn previous_host_error_does_not_stick_once_corrected() {
        let mut state = ShellState::new(true);
        note_host_error(&mut state, HostErrorKind::Tick, "cad tick failed: y".into());
        clear_host_error(&mut state, HostErrorKind::Tick);
        let projected = projected_status(
            sample_status(None),
            state.cad_host_error.as_ref().map(|e| e.text.as_str()),
        );
        assert_eq!(projected.error, None);
    }

    #[test]
    fn bind_attempts_are_bounded_per_generation() {
        // Once a generation has failed, 100 further ticks never re-attempt it.
        let failed = Some(3u64);
        for _ in 0..100 {
            assert!(
                !bind_allowed(false, failed, 3),
                "no repeated bind in the same generation"
            );
        }
        // A new presenter generation allows exactly one fresh attempt.
        assert!(bind_allowed(false, failed, 4));
        // A generation 0 failure is also fail-stopped until the generation changes.
        assert!(!bind_allowed(false, Some(0), 0));
        assert!(bind_allowed(false, Some(0), 1));
        // Ready never attempts; no failure yet is allowed.
        assert!(!bind_allowed(true, None, 4));
        assert!(bind_allowed(false, None, 0));
    }

    #[test]
    fn bind_error_survives_a_waiting_present() {
        let mut state = ShellState::new(true);
        note_host_error(&mut state, HostErrorKind::Bind, "cad bind failed: x".into());
        // An explicit-waiting present (`Ok(None)`) clears nothing, so the bind
        // error stays visible.
        clear_host_error(&mut state, HostErrorKind::Present);
        assert!(state.cad_host_error.is_some());
        let projected = projected_status(
            sample_status(None),
            state.cad_host_error.as_ref().map(|e| e.text.as_str()),
        );
        assert_eq!(projected.error.as_deref(), Some("cad bind failed: x"));
    }
}
