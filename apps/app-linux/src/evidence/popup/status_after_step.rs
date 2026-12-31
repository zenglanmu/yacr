#![allow(unused_imports, unused_macros)]
use super::*;

/// Steps 6–7: the status block must be `null` again (one retry for projection
/// latency; no window teardown event is involved).
#[allow(deprecated)] // frozen `cad_status.popup.label` wire field
pub(crate) fn status_after_step(
    app: &tauri::AppHandle,
    evidence: &Arc<Mutex<PopupEvidence>>,
    attempt: u32,
) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("status_after");
        return;
    }
    let status = crate::host::cad_status_snapshot(app.state::<ProbeShared>());
    let text = describe_status_popup(&status);
    eprintln!(
        "[probe] popup evidence: status after close attempt={attempt} popup={text} (expected -)"
    );
    let mut state = lock_evidence(evidence);
    match status.popup {
        None => {
            state.status_after = Some(text);
            state.closed_confirmed = true;
        }
        Some(popup) => {
            if attempt >= 2 {
                state.fail(
                    "status_after",
                    &format!(
                        "cad_status.popup is still {}:{}:{} after the settle interval",
                        popup.kind, popup.label, popup.modal
                    ),
                );
            } else {
                eprintln!(
                    "[probe] popup evidence: the gate has not cleared yet; retrying after the \
                     settle interval"
                );
            }
        }
    }
}
/// Step 8: the same two admission functions must now accept, and the command
/// probe must not reach the owner tick.
pub(crate) fn readmit_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<PopupEvidence>>) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("readmission");
        return;
    }
    if !lock_evidence(evidence).closed_confirmed {
        lock_evidence(evidence).fail(
            "readmission",
            "re-admission was attempted before cad_status.popup was confirmed null",
        );
        return;
    }
    let shared = app.state::<ProbeShared>().0.clone();
    let input = probe_pointer_move(PROBE_INPUT_SEQUENCE);

    let input_result = {
        let mut state = lock_shared(&shared);
        queue_cad_input(&mut state.shell, &input)
    };
    match input_result {
        Ok(()) => {
            eprintln!("[probe] popup evidence: re-admission input accepted=true reason=none");
            lock_evidence(evidence).input_admitted = Some(true);
        }
        Err(reason) => {
            eprintln!("[probe] popup evidence: re-admission input refused reason={reason}");
            let mut state = lock_evidence(evidence);
            state.input_admitted = Some(false);
            state.fail(
                "readmit_input",
                &format!("refused with {reason:?} after the popup closed"),
            );
        }
    }

    let (command_result, dequeued) = {
        let mut state = lock_shared(&shared);
        let result = admit_command(&mut state.shell, PROBE_COMMAND);
        // The probe proves admission; it must not execute a command. This runs on
        // the main thread while the lock is held, so the owner tick cannot drain
        // the queue in between.
        let dequeued = if result.is_ok() {
            state
                .shell
                .cad_commands
                .pop()
                .is_some_and(|name| name == PROBE_COMMAND)
        } else {
            false
        };
        (result, dequeued)
    };
    match command_result {
        Ok(()) if dequeued => {
            eprintln!(
                "[probe] popup evidence: re-admission command accepted=true name={PROBE_COMMAND} \
                 (removed from the queue before the owner tick)"
            );
            let mut state = lock_evidence(evidence);
            state.command_admitted = Some(true);
            state.command_dequeued = Some(true);
        }
        Ok(()) => {
            let mut state = lock_evidence(evidence);
            state.command_admitted = Some(true);
            state.command_dequeued = Some(false);
            state.fail(
                "readmit_command",
                "admitted command was not the queue tail; not removed",
            );
        }
        Err(reason) => {
            eprintln!("[probe] popup evidence: re-admission command refused reason={reason}");
            let mut state = lock_evidence(evidence);
            state.command_admitted = Some(false);
            state.fail(
                "readmit_command",
                &format!("refused with {reason:?} after the popup closed"),
            );
        }
    }
}
/// The harmless pointer payload used for both input admissions.
///
/// `pub(super)`: the text-edit phase in [`super::super::popup_textedit`] reuses the same
/// payload with its own sequence, so the two admissions can never be confused.
pub(crate) fn probe_pointer_move(sequence: u64) -> ProbeInput {
    ProbeInput {
        sequence,
        kind: InputKind::PointerMove,
        x: Some(PROBE_SURFACE_WIDTH / 2.0),
        y: Some(PROBE_SURFACE_HEIGHT / 2.0),
        dx: None,
        dy: None,
        scale: None,
        width: Some(PROBE_SURFACE_WIDTH),
        height: Some(PROBE_SURFACE_HEIGHT),
        dpr: None,
        button: None,
        shift: None,
        control: None,
        device: None,
        phase: None,
    }
}
/// Log the popup's overlay identity and return `(kind label, xid)`.
///
/// Since WP3 the popup is an **in-DOM overlay** in the app window, so there is no
/// separate top-level native handle: the line is
/// `[probe] popup evidence: <scope> handle=dom_overlay xid=- (in-DOM overlay: no
/// native window)`, and `xid` is always `None`. A whole-window capture contains
/// the overlay; an X11 grab of a popup window is no longer possible (and is no
/// longer claimed).
///
/// `pub(super)`: the text-edit phase in [`super::super::popup_textedit`] and the dialog
/// driver reuse the same line.
pub(crate) fn log_popup_overlay_handle(scope: &str) -> (&'static str, Option<String>) {
    eprintln!(
        "[probe] popup evidence: {scope} handle=dom_overlay xid=- \
         (in-DOM overlay: no native window)"
    );
    ("dom_overlay", None)
}
/// `cad_status.popup` as `kind:label:modal`, or `-` when it is `null`.
pub(crate) fn describe_status_popup(status: &CadStatus) -> String {
    status
        .popup
        .as_ref()
        .map(describe_popup)
        .unwrap_or_else(|| "-".to_string())
}
#[allow(deprecated)] // frozen `cad_status.popup.label` wire field
pub(crate) fn describe_popup(popup: &CadPopup) -> String {
    format!("{}:{}:{}", popup.kind, popup.label, popup.modal)
}
/// The driver's accumulated reads; all values are real host/`cad_status` reads.
#[derive(Default)]
pub(crate) struct PopupEvidence {
    pub(crate) status_before: Option<String>,
    pub(crate) open_ack: Option<String>,
    pub(crate) status_open: Option<String>,
    pub(crate) input_refused: Option<String>,
    pub(crate) command_refused: Option<String>,
    pub(crate) close_ack: Option<String>,
    pub(crate) status_after: Option<String>,
    pub(crate) input_admitted: Option<bool>,
    pub(crate) command_admitted: Option<bool>,
    pub(crate) command_dequeued: Option<bool>,
    pub(crate) xid: Option<String>,
    pub(crate) handle: Option<&'static str>,
    pub(crate) closed_confirmed: bool,
    pub(crate) failed: Vec<String>,
    pub(crate) aborted: Option<String>,
}
impl PopupEvidence {
    pub(crate) fn is_aborted(&self) -> bool {
        self.aborted.is_some()
    }

