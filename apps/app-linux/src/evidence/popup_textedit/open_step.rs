#![allow(unused_imports, unused_macros)]
use super::*;

/// Step 2: open `textEdit` through the same host path `cad_open_popup` uses.
pub(crate) fn open_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<TextEditEvidence>>) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("open");
        return;
    }

    // The host-derived payload, read through the same derivation the open path
    // calls (ADR-0021 D4: the caller never supplies content).
    let payload = match text_edit_payload_for_probe() {
        Ok(payload) => payload,
        Err(error) => {
            lock_evidence(evidence).fail("payload", &error);
            return;
        }
    };
    let payload_len = payload.text.chars().count();
    let payload_fingerprint = fingerprint(&payload.text);
    eprintln!(
        "[probe] popup textedit evidence: payload len={payload_len} multiline={} \
         fingerprint={payload_fingerprint} source=host_derivation_before_open",
        payload.multiline
    );
    {
        let mut state = lock_evidence(evidence);
        state.payload_len = Some(payload_len);
        state.payload_multiline = Some(payload.multiline);
        state.payload_fingerprint = Some(payload_fingerprint);
    }
    if payload_len == 0 {
        lock_evidence(evidence).fail("payload", "the host-derived payload text is empty");
        return;
    }
    if !payload.multiline {
        // The precondition already required multiline, so a disagreement here is
        // a real inconsistency worth naming rather than silently continuing.
        lock_evidence(evidence).fail(
            "payload",
            "the host-derived payload reports multiline=false after a multiline selection",
        );
        return;
    }

    let ack = match crate::host::open_popup_for_probe(app, TEXT_EDIT_KIND) {
        Ok(ack) => ack,
        Err(error) => {
            lock_evidence(evidence).fail("open", &error);
            return;
        }
    };
    eprintln!(
        "[probe] popup textedit evidence: open ack accepted={} kind={} label={} existing={}",
        ack.accepted, ack.kind, ack.popup_label, ack.existing
    );
    lock_evidence(evidence).open_ack = Some(format!(
        "accepted={}_existing={}",
        ack.accepted, ack.existing
    ));
    match ack.payload.as_ref() {
        Some(cad_ui_core::popup::PopupPayload::TextEdit { text, multiline })
            if *text == payload.text && *multiline == payload.multiline => {}
        other => {
            lock_evidence(evidence).fail(
                "open_payload_ack",
                &format!("the ack payload does not match the host derivation: {other:?}"),
            );
            return;
        }
    }
    eprintln!(
        "[probe] popup textedit evidence: ack payload matches host derivation \
         len={payload_len} multiline={}",
        payload.multiline
    );

    let during = crate::host::cad_status_snapshot(app.state::<ProbeShared>());
    let during_text = describe_status_popup(&during);
    let expected = format!("{}:{}:true", ack.kind, ack.popup_label);
    eprintln!(
        "[probe] popup textedit evidence: status open popup={during_text} (expected {expected})"
    );
    {
        let mut state = lock_evidence(evidence);
        state.status_open = Some(during_text.clone());
        if during.popup.is_none() {
            state.fail(
                "status_open",
                "cad_status.popup is null while the text-edit overlay is open",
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

    let (handle, xid) = log_popup_overlay_handle("textedit popup");
    {
        let mut state = lock_evidence(evidence);
        state.handle = Some(handle);
        state.xid = xid;
    }
    eprintln!(
        "[probe] popup textedit evidence: overlay displayed in the single UI tree; a whole-window \
         capture contains the dialog"
    );
}
/// Step 3: admit the replacement through the **same** admission
/// `cad_set_selected_text` uses (a real queue entry; the owner tick drains it).
pub(crate) fn apply_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<TextEditEvidence>>) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("apply");
        return;
    }
    let shared = app.state::<ProbeShared>().0.clone();
    let (result, queued_before, queued_after) = {
        let mut state = lock_shared(&shared);
        let cad_mode = state.shell.cad_mode;
        let before = state.cad_selected_texts.len();
        let result =
            admit_selected_text(&mut state.cad_selected_texts, cad_mode, PATCH.to_string());
        (result, before, state.cad_selected_texts.len())
    };
    eprintln!(
        "[probe] popup textedit evidence: apply patch={PATCH_LOG} \
         queue={queued_before}->{queued_after} expected_stored={EXPECTED_STORED}"
    );
    match result {
        Ok(()) if queued_after == queued_before + 1 => {
            eprintln!(
                "[probe] popup textedit evidence: apply admitted (queued; the owner tick drains it \
                 into CadSession::set_selected_text)"
            );
            lock_evidence(evidence).apply_ack = Some(APPLY_ACK.to_string());
        }
        Ok(()) => lock_evidence(evidence).fail(
            "apply",
            "the admission reported success but the selected-text queue did not grow",
        ),
        Err(reason) => lock_evidence(evidence).fail("apply", &reason),
    }
}
/// Step 4: read the real status after the owner-tick drain and check it.
pub(crate) fn verify_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<TextEditEvidence>>) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("verify");
        return;
    }
    let status = crate::host::cad_status_snapshot(app.state::<ProbeShared>());
    let selection = &status.selection;
    let text = selection.text.clone();
    let tool = status.tool.as_ref().map(|tool| tool.key.clone());
    let tool_token = tool.clone().unwrap_or_else(|| "-".to_string());
    let error_token = status
        .error
        .as_deref()
        .map(flat)
        .unwrap_or_else(|| "-".to_string());
    eprintln!(
        "[probe] popup textedit evidence: after drain text={} expected={EXPECTED_STORED} \
         text_multiline={} entity_count={} rows={} row_keys={} tool={tool_token} error={error_token}",
        text.as_deref().map(short_flat).unwrap_or_else(|| "-".to_string()),
        bool_token(selection.text_multiline),
        optional_count(status.entity_count),
        selection.rows.len(),
        row_keys(&status),
    );

    let mut state = lock_evidence(evidence);
    state.text_after = Some(
        text.as_deref()
            .map(short_flat)
            .unwrap_or_else(|| "-".to_string()),
    );
    state.multiline_after = Some(selection.text_multiline);
    state.entities_after = status.entity_count;
    state.rows_after = Some(selection.rows.len());
    state.row_keys_after = Some(row_keys(&status));
    state.tool_after = Some(tool_token);
    state.error_after = Some(error_token);

    let text_ok = text.as_deref() == Some(EXPECTED_STORED);
    state.text_ok = Some(text_ok);
    if !text_ok {
        state.fail(
            "verify_text",
            &format!(
                "selection.text is {:?}, expected {EXPECTED_STORED:?} (the stored \\P form, not a \
                 raw newline)",
                text.as_deref()
            ),
        );
    }
    if !selection.text_multiline {
        state.fail(
            "verify_multiline",
            "selection.text_multiline is false after a multiline edit",
        );
    }
    match (state.entities_before, status.entity_count) {
        (Some(before), Some(after)) if before == after => {}
        (Some(before), Some(after)) => state.fail(
            "verify_entities",
            &format!("entityCount changed {before}->{after}; a text edit must not add/remove"),
        ),
        _ => state.fail(
            "verify_entities",
            "entityCount was not readable before and after the edit",
        ),
    }
    if tool.is_some() {
        state.fail(
            "verify_tool",
            "a tool is still active after the text edit (expected none)",
        );
    }
    if status.error.is_some() {
        state.fail(
            "verify_error",
            "cad_status.error is not null after the text edit",
        );
    }
}
/// Step 5: close through the host path `cad_close_popup` uses.
pub(crate) fn close_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<TextEditEvidence>>) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("close");
        return;
    }
    match crate::host::close_popup_for_probe(app) {
        Ok(()) => {
            eprintln!(
                "[probe] popup textedit evidence: close ack accepted=true (an explicit close clears \
                 the modal gate directly; no window Destroyed event is involved)"
            );
            lock_evidence(evidence).close_ack = Some("accepted=true".into());
        }
        Err(error) => lock_evidence(evidence).fail("close", &error),
    }
}
/// Steps 6–7: `cad_status.popup` must be `null` again (one retry).
#[allow(deprecated)] // frozen `cad_status.popup.label` wire field
pub(crate) fn status_after_step(
    app: &tauri::AppHandle,
    evidence: &Arc<Mutex<TextEditEvidence>>,
    attempt: u32,
) {
    if lock_evidence(evidence).is_aborted() {
        lock_evidence(evidence).skip("status_after");
        return;
    }
    let status = crate::host::cad_status_snapshot(app.state::<ProbeShared>());
    let text = describe_status_popup(&status);
    eprintln!(
        "[probe] popup textedit evidence: status after close attempt={attempt} popup={text} \
         (expected -)"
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
                    "[probe] popup textedit evidence: the gate has not cleared yet; retrying \
                     after the settle interval"
                );
            }
        }
    }
}
/// Step 8: a harmless input must be admitted again, and is removed again before
/// the owner tick can drain it (the probe proves admission, not execution).
pub(crate) fn readmit_step(app: &tauri::AppHandle, evidence: &Arc<Mutex<TextEditEvidence>>) {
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
    let input = probe_pointer_move(READMIT_INPUT_SEQUENCE);
    let (result, dequeued) = {
        let mut state = lock_shared(&shared);
        let result = queue_cad_input(&mut state.shell, &input);
        // Runs on the main thread while the lock is held, so the owner tick
        // cannot drain it in between.
        let dequeued = if result.is_ok() {
            state
                .shell
                .cad_inputs
                .pop()
                .is_some_and(|queued| queued.sequence == READMIT_INPUT_SEQUENCE)
        } else {
            false
        };
        (result, dequeued)
    };
    match result {
        Ok(()) if dequeued => {
            eprintln!(
                "[probe] popup textedit evidence: re-admission input accepted=true kind={} \
                 sequence={READMIT_INPUT_SEQUENCE} (removed from the queue before the owner tick)",
                input.kind.as_str()
            );
            lock_evidence(evidence).gate_released = Some(true);
        }
        Ok(()) => {
            eprintln!(
                "[probe] popup textedit evidence: re-admission input accepted=true \
                 dequeue=false (the queue tail was not the probe payload)"
            );
            lock_evidence(evidence).gate_released = Some(true);
        }
        Err(reason) => {
            eprintln!(
                "[probe] popup textedit evidence: re-admission input refused reason={reason}"
            );
            lock_evidence(evidence).gate_released = Some(false);
            lock_evidence(evidence).fail(
                "readmit_input",
                &format!("refused with {reason:?} after the popup closed"),
            );
        }
    }
}
/// Record and log the precondition skip. The summary then reports
/// `popup_textedit_skipped=<reason>` and `popup_textedit_pass=0`; no later step
/// runs and nothing is claimed.
pub(crate) fn report_skip(evidence: &Arc<Mutex<TextEditEvidence>>, reason: &str, detail: &str) {
    eprintln!(
        "[probe] popup textedit evidence: popup_textedit_skipped={reason} at precondition: {detail}"
    );
    lock_evidence(evidence).skipped = Some(reason.to_string());
}
pub(crate) fn lock_shared(shared: &Arc<Mutex<Shared>>) -> MutexGuard<'_, Shared> {
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
