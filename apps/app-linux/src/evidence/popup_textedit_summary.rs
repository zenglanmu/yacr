//! The text-edit popup phase's recorded reads and its single-line summary
//! (`YACR_PROBE_POPUP_EVIDENCE` phase 2, split out of
//! [`super::popup_textedit`] at the 1000-line code-file gate).
//!
//! Everything here is formatting over values the phase actually read from the
//! real host/`cad_status`: nothing is synthesized, and `-` always means "absent /
//! never read". The pass flag is derived from those reads and is `0` whenever a
//! step is missing, wrong, skipped or failed.

#![allow(unused_imports, unused_macros)]
use std::sync::{Arc, Mutex, MutexGuard};

use cad_ui_core::session::CadStatus;

use super::popup_textedit::{APPLY_ACK, EXPECTED_REOPEN_LINES, EXPECTED_STORED, PATCH_LOG};

#[cfg(test)]
mod tests {
    use super::super::popup_textedit::PATCH;
    use super::*;

    /// Every read the pass criterion needs, as it looks after a clean run.
    fn passing() -> TextEditEvidence {
        TextEditEvidence {
            skipped: None,
            selection_text: Some("MLEADER_ANNOTATION".into()),
            selection_multiline: Some(true),
            rows_before: Some(4),
            row_keys_before: Some("id,type,layer,handle".into()),
            entities_before: Some(42),
            payload_len: Some(20),
            payload_multiline: Some(true),
            payload_fingerprint: Some("MLEADER_..TATION".into()),
            open_ack: Some("accepted=true_existing=false".into()),
            status_open: Some("textEdit:popup-1:true".into()),
            xid: Some("0x2a".into()),
            handle: Some("x11_xid"),
            apply_ack: Some(APPLY_ACK.into()),
            text_after: Some(EXPECTED_STORED.into()),
            text_ok: Some(true),
            multiline_after: Some(true),
            entities_after: Some(42),
            rows_after: Some(4),
            row_keys_after: Some("id,type,layer,handle".into()),
            tool_after: Some("-".into()),
            error_after: Some("-".into()),
            close_ack: Some("accepted=true".into()),
            status_after: Some("-".into()),
            closed_confirmed: true,
            gate_released: Some(true),
            reopen_ack: Some("accepted=true_existing=false".into()),
            reopen_status_open: Some("textEdit:popup-1:true".into()),
            reopen_payload_len: Some(13),
            reopen_has_newline: Some(true),
            reopen_lines: Some(2),
            reopen_xid: Some("0x2b".into()),
            reopen_handle: Some("x11_xid"),
            reopen_close_ack: Some("accepted=true".into()),
            reopen_status_after: Some("-".into()),
            reopen_closed_confirmed: true,
            failed: Vec::new(),
            aborted: None,
        }
    }

    #[test]
    fn summary_is_one_line_with_the_required_fields_on_a_clean_run() {
        let line = summary_line(&passing(), 30, 20);
        assert!(!line.contains('\n'), "one summary line: {line}");
        for expected in [
            "popup_textedit_skipped=-",
            "popup_textedit_pass=1",
            "te_pass=1",
            "te_opened=1",
            "te_multiline=1",
            "te_payload_len=20",
            "te_selection_rows_before=4",
            "te_selection_rows_after=4",
            "te_display_channel=none_cad_status_exposes_no_entity_display_or_root_count",
            "te_payload_fingerprint=MLEADER_..TATION",
            "te_applied=1",
            "te_text_ok=1",
            "te_expected=EVIDENCE\\PEDIT",
            "te_multiline_after=1",
            "te_entities_same=1",
            "te_tool=-",
            "te_error=-",
            "te_closed=1",
            "te_gate_released=1",
            "te_reopen_opened=1",
            "te_reopen_payload_len=13",
            "te_reopen_has_newline=1",
            "te_reopen_lines=2",
            "te_reopen_xid=0x2b",
            "te_reopen_closed=1",
            "te_reopen_hold_s=20",
            "te_patch=EVIDENCE\\nEDIT",
            "te_hold_s=30",
            "te_step_failed=-",
        ] {
            assert!(line.contains(expected), "missing {expected}: {line}");
        }
    }

