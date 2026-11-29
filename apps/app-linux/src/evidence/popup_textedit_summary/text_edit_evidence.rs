#![allow(unused_imports, unused_macros)]
use super::*;

/// The driver's accumulated reads; all values are real host/`cad_status` reads.
#[derive(Default)]
pub(crate) struct TextEditEvidence {
    pub(crate) skipped: Option<String>,
    pub(crate) selection_text: Option<String>,
    pub(crate) selection_multiline: Option<bool>,
    pub(crate) rows_before: Option<usize>,
    pub(crate) row_keys_before: Option<String>,
    pub(crate) entities_before: Option<u64>,
    pub(crate) payload_len: Option<usize>,
    pub(crate) payload_multiline: Option<bool>,
    pub(crate) payload_fingerprint: Option<String>,
    pub(crate) open_ack: Option<String>,
    pub(crate) status_open: Option<String>,
    pub(crate) xid: Option<String>,
    pub(crate) handle: Option<&'static str>,
    pub(crate) apply_ack: Option<String>,
    pub(crate) text_after: Option<String>,
    pub(crate) text_ok: Option<bool>,
    pub(crate) multiline_after: Option<bool>,
    pub(crate) entities_after: Option<u64>,
    pub(crate) rows_after: Option<usize>,
    pub(crate) row_keys_after: Option<String>,
    pub(crate) tool_after: Option<String>,
    pub(crate) error_after: Option<String>,
    pub(crate) close_ack: Option<String>,
    pub(crate) status_after: Option<String>,
    pub(crate) closed_confirmed: bool,
    pub(crate) gate_released: Option<bool>,
    pub(crate) reopen_ack: Option<String>,
    pub(crate) reopen_status_open: Option<String>,
    pub(crate) reopen_payload_len: Option<usize>,
    pub(crate) reopen_has_newline: Option<bool>,
    pub(crate) reopen_lines: Option<usize>,
    pub(crate) reopen_xid: Option<String>,
    pub(crate) reopen_handle: Option<&'static str>,
    pub(crate) reopen_close_ack: Option<String>,
    pub(crate) reopen_status_after: Option<String>,
    pub(crate) reopen_closed_confirmed: bool,
    pub(super) failed: Vec<String>,
    pub(super) aborted: Option<String>,
}
impl TextEditEvidence {
    /// Whether a later step must not run: an earlier step failed (`aborted`) or
    /// the precondition found nothing to prove (`skipped`).
    pub(crate) fn is_aborted(&self) -> bool {
        self.aborted.is_some() || self.skipped.is_some()
    }

    /// Log a failed step at once and remember it; the first failure is the abort
    /// point every later step checks.
    pub(crate) fn fail(&mut self, step: &str, detail: &str) {
        eprintln!("[probe] popup textedit evidence: {step} FAILED: {detail}");
        self.failed.push(format!("{step}={}", flat(detail)));
        if self.aborted.is_none() {
            self.aborted = Some(step.to_string());
        }
    }

    /// A later step that did not run because an earlier one failed or the
    /// precondition skipped the phase.
    pub(crate) fn skip(&mut self, step: &str) {
        let at = self
            .aborted
            .clone()
            .or_else(|| self.skipped.clone())
            .unwrap_or_else(|| "-".to_string());
        eprintln!("[probe] popup textedit evidence: {step} skipped (halted at {at})");
    }