    /// Log a failed step at once and remember it; the first failure is the abort
    /// point every later step checks.
    pub(crate) fn fail(&mut self, step: &str, detail: &str) {
        eprintln!("[probe] popup evidence: {step} FAILED: {detail}");
        self.failed.push(format!("{step}={}", flat(detail)));
        if self.aborted.is_none() {
            self.aborted = Some(step.to_string());
        }
    }

    /// A later step that did not run because an earlier one failed.
    pub(crate) fn skip(&mut self, step: &str) {
        let at = self.aborted.clone().unwrap_or_else(|| "-".to_string());
        eprintln!("[probe] popup evidence: {step} skipped (aborted at {at})");
    }
}
/// Build the single summary line from the recorded reads.
///
/// `-` means "absent / never read"; `popup_pass` is derived from the reads and is
/// `0` whenever any step is missing, wrong, or an earlier step failed.
pub(crate) fn summary_line(evidence: &PopupEvidence, hold: u64) -> String {
    let text = |value: &Option<String>| {
        value
            .as_deref()
            .map(flat)
            .unwrap_or_else(|| "-".to_string())
    };
    let flag = |value: Option<bool>| match value {
        Some(true) => "1",
        Some(false) => "0",
        None => "-",
    };

    let opened = u8::from(
        evidence.open_ack.is_some()
            && evidence
                .status_open
                .as_deref()
                .is_some_and(|value| value != "-"),
    );
    let closed =
        u8::from(evidence.close_ack.is_some() && evidence.status_after.as_deref() == Some("-"));
    let pass = u8::from(
        evidence.aborted.is_none()
            && opened == 1
            && closed == 1
            && evidence.status_before.as_deref() == Some("-")
            && evidence.input_refused.as_deref() == Some(POPUP_MODAL_OPEN)
            && evidence.command_refused.as_deref() == Some(POPUP_MODAL_OPEN)
            && evidence.input_admitted == Some(true)
            && evidence.command_admitted == Some(true)
            && evidence.handle.is_some(),
    );
    let failed = if evidence.failed.is_empty() {
        "-".to_string()
    } else {
        evidence.failed.join(",")
    };
    let aborted = evidence
        .aborted
        .as_deref()
        .map(flat)
        .unwrap_or_else(|| "-".to_string());

    format!(
        "popup_synthetic=1 popup_opened={opened} popup_status_before={} \
         popup_status_open={} popup_input_refused={} popup_command_refused={} \
         popup_closed={closed} popup_status_after={} popup_input_admitted={} \
         popup_command_admitted={} popup_xid={} popup_pass={pass} popup_hold_s={hold} \
         popup_open_ack={} popup_close_ack={} popup_native_handle={} \
         popup_command_dequeued={} popup_trigger=probe_driver_not_a_real_click \
         popup_gate_channel=queue_cad_input_and_admit_command_the_ipc_admission_functions \
         popup_command_probe=admit_command_then_dequeue_before_the_owner_tick \
         popup_step_failed={failed} popup_aborted_at={aborted}",
        text(&evidence.status_before),
        text(&evidence.status_open),
        text(&evidence.input_refused),
        text(&evidence.command_refused),
        text(&evidence.status_after),
        flag(evidence.input_admitted),
        flag(evidence.command_admitted),
        text(&evidence.xid),
        text(&evidence.open_ack),
        text(&evidence.close_ack),
        evidence.handle.unwrap_or("-"),
        flag(evidence.command_dequeued),
    )
}
/// Collapse whitespace so the summary stays one whitespace-free field list.
pub(crate) fn flat(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join("_")
}
pub(crate) fn lock_evidence(evidence: &Arc<Mutex<PopupEvidence>>) -> MutexGuard<'_, PopupEvidence> {
    evidence
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
pub(crate) fn lock_shared(shared: &Arc<Mutex<Shared>>) -> MutexGuard<'_, Shared> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