    #[test]
    fn a_skipped_phase_never_claims_a_pass() {
        let mut skipped = passing();
        skipped.skipped = Some("no_text_selection".into());
        skipped.text_ok = None;
        let line = summary_line(&skipped, 30, 20);
        assert!(
            line.contains("popup_textedit_skipped=no_text_selection"),
            "{line}"
        );
        assert!(line.contains("popup_textedit_pass=0"), "{line}");
        assert!(line.contains("te_pass=0"), "{line}");
    }

    #[test]
    fn any_missing_or_wrong_read_clears_the_pass_flag() {
        let mut wrong_text = passing();
        wrong_text.text_ok = Some(false);
        wrong_text.text_after = Some("EVIDENCE_EDIT".into());
        assert!(summary_line(&wrong_text, 30, 20).contains("popup_textedit_pass=0"));

        let mut count_changed = passing();
        count_changed.entities_after = Some(43);
        let line = summary_line(&count_changed, 30, 20);
        assert!(line.contains("te_entities_same=0"), "{line}");
        assert!(line.contains("popup_textedit_pass=0"), "{line}");

        let mut tool_active = passing();
        tool_active.tool_after = Some("TEXT".into());
        assert!(summary_line(&tool_active, 30, 20).contains("popup_textedit_pass=0"));

        let mut error_set = passing();
        error_set.error_after = Some("textedit.target_not_text".into());
        assert!(summary_line(&error_set, 30, 20).contains("popup_textedit_pass=0"));

        let mut still_open = passing();
        still_open.status_after = Some("textEdit:popup-1:true".into());
        assert!(summary_line(&still_open, 30, 20).contains("popup_textedit_pass=0"));

        let mut gate_refused = passing();
        gate_refused.gate_released = Some(false);
        assert!(summary_line(&gate_refused, 30, 20).contains("popup_textedit_pass=0"));

        let mut aborted = passing();
        aborted.aborted = Some("verify_text".into());
        assert!(summary_line(&aborted, 30, 20).contains("popup_textedit_pass=0"));

        let mut unread_entities = passing();
        unread_entities.entities_before = None;
        let line = summary_line(&unread_entities, 30, 20);
        assert!(line.contains("te_entities_same=-"), "{line}");
        assert!(line.contains("popup_textedit_pass=0"), "{line}");
    }

    #[test]
    fn a_missing_or_wrong_reopen_clears_the_pass_flag() {
        // The reopen is part of the pass: no reopen reads at all cannot pass.
        let mut never_reopened = passing();
        never_reopened.reopen_ack = None;
        never_reopened.reopen_status_open = None;
        never_reopened.reopen_xid = None;
        never_reopened.reopen_handle = None;
        never_reopened.reopen_payload_len = None;
        never_reopened.reopen_has_newline = None;
        never_reopened.reopen_lines = None;
        never_reopened.reopen_close_ack = None;
        never_reopened.reopen_status_after = None;
        never_reopened.reopen_closed_confirmed = false;
        let line = summary_line(&never_reopened, 30, 20);
        assert!(line.contains("te_reopen_opened=0"), "{line}");
        assert!(line.contains("te_reopen_payload_len=-"), "{line}");
        assert!(line.contains("te_reopen_has_newline=-"), "{line}");
        assert!(line.contains("te_reopen_lines=-"), "{line}");
        assert!(line.contains("te_reopen_xid=-"), "{line}");
        assert!(line.contains("te_reopen_closed=0"), "{line}");
        assert!(line.contains("popup_textedit_pass=0"), "{line}");
        assert!(line.contains("te_pass=0"), "{line}");

        // One line instead of two (the `\P` round trip did not happen).
        let mut one_line = passing();
        one_line.reopen_has_newline = Some(false);
        one_line.reopen_lines = Some(1);
        let line = summary_line(&one_line, 30, 20);
        assert!(line.contains("te_reopen_has_newline=0"), "{line}");
        assert!(line.contains("te_reopen_lines=1"), "{line}");
        assert!(line.contains("popup_textedit_pass=0"), "{line}");

        // The reopened dialog never closed.
        let mut still_open = passing();
        still_open.reopen_status_after = Some("textEdit:popup-1:true".into());
        still_open.reopen_closed_confirmed = false;
        let line = summary_line(&still_open, 30, 20);
        assert!(line.contains("te_reopen_closed=0"), "{line}");
        assert!(line.contains("popup_textedit_pass=0"), "{line}");

        // A failed reopen step aborts the phase like any other step.
        let mut aborted = passing();
        aborted.aborted = Some("reopen_lines".into());
        let line = summary_line(&aborted, 30, 20);
        assert!(line.contains("te_aborted_at=reopen_lines"), "{line}");
        assert!(line.contains("popup_textedit_pass=0"), "{line}");
    }

