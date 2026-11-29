#![allow(unused_imports, unused_macros)]
use super::*;

/// The allowlisted popup kind this phase drives.
pub(crate) const TEXT_EDIT_KIND: &str = "textEdit";
/// The replacement string admitted through the real `cad_set_selected_text`
/// queue. It contains a newline so the MTEXT/MULTILEADER `\P` mapping is
/// exercised rather than assumed.
pub(crate) const PATCH: &str = "EVIDENCE\nEDIT";
/// `PATCH` as a single summary token (the newline is written as `\n`).
pub(crate) const PATCH_LOG: &str = "EVIDENCE\\nEDIT";
/// The stored form `PATCH` must have after the edit: a literal `\P` paragraph
/// break between the two lines, never a raw newline.
pub(crate) const EXPECTED_STORED: &str = "EVIDENCE\\PEDIT";
/// The admission ack recorded when the patch was queued (accept = queued).
pub(crate) const APPLY_ACK: &str = "accepted=true_queued=1";
/// Lines the **reopened** payload must show: the stored `\P` is mapped back to a
/// newline, so `EVIDENCE\PEDIT` renders as `EVIDENCE` / `EDIT`.
pub(crate) const EXPECTED_REOPEN_LINES: usize = 2;
/// Seconds after the `about` phase's close before this phase may start. The
/// `about` phase prints its summary at `close + 4`, so this keeps the two
/// timelines from ever overlapping.
pub(crate) const MIN_START_AFTER_ABOUT_CLOSE: u64 = 6;
/// Default start second (`YACR_PROBE_POPUP_TEXTEDIT_AT`).
///
/// The draw evidence driver commits its `MLEADER` at `t≈212 s`, runs its P5f
/// `DIMBASELINE`/`DIMCONTINUE` phases to `t≈235 s` and prints its report at
/// `t=236 s`; this phase needs that selection, so its default start is after it.
/// It is a **separate** knob from the `about` hold on purpose: the modal
/// gate refuses CAD input while any popup is open, so lengthening the `about` hold
/// to reach this point would block the draw driver's own synthetic input.
pub(crate) const DEFAULT_START_SECONDS: u64 = 238;
/// Default grab hold for this phase (`YACR_PROBE_POPUP_TEXTEDIT_HOLD`).
///
/// Deliberately shorter than the `about` hold: it only has to cover one external
/// capture of the dialog, not the whole about pass.
pub(crate) const DEFAULT_HOLD_SECONDS: u64 = 20;
/// Floor for this phase's grab hold: below this an external grab is unreliable.
pub(crate) const MIN_HOLD_SECONDS: u64 = 5;
/// Default hold for the **reopen** frame
/// (`YACR_PROBE_POPUP_TEXTEDIT_REOPEN_HOLD`).
///
/// The reopened dialog shows the stored result with a focused field, so the hold
/// is deliberately long enough for several grabs a few hundred milliseconds apart
/// (the caret blinks; one frame can miss it).
pub(crate) const DEFAULT_REOPEN_HOLD_SECONDS: u64 = 20;
/// Floor for the reopen hold: below this several grabs cannot be taken.
pub(crate) const MIN_REOPEN_HOLD_SECONDS: u64 = 5;
/// Sequence of the harmless re-admission pointer payload. Distinct from the
/// `about` phase's `9_000_001` so the two can never be confused.
pub(crate) const READMIT_INPUT_SEQUENCE: u64 = 9_000_002;
/// The absolute (driver-start relative) second of every step, derived once from
/// the phase start and holds so the schedule and its startup log cannot disagree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PhaseTimes {
    pub precondition: u64,
    pub open: u64,
    pub apply: u64,
    pub verify: u64,
    pub close: u64,
    pub reopen: u64,
    pub reopen_close: u64,
    pub summary: u64,
}
impl PhaseTimes {
    /// `start` is the precondition second; every other step follows from it, the
    /// phase's grab `hold` and the reopen `reopen_hold`.
    pub(crate) fn at(start: u64, hold: u64, reopen_hold: u64) -> Self {
        Self {
            precondition: start,
            open: start + 1,
            apply: start + 1 + hold,
            verify: start + 3 + hold,
            close: start + 4 + hold,
            reopen: start + 8 + hold,
            reopen_close: start + 8 + hold + reopen_hold,
            summary: start + 11 + hold + reopen_hold,
        }
    }
}
/// The configured phase start (`YACR_PROBE_POPUP_TEXTEDIT_AT`, default
/// [`DEFAULT_START_SECONDS`]), never earlier than the `about` phase's summary.
///
/// An unparseable value is logged and replaced by the default rather than
/// silently accepted; a value that would overlap the `about` phase is raised to
/// [`MIN_START_AFTER_ABOUT_CLOSE`] and that correction is logged too.
pub(crate) fn start_seconds(about_close: u64) -> u64 {
    let floor = about_close + MIN_START_AFTER_ABOUT_CLOSE;
    let configured = match std::env::var("YACR_PROBE_POPUP_TEXTEDIT_AT") {
        Ok(raw) => match raw.trim().parse::<u64>() {
            Ok(seconds) => seconds,
            Err(_) => {
                eprintln!(
                    "[probe] popup textedit evidence: YACR_PROBE_POPUP_TEXTEDIT_AT={raw:?} is not \
                     an integer number of seconds; using {DEFAULT_START_SECONDS}"
                );
                DEFAULT_START_SECONDS
            }
        },
        Err(_) => DEFAULT_START_SECONDS,
    };
    if configured < floor {
        eprintln!(
            "[probe] popup textedit evidence: start {configured}s is below the {floor}s floor \
             (the about phase must finish first); using {floor}s"
        );
        floor
    } else {
        configured
    }
}
/// The configured grab hold for this phase (`YACR_PROBE_POPUP_TEXTEDIT_HOLD`,
/// default [`DEFAULT_HOLD_SECONDS`]), floored at [`MIN_HOLD_SECONDS`]. An
/// unparseable value is logged and replaced by the default.
pub(crate) fn hold_seconds() -> u64 {
    hold_from_env(
        "YACR_PROBE_POPUP_TEXTEDIT_HOLD",
        DEFAULT_HOLD_SECONDS,
        MIN_HOLD_SECONDS,
    )
}
/// The configured **reopen** hold (`YACR_PROBE_POPUP_TEXTEDIT_REOPEN_HOLD`,
/// default [`DEFAULT_REOPEN_HOLD_SECONDS`]), floored at
/// [`MIN_REOPEN_HOLD_SECONDS`]. An unparseable value is logged and replaced by the
/// default.
pub(crate) fn reopen_hold_seconds() -> u64 {
    hold_from_env(
        "YACR_PROBE_POPUP_TEXTEDIT_REOPEN_HOLD",
        DEFAULT_REOPEN_HOLD_SECONDS,
        MIN_REOPEN_HOLD_SECONDS,
    )
}
/// Read one hold from `name`, defaulting on absence/unparseable input and
/// flooring at `floor`. Every correction is logged, never silently applied.
pub(crate) fn hold_from_env(name: &str, default: u64, floor: u64) -> u64 {
    let configured = match std::env::var(name) {
        Ok(raw) => match raw.trim().parse::<u64>() {
            Ok(seconds) => seconds,
            Err(_) => {
                eprintln!(
                    "[probe] popup textedit evidence: {name}={raw:?} is not an integer number of \
                     seconds; using {default}"
                );
                default
            }
        },
        Err(_) => default,
    };
    if configured < floor {
        eprintln!(
            "[probe] popup textedit evidence: hold {configured}s from {name} is below the {floor}s \
             floor (the external grab needs the dialog open); using {floor}s"
        );
        floor
    } else {
        configured
    }
}
/// Schedule the text-edit phase on the shared driver thread, after the `about`
/// phase. Every step is marshalled onto the GTK main thread (the CAD session is
/// main-thread-local), exactly like the `about` phase's steps.
pub(crate) fn schedule_textedit_phase(
    app: &tauri::AppHandle,
    start: &Instant,
    times: PhaseTimes,
    hold: u64,
    reopen_hold: u64,
) {
    let evidence = Arc::new(Mutex::new(TextEditEvidence::default()));

    // ---- Precondition: the selection must be one editable multi-line text ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            start,
            times.precondition,
            "textedit popup precondition",
            move || {
                let main_app = step_app.clone();
                step_app.run_on_main_thread(move || precondition_step(&main_app, &evidence))
            },
        );
    }

    // ---- Open through the host path, log payload + status + overlay identity ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(start, times.open, "textedit popup open", move || {
            let main_app = step_app.clone();
            step_app.run_on_main_thread(move || open_step(&main_app, &evidence))
        });
    }

    // ---- Apply the replacement through the real admission queue ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(start, times.apply, "textedit popup apply", move || {
            let main_app = step_app.clone();
            step_app.run_on_main_thread(move || apply_step(&main_app, &evidence))
        });
    }

    // ---- Verify the drained edit against the real status ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(start, times.verify, "textedit popup verify", move || {
            let main_app = step_app.clone();
            step_app.run_on_main_thread(move || verify_step(&main_app, &evidence))
        });
    }

    // ---- Close through the host path ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(start, times.close, "textedit popup close", move || {
            let main_app = step_app.clone();
            step_app.run_on_main_thread(move || close_step(&main_app, &evidence))
        });
    }

    // ---- The explicit close cleared the gate ----
    for attempt in 1..=2u32 {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            start,
            times.close + u64::from(attempt),
            "textedit popup status after close",
            move || {
                let main_app = step_app.clone();
                step_app
                    .run_on_main_thread(move || status_after_step(&main_app, &evidence, attempt))
            },
        );
    }

    // ---- Re-admission: the modal gate must really be released ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            start,
            times.close + 3,
            "textedit popup re-admission",
            move || {
                let main_app = step_app.clone();
                step_app.run_on_main_thread(move || readmit_step(&main_app, &evidence))
            },
        );
    }

    // ---- Reopen: show the **stored** result in the dialog for an external grab.
    //      Runs after the gate-release proof (a new open must not race it). ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(start, times.reopen, "textedit popup reopen", move || {
            let main_app = step_app.clone();
            step_app.run_on_main_thread(move || reopen_open_step(&main_app, &evidence))
        });
    }

    // ---- Close the reopened dialog through the host path ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            start,
            times.reopen_close,
            "textedit popup reopen close",
            move || {
                let main_app = step_app.clone();
                step_app.run_on_main_thread(move || reopen_close_step(&main_app, &evidence))
            },
        );
    }

    for attempt in 1..=2u32 {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(
            start,
            times.reopen_close + u64::from(attempt),
            "textedit popup reopen status after close",
            move || {
                let main_app = step_app.clone();
                step_app.run_on_main_thread(move || {
                    reopen_status_after_step(&main_app, &evidence, attempt)
                })
            },
        );
    }

    // ---- One summary line, queued after the reopen status reads ----
    {
        let step_app = app.clone();
        let evidence = evidence.clone();
        schedule(start, times.summary, "textedit popup summary", move || {
            step_app.run_on_main_thread(move || {
                let evidence = lock_evidence(&evidence);
                eprintln!(
                    "[probe] popup textedit evidence: {}",
                    summary_line(&evidence, hold, reopen_hold)
                );
            })
        });
    }
}
/// Step 1: read the real status and decide whether this phase can run at all.
pub(crate) fn precondition_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<TextEditEvidence>>) {
    let status = crate::host::cad_status_snapshot(app.state::<ProbeShared>());
    let selection = &status.selection;
    eprintln!(
        "[probe] popup textedit evidence: precondition selection_count={} text_present={} \
         text_multiline={} text_len={} rows={} entity_count={}",
        selection.count,
        bool_token(selection.text.is_some()),
        bool_token(selection.text_multiline),
        selection.text.as_deref().map(char_count).unwrap_or(0),
        selection.rows.len(),
        optional_count(status.entity_count),
    );

    let Some(text) = selection.text.as_deref() else {
        report_skip(
            evidence,
            "no_text_selection",
            "cad_status.selection.text is null: no single editable text is selected, so the \
             text-edit popup cannot be opened (nothing is claimed)",
        );
        return;
    };
    if !selection.text_multiline {
        report_skip(
            evidence,
            "single_line_text",
            "the selected text is single-line (AcDbText): the newline patch would be refused by \
             the textedit policy, so this phase has nothing to prove (nothing is claimed)",
        );
        return;
    }

    eprintln!(
        "[probe] popup textedit evidence: selected text fingerprint={} expected_multiline=true",
        fingerprint(text)
    );
    let mut state = lock_evidence(evidence);
    state.selection_text = Some(fingerprint(text));
    state.selection_multiline = Some(true);
    state.rows_before = Some(selection.rows.len());
    state.row_keys_before = Some(row_keys(&status));
    state.entities_before = status.entity_count;
}
