#![allow(unused_imports, unused_macros)]
use super::*;

/// Default hold (seconds) between open and close. The hold exists so an
/// **external** X11 grab can capture the popup while it is open; it is not an
/// internal sleep and must not be shortened.
pub(crate) const DEFAULT_HOLD_SECONDS: u64 = 30;
/// Floor for `YACR_PROBE_POPUP_HOLD`. The gate proof runs at `t=4`, so a hold
/// below this would close the popup before/while the gate is exercised.
pub(crate) const MIN_HOLD_SECONDS: u64 = 5;
/// Driver-start second at which the popup is opened.
pub(crate) const OPEN_AT: u64 = 3;
/// Driver-start second at which the gate is exercised (inside the hold).
pub(crate) const GATE_AT: u64 = 4;
/// The allowlisted popup kind (the only one the host builds).
pub(crate) const POPUP_KIND: &str = "about";
/// Harmless command name for the command-admission probe.
///
/// It is a real vocabulary entry, so an accepted admission is a genuine
/// admission, while its only effect (a view fit) changes no document entity. The
/// re-admission step removes the admitted name from the queue again **before the
/// owner tick can drain it**, so the probe never executes a command; the summary
/// states that explicitly.
pub(crate) const PROBE_COMMAND: &str = "FIT";
/// Sequence number of the harmless pointer-move payload. It never reaches the
/// input tracker (only `queue_cad_input` is exercised), so it cannot collide with
/// the frontend's own sequence stream.
pub(crate) const PROBE_INPUT_SEQUENCE: u64 = 9_000_001;
/// Nominal CAD surface size the harmless pointer payload is expressed against.
pub(crate) const PROBE_SURFACE_WIDTH: f32 = 926.0;
pub(crate) const PROBE_SURFACE_HEIGHT: f32 = 341.0;
/// Whether the **popup evidence** driver is enabled
/// (`YACR_PROBE_POPUP_EVIDENCE`).
///
/// Evidence-only, default OFF, independent of every other probe driver.
pub fn popup_evidence_enabled() -> bool {
    matches!(
        std::env::var("YACR_PROBE_POPUP_EVIDENCE").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}
/// The configured hold in seconds (`YACR_PROBE_POPUP_HOLD`, default 30),
/// floored at [`MIN_HOLD_SECONDS`]. An unparseable value is logged and replaced
/// by the default rather than silently accepted.
pub(crate) fn hold_seconds() -> u64 {
    let configured = match std::env::var("YACR_PROBE_POPUP_HOLD") {
        Ok(raw) => match raw.trim().parse::<u64>() {
            Ok(seconds) => seconds,
            Err(_) => {
                eprintln!(
                    "[probe] popup evidence: YACR_PROBE_POPUP_HOLD={raw:?} is not an integer \
                     number of seconds; using {DEFAULT_HOLD_SECONDS}"
                );
                DEFAULT_HOLD_SECONDS
            }
        },
        Err(_) => DEFAULT_HOLD_SECONDS,
    };
    if configured < MIN_HOLD_SECONDS {
        eprintln!(
            "[probe] popup evidence: hold {configured}s is below the {MIN_HOLD_SECONDS}s floor \
             (the external grab and the gate proof need the popup open); using {MIN_HOLD_SECONDS}s"
        );
        MIN_HOLD_SECONDS
    } else {
        configured
    }
}
/// Schedule the modal-popup evidence driver if enabled. Never panics on spawn
/// failure (a failed spawn is logged; the run continues unchanged).
///
/// The thread only calls the host's popup open/close accessors, the shell
/// admission helpers the IPC commands use, and the real `cad_status` command. No
/// popup behaviour, session logic or GPU state is changed.
pub fn maybe_spawn_popup_evidence(app: &tauri::AppHandle) {
    if !popup_evidence_enabled() {
        return;
    }
    let hold = hold_seconds();
    let textedit_start = super::super::popup_textedit::start_seconds(OPEN_AT + hold);
    let textedit_hold = super::super::popup_textedit::hold_seconds();
    let textedit_reopen_hold = super::super::popup_textedit::reopen_hold_seconds();
    let textedit = super::super::popup_textedit::PhaseTimes::at(
        textedit_start,
        textedit_hold,
        textedit_reopen_hold,
    );
    eprintln!(
        "[probe] popup evidence: enabled (YACR_PROBE_POPUP_EVIDENCE); open kind={POPUP_KIND} at \
         t={OPEN_AT}s, gate proof at t={GATE_AT}s, close at t={}s, re-admission at t={}s; \
         popup trigger is the probe driver, NOT a real click",
        OPEN_AT + hold,
        OPEN_AT + hold + 3
    );
    eprintln!(
        "[probe] popup textedit evidence: scheduled (same YACR_PROBE_POPUP_EVIDENCE) after the \
         about phase: precondition t={}s, open t={}s, apply t={}s, verify t={}s, close t={}s, \
         reopen t={}s, reopen close t={}s, summary t={}s; holds={}s \
         (YACR_PROBE_POPUP_TEXTEDIT_HOLD) and {}s (YACR_PROBE_POPUP_TEXTEDIT_REOPEN_HOLD); it \
         needs the selection left by the earlier draw phases (MLEADER at t≈212s) and skips, never \
         passes, without one; a combined draw run must set \
         YACR_PROBE_POPUP_TEXTEDIT_AT=212 (P5f replaces the selection after t≈213s)",
        textedit.precondition,
        textedit.open,
        textedit.apply,
        textedit.verify,
        textedit.close,
        textedit.reopen,
        textedit.reopen_close,
        textedit.summary,
        textedit_hold,
        textedit_reopen_hold,
    );
    let app = app.clone();
    if let Err(error) = std::thread::Builder::new()
        .name("probe-popup-evidence".into())
        .spawn(move || run_popup_evidence(app, hold))
    {
        eprintln!("[probe] popup evidence: failed to spawn: {error}");
    }
}
/// Run the bounded popup timeline relative to driver start.
pub(crate) fn run_popup_evidence(app: tauri::AppHandle, hold: u64) {
    let start = Instant::now();
    let evidence = Arc::new(Mutex::new(PopupEvidence::default()));
    let close_at = OPEN_AT + hold;

    // ---- Open, read the status block, log the overlay identity ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            &start,
            OPEN_AT,
            "popup open + status + overlay identity",
            move || {
                let main_app = step_app.clone();
                step_app.run_on_main_thread(move || open_step(&main_app, &evidence))
            },
        );
    }

    // ---- Gate proof while the popup is open ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            &start,
            GATE_AT,
            "popup modal gate (input + command refused)",
            move || {
                let main_app = step_app.clone();
                step_app.run_on_main_thread(move || gate_step(&main_app, &evidence))
            },
        );
    }

    // ---- Close (the same host path cad_close_popup uses) ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(&start, close_at, "popup close", move || {
            let main_app = step_app.clone();
            step_app.run_on_main_thread(move || close_step(&main_app, &evidence))
        });
    }

    // ---- The explicit close cleared the gate: poll the real status ----
    for attempt in 1..=2u32 {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            &start,
            close_at + u64::from(attempt),
            "popup status after close",
            move || {
                let main_app = step_app.clone();
                step_app
                    .run_on_main_thread(move || status_after_step(&main_app, &evidence, attempt))
            },
        );
    }

    // ---- Re-admission: the gate must really be released ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            &start,
            close_at + 3,
            "popup re-admission (input + command accepted)",
            move || {
                let main_app = step_app.clone();
                step_app.run_on_main_thread(move || readmit_step(&main_app, &evidence))
            },
        );
    }

    // ---- One summary line (main-thread queued, so it cannot print before the
    //      re-admission step that was queued ahead of it) ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(&start, close_at + 4, "popup summary", move || {
            step_app.run_on_main_thread(move || {
                let evidence = lock_evidence(&evidence);
                eprintln!("[probe] popup evidence: {}", summary_line(&evidence, hold));
            })
        });
    }

    // ---- Phase 2: the text-edit popup (`textEdit`), after the `about` phase.
    //      Same env gate, but its own start second and grab hold: the modal gate
    //      refuses CAD input while a popup is open, so stretching the `about`
    //      hold to reach the draw driver's selection would block that driver. ----
    let textedit_start = super::super::popup_textedit::start_seconds(close_at);
    let textedit_hold = super::super::popup_textedit::hold_seconds();
    let textedit_reopen_hold = super::super::popup_textedit::reopen_hold_seconds();
    let textedit = super::super::popup_textedit::PhaseTimes::at(
        textedit_start,
        textedit_hold,
        textedit_reopen_hold,
    );
    super::super::popup_textedit::schedule_textedit_phase(
        &app,
        &start,
        textedit,
        textedit_hold,
        textedit_reopen_hold,
    );
}
/// Step 1–3: status before, open through the host path, status while open, and
/// the popup's in-DOM overlay identity.
pub(crate) fn open_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<PopupEvidence>>) {
    let before = crate::host::cad_status_snapshot(app.state::<ProbeShared>());
    let before_text = describe_status_popup(&before);
    eprintln!("[probe] popup evidence: status before popup={before_text} (expected -)");

    if before.popup.is_some() {
        lock_evidence(evidence).fail("status_before", "popup block was not null before open");
        return;
    }
    lock_evidence(evidence).status_before = Some(before_text);

    let ack = match crate::host::open_popup_for_probe(app, POPUP_KIND) {
        Ok(ack) => ack,
        Err(error) => {
            lock_evidence(evidence).fail("open", &error);
            return;
        }
    };
    eprintln!(
        "[probe] popup evidence: open ack accepted={} kind={} label={} existing={}",
        ack.accepted, ack.kind, ack.popup_label, ack.existing
    );
    lock_evidence(evidence).open_ack = Some(format!(
        "accepted={}_existing={}",
        ack.accepted, ack.existing
    ));

    let during = crate::host::cad_status_snapshot(app.state::<ProbeShared>());
    let during_text = describe_status_popup(&during);
    let expected = format!("{}:{}:true", ack.kind, ack.popup_label);
    eprintln!("[probe] popup evidence: status open popup={during_text} (expected {expected})");
    {
        let mut state = lock_evidence(evidence);
        state.status_open = Some(during_text.clone());
        if during.popup.is_none() {
            state.fail(
                "status_open",
                "cad_status.popup is null while the popup overlay is open",
            );
            return;
        }
        if during_text != expected {
            state.fail(
                "status_open",
                &format!("expected {expected}, got {during_text}"),
            );
            return;
        }
    }

    let (handle, xid) = log_popup_overlay_handle("popup");
    {
        let mut state = lock_evidence(evidence);
        state.handle = Some(handle);
        state.xid = xid;
    }
}
/// Step 4: both admission functions must refuse with `popup.modal_open`.
pub(crate) fn gate_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<PopupEvidence>>) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("gate");
        return;
    }
    let shared = app.state::<ProbeShared>().0.clone();
    let input = probe_pointer_move(PROBE_INPUT_SEQUENCE);

    let (input_result, inputs_before, inputs_after) = {
        let mut state = lock_shared(&shared);
        let before = state.shell.cad_inputs.len();
        let result = queue_cad_input(&mut state.shell, &input);
        let after = state.shell.cad_inputs.len();
        (result, before, after)
    };
    eprintln!(
        "[probe] popup evidence: gate input probe kind={} sequence={PROBE_INPUT_SEQUENCE} \
         queue={inputs_before}->{inputs_after}",
        input.kind.as_str()
    );
    match input_result {
        Err(reason) if reason == POPUP_MODAL_OPEN => {
            eprintln!(
                "[probe] popup evidence: gate input refused reason={POPUP_MODAL_OPEN} \
                 (nothing queued)"
            );
            lock_evidence(evidence).input_refused = Some(reason);
        }
        Err(other) => lock_evidence(evidence).fail(
            "gate_input",
            &format!("refused with {other:?}, expected {POPUP_MODAL_OPEN}"),
        ),
        Ok(()) => lock_evidence(evidence).fail(
            "gate_input",
            "the input was admitted while the modal popup was open",
        ),
    }
    if inputs_after != inputs_before {
        lock_evidence(evidence).fail(
            "gate_input",
            "the refused input still grew the CAD input queue",
        );
    }

    let (command_result, commands_before, commands_after) = {
        let mut state = lock_shared(&shared);
        let before = state.shell.cad_commands.len();
        let result = admit_command(&mut state.shell, PROBE_COMMAND);
        let after = state.shell.cad_commands.len();
        (result, before, after)
    };
    eprintln!(
        "[probe] popup evidence: gate command probe name={PROBE_COMMAND} \
         queue={commands_before}->{commands_after}"
    );
    match command_result {
        Err(reason) if reason == POPUP_MODAL_OPEN => {
            eprintln!(
                "[probe] popup evidence: gate command refused reason={POPUP_MODAL_OPEN} \
                 (nothing queued)"
            );
            lock_evidence(evidence).command_refused = Some(reason);
        }
        Err(other) => lock_evidence(evidence).fail(
            "gate_command",
            &format!("refused with {other:?}, expected {POPUP_MODAL_OPEN}"),
        ),
        Ok(()) => lock_evidence(evidence).fail(
            "gate_command",
            "the command was admitted while the modal popup was open",
        ),
    }
    if commands_after != commands_before {
        lock_evidence(evidence).fail(
            "gate_command",
            "the refused command still grew the CAD command queue",
        );
    }
}
/// Step 6: close through the host path `cad_close_popup` uses.
pub(crate) fn close_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<PopupEvidence>>) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("close");
        return;
    }
    match crate::host::close_popup_for_probe(app) {
        Ok(()) => {
            eprintln!(
                "[probe] popup evidence: close ack accepted=true (an explicit close clears the \
                 modal gate directly; no window Destroyed event is involved)"
            );
            lock_evidence(evidence).close_ack = Some("accepted=true".into());
        }
        Err(error) => lock_evidence(evidence).fail("close", &error),
    }
}