    #[test]
    fn fingerprint_is_short_and_never_echoes_the_whole_long_string() {
        assert_eq!(fingerprint(""), "-");
        assert_eq!(fingerprint("abc"), "abc");
        assert_eq!(fingerprint("line one\nline two"), "line_one..line_two");
        let long = "0123456789abcdefghijklmnopqrstuvwxyz";
        let value = fingerprint(long);
        assert_eq!(value, "01234567..stuvwxyz");
        assert!(value.len() < long.len());
    }

    #[test]
    fn patch_is_the_documented_newline_string_and_its_expected_stored_form() {
        assert_eq!(PATCH, "EVIDENCE\nEDIT");
        assert_eq!(EXPECTED_STORED, "EVIDENCE\\PEDIT");
        assert!(PATCH.contains('\n'));
        assert!(!EXPECTED_STORED.contains('\n'));
        assert_eq!(PATCH_LOG, "EVIDENCE\\nEDIT");
        assert!(
            !PATCH_LOG.contains('\n'),
            "the summary patch token is one line"
        );
        // The expected stored form is exactly the policy's mapping.
        assert_eq!(PATCH.replace('\n', "\\P"), EXPECTED_STORED);
    }

    #[test]
    fn log_text_is_capped_but_the_pass_check_uses_the_full_string() {
        let long = "x".repeat(200);
        let capped = short_flat(&long);
        assert!(capped.ends_with("..."), "{capped}");
        assert_eq!(capped.chars().count(), 83);
        assert_eq!(short_flat("a\nb"), "a_b");
        // The full string is what `te_text_ok` compares, never the capped log.
        assert_ne!(capped, long);
    }

    #[test]
    fn flag_and_row_keys_are_whitespace_free() {
        assert_eq!(flag(Some(true)), "1");
        assert_eq!(flag(Some(false)), "0");
        assert_eq!(flag(None), "-");
        assert_eq!(bool_token(true), "1");
        assert_eq!(bool_token(false), "0");
        let mut status = cad_ui_core::unsupported_status(None);
        assert_eq!(row_keys(&status), "-");
        status
            .selection
            .rows
            .push(cad_ui_core::session::CadSelectionRow {
                key: "id".into(),
                value: Some("1".into()),
                label: None,
                group: "entity".into(),
                mixed: false,
                editable: false,
                kind: "text".into(),
                options: Vec::new(),
            });
        assert_eq!(row_keys(&status), "id");
    }
}
mod text_edit_evidence;
pub(crate) use text_edit_evidence::{
    bool_token, char_count, fingerprint, flag, flat, lock_evidence, optional_count, row_keys,
    short_flat, string, summary_line, TextEditEvidence,
};