    /// Both entity counts were read and are equal.
    pub(super) fn entities_same(&self) -> Option<bool> {
        match (self.entities_before, self.entities_after) {
            (Some(before), Some(after)) => Some(before == after),
            _ => None,
        }
    }
}
/// Build the single summary line from the recorded reads.
///
/// `-` means "absent / never read"; `popup_textedit_pass` is derived from the
/// reads and is `0` whenever any step is missing, wrong, skipped or failed.
pub(crate) fn summary_line(evidence: &TextEditEvidence, hold: u64, reopen_hold: u64) -> String {
    let text = |value: &Option<String>| {
        value
            .as_deref()
            .map(flat)
            .unwrap_or_else(|| "-".to_string())
    };
    let number = |value: Option<usize>| match value {
        Some(value) => value.to_string(),
        None => "-".to_string(),
    };
    let count = |value: Option<u64>| match value {
        Some(value) => value.to_string(),
        None => "-".to_string(),
    };

    let opened = u8::from(
        evidence.open_ack.is_some()
            && evidence
                .status_open
                .as_deref()
                .is_some_and(|value| value != "-")
            && evidence.handle.is_some(),
    );
    let applied = u8::from(evidence.apply_ack.as_deref() == Some(APPLY_ACK));
    let closed = u8::from(
        evidence.close_ack.is_some()
            && evidence.status_after.as_deref() == Some("-")
            && evidence.closed_confirmed,
    );
    let text_ok = u8::from(evidence.text_ok == Some(true));
    let multiline = u8::from(evidence.multiline_after == Some(true));
    let entities_same_token = match evidence.entities_same() {
        Some(true) => "1",
        Some(false) => "0",
        None => "-",
    };
    let entities_same = u8::from(entities_same_token == "1");
    let reopen_opened = u8::from(
        evidence.reopen_ack.is_some()
            && evidence
                .reopen_status_open
                .as_deref()
                .is_some_and(|value| value != "-")
            && evidence.reopen_handle.is_some(),
    );
    let reopen_closed = u8::from(
        evidence.reopen_close_ack.is_some()
            && evidence.reopen_status_after.as_deref() == Some("-")
            && evidence.reopen_closed_confirmed,
    );
    let reopen_payload_ok = evidence.reopen_payload_len.is_some_and(|len| len > 0)
        && evidence.reopen_has_newline == Some(true)
        && evidence.reopen_lines == Some(EXPECTED_REOPEN_LINES);
    let pass = u8::from(
        evidence.aborted.is_none()
            && evidence.skipped.is_none()
            && opened == 1
            && applied == 1
            && text_ok == 1
            && multiline == 1
            && entities_same == 1
            && evidence.tool_after.as_deref() == Some("-")
            && evidence.error_after.as_deref() == Some("-")
            && closed == 1
            && evidence.gate_released == Some(true)
            && reopen_opened == 1
            && reopen_payload_ok
            && reopen_closed == 1,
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
        "popup_textedit_synthetic=1 popup_textedit_skipped={} popup_textedit_pass={pass} \
         te_pass={pass} te_skipped={} te_selection_text={} te_selection_multiline={} \
         te_selection_rows_before={} te_row_keys_before={} te_entities_before={} \
         te_entities_after={} te_entities_same={entities_same_token} te_opened={opened} \
         te_ack={} te_popup_open={} \
         te_xid={} te_native_handle={} te_payload_len={} te_multiline={} \
         te_payload_fingerprint={} te_payload_source=host_derivation_before_open \
         te_patch={PATCH_LOG} te_admission={} te_applied={applied} te_text={} \
         te_expected={EXPECTED_STORED} te_text_ok={text_ok} te_multiline_after={multiline} \
         te_selection_rows_after={} te_row_keys_after={} te_tool={} te_error={} te_closed={closed} \
         te_status_after={} te_gate_released={} te_reopen_opened={reopen_opened} \
         te_reopen_payload_len={} te_reopen_has_newline={} te_reopen_lines={} \
         te_reopen_xid={} te_reopen_closed={reopen_closed} te_reopen_hold_s={reopen_hold} \
         te_hold_s={hold} te_step_failed={failed} \
         te_aborted_at={aborted} \
         te_display_channel=none_cad_status_exposes_no_entity_display_or_root_count \
         te_trigger=probe_driver_not_a_real_click \
         te_apply_channel=admit_selected_text_then_owner_tick_drain_the_cad_set_selected_text_path",
        string(&evidence.skipped),
        string(&evidence.skipped),
        text(&evidence.selection_text),
        flag(evidence.selection_multiline),
        number(evidence.rows_before),
        text(&evidence.row_keys_before),
        count(evidence.entities_before),
        count(evidence.entities_after),
        text(&evidence.open_ack),
        text(&evidence.status_open),
        text(&evidence.xid),
        evidence.handle.unwrap_or("-"),
        number(evidence.payload_len),
        flag(evidence.payload_multiline),
        text(&evidence.payload_fingerprint),
        text(&evidence.apply_ack),
        text(&evidence.text_after),
        number(evidence.rows_after),
        text(&evidence.row_keys_after),
        text(&evidence.tool_after),
        text(&evidence.error_after),
        text(&evidence.status_after),
        flag(evidence.gate_released),
        number(evidence.reopen_payload_len),
        flag(evidence.reopen_has_newline),
        number(evidence.reopen_lines),
        text(&evidence.reopen_xid),
    )
}
/// `1`/`0`/`-` for an optional boolean.
pub(crate) fn flag(value: Option<bool>) -> &'static str {
    match value {
        Some(true) => "1",
        Some(false) => "0",
        None => "-",
    }
}
/// `1`/`0` for a known boolean.
pub(crate) fn bool_token(value: bool) -> &'static str {
    if value {
        "1"
    } else {
        "0"
    }
}
pub(crate) fn string(value: &Option<String>) -> String {
    value
        .as_deref()
        .map(flat)
        .unwrap_or_else(|| "-".to_string())
}
pub(crate) fn optional_count(value: Option<u64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string())
}
pub(crate) fn char_count(text: &str) -> usize {
    text.chars().count()
}
/// A short, whitespace-free fingerprint: the first 8 and last 8 characters, or
/// just the first 8 for a short string. The whole string is never logged.
pub(crate) fn fingerprint(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return "-".to_string();
    }
    let head: String = chars.iter().take(8).collect();
    if chars.len() <= 16 {
        return flat(&head);
    }
    let tail: String = chars[chars.len() - 8..].iter().collect();
    flat(&format!("{head}..{tail}"))
}
/// The selection's stable machine row keys, comma-joined (`-` when absent).
pub(crate) fn row_keys(status: &CadStatus) -> String {
    if status.selection.rows.is_empty() {
        return "-".to_string();
    }
    status
        .selection
        .rows
        .iter()
        .map(|row| row.key.as_str())
        .collect::<Vec<_>>()
        .join(",")
}
/// Collapse whitespace so the summary stays one whitespace-free field list.
pub(crate) fn flat(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join("_")
}
/// `flat`, capped at 80 characters with an explicit `...` marker.
///
/// Only display/logging uses this: the equality check in the verify step always
/// compares the full strings, so a capped log can never hide a mismatch.
pub(crate) fn short_flat(value: &str) -> String {
    let flat = flat(value);
    let chars: Vec<char> = flat.chars().collect();
    if chars.len() <= 80 {
        flat
    } else {
        format!("{}...", chars[..80].iter().collect::<String>())
    }
}
pub(crate) fn lock_evidence(
    evidence: &Arc<Mutex<TextEditEvidence>>,
) -> MutexGuard<'_, TextEditEvidence> {
    evidence
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
