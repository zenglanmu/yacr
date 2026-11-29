//! `YACR_PROBE_POPUP_EVIDENCE` phase 2: the **text-edit popup** (ADR-0021 D4)
//! end-to-end on the live host.
//!
//! Evidence-only, default OFF, gated by the **same** `YACR_PROBE_POPUP_EVIDENCE`
//! as the `about` phase in [`super::popup`] and scheduled **after** it on the same
//! driver thread. It is not a second probe and has no second env switch.
//!
//! The phase proves, against the real host, that the popup payload is derived
//! from the current selection, that a replacement string admitted through the
//! real `cad_set_selected_text` queue is applied by the owner tick, that
//! `cad_status` is consistent afterwards (stored `\P` form, multiline flag, same
//! entity count, no tool, no error), before the modal gate is released again.
//! It then **reopens** the dialog so the stored result is visible in the field
//! (two lines, focused) for an external grab, and closes it again.
//!
//! ## Timeline (seconds after the shared driver start)
//!
//! The phase starts at `START` (`YACR_PROBE_POPUP_TEXTEDIT_AT`, default **238**,
//! never earlier than the `about` phase's summary) and holds for
//! `hold` (`YACR_PROBE_POPUP_TEXTEDIT_HOLD`, default **20**, floored at 5) — a
//! separate knob from the `about` hold, because the modal gate refuses CAD input
//! while any popup is open, so stretching the `about` hold to reach this point
//! would block the draw driver's own synthetic input.
//!
//! **Combined draw run timing:** if `YACR_PROBE_DRAW_EVIDENCE` also runs, set
//! `YACR_PROBE_POPUP_TEXTEDIT_AT=212`. The draw driver selects the `MLEADER` at
//! t≈211 s, but its P5f phase (t≈213–235 s) later leaves the base dimension
//! selected, so the default 238 s start would find no text and skip. Starting at
//! 212 s opens the modal gate before P5f runs; P5f's commands are then refused
//! with `popup.modal_open` and that combined run's draw report is deliberately
//! **not** a draw pass. The text-edit phase's own entity-count check is what
//! makes the interference explicit (`te_entities_same=1`).
//!
//! * `START`: precondition — read `cad_status` and log `selection.text` presence,
//!   `selection.text_multiline`, the selection row count/keys and
//!   `entityCount`. No single multi-line editable text ⇒ the phase stops with
//!   `popup_textedit_skipped=no_text_selection` (or `single_line_text`) and
//!   **never** claims a pass.
//! * `START+1`: open `textEdit` through the same host path `cad_open_popup` uses;
//!   log the ack, the **host-derived payload** (length, `multiline`, an 8+8 char
//!   fingerprint — never the whole string), the `cad_status.popup` block and the
//!   in-DOM overlay identity (`handle=dom_overlay xid=-`); the overlay renders in
//!   the app window, so a whole-window capture contains the dialog.
//! * `START+1+hold`: apply — admit [`PATCH`] through
//!   [`crate::host::admit_selected_text`], the **same admission**
//!   `cad_set_selected_text` runs (real queue, real owner-tick drain).
//! * `START+3+hold`: verify — read `cad_status` after the drain: `selection.text`
//!   must equal the expected stored form [`EXPECTED_STORED`] (`\P`, not a raw
//!   newline), `text_multiline` still `true`, `entityCount` unchanged, `tool`
//!   `null`, `error` `null`; the selection row count/keys are logged so a
//!   display-side rebuild is at least visible in the data.
//! * `START+4+hold`: close through the same host path `cad_close_popup` uses.
//! * `START+5+hold` / `+6+hold`: `cad_status.popup` must be `null` (one retry for
//!   projection latency).
//! * `START+7+hold`: re-admission — a harmless input must be **accepted** again,
//!   and is removed from the queue again before the owner tick can drain it.
//! * `START+8+hold`: **reopen** — open `textEdit` again through the same host
//!   path. The selection still holds the applied text, so the host-derived
//!   payload must now contain exactly one `\n`
//!   ([`EXPECTED_REOPEN_LINES`] lines, `EVIDENCE` / `EDIT`), which proves the
//!   stored `\P` is mapped back on open. The step logs the ack, the payload
//!   length/newline/line count, the `popup` block and a **distinct** overlay
//!   identity line
//!   `[probe] popup evidence: textedit reopen handle=dom_overlay xid=-` (there is
//!   no native popup window; the whole-app frame contains the stored result).
//! * `START+8+hold+reopen_hold`: close the reopened dialog through the same host
//!   path, then `+1`/`+2`: `cad_status.popup` must be `null` again (one retry).
//!   `reopen_hold` is `YACR_PROBE_POPUP_TEXTEDIT_REOPEN_HOLD` (default **20**,
//!   floored at 5) so several grabs can be taken a few hundred milliseconds
//!   apart (the caret blinks).
//! * `START+11+hold+reopen_hold`: one greppable summary line
//!   `[probe] popup textedit evidence: …`, plus a failure list.
//!
//! ## Honest limits
//!
//! The selection is whatever the earlier draw phases left selected (the
//! `MLEADER` created by [`super::draw_mleader`]); the trigger is the probe driver,
//! not a real click on the palette's "edit in window" entry. Everything
//! downstream of the trigger (payload derivation, window, gate, queue, tick
//! drain, status projection, close) is the production path. The payload is read
//! through the same host derivation the open path calls, immediately before each
//! open (the window's boot script is not readable back); the summary says so with
//! `te_payload_source=host_derivation_before_open`. A screenshot is only the
//! dialog's own pixels, not a visual-correctness claim; the **reopen** frame
//! exists so a reviewer can *see* the two stored lines and the focused field —
//! the data proof stays `te_text`/`te_reopen_*`, not the pixels.
//!
//! **Schedule dependency**: the draw evidence driver (`YACR_PROBE_DRAW_EVIDENCE`)
//! leaves the MULTILEADER selected only at `t≈212 s`, so this phase defaults to
//! `START=238`. Without that driver (or before its `MLEADER` phase) there is no
//! editable multi-line selection and the phase honestly skips — it never waits,
//! retries or fabricates a target.
//!
//! ## Failure behaviour
//!
//! A step that fails its expectation logs
//! `[probe] popup textedit evidence: <step> FAILED: …` at once and later steps
//! log `skipped` instead of running as if the earlier one had worked. The summary
//! always prints, with `popup_textedit_pass=0` and the failed step named. The
//! reopen steps use `reopen_*` step names (`reopen_payload`, `reopen_newline`,
//! `reopen_lines`, `reopen_open`, `reopen_status_open`,
//! `reopen_window_handle`, `reopen_close`, `reopen_status_after`).
//!
//! The recorded reads and the summary formatting live in
//! [`super::popup_textedit_summary`] (split at the 1000-line code-file gate).

#![allow(unused_imports, unused_macros)]
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use cad_ui_core::shell::queue_cad_input;
use tauri::Manager;

use crate::host::{admit_selected_text, text_edit_payload_for_probe, ProbeShared, Shared};

use super::popup::{describe_status_popup, log_popup_overlay_handle, probe_pointer_move};
use super::popup_textedit_reopen::{reopen_close_step, reopen_open_step, reopen_status_after_step};
use super::popup_textedit_summary::{
    bool_token, char_count, fingerprint, flat, lock_evidence, optional_count, row_keys, short_flat,
    summary_line, TextEditEvidence,
};
use super::schedule;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_times_follow_the_explicit_start_and_holds() {
        let times = PhaseTimes::at(220, 20, 20);
        assert_eq!(times.precondition, 220);
        assert_eq!(times.open, 221);
        assert_eq!(times.apply, 241);
        assert_eq!(times.verify, 243);
        assert_eq!(times.close, 244);
        assert_eq!(times.reopen, 248);
        assert_eq!(times.reopen_close, 268);
        assert_eq!(times.summary, 271);
        // The reopen runs after the gate-release proof, and the summary after the
        // reopen close's two status reads.
        assert!(times.reopen > times.close + 3);
        assert!(times.summary > times.reopen_close + 2);
        // The phase start floor is after the about phase's summary (close + 4);
        // the default start is after the draw driver's report; and the defaults
        // are never below their floors. Checked at compile time.
        const {
            assert!(MIN_START_AFTER_ABOUT_CLOSE >= 5);
        }
        const {
            assert!(
                DEFAULT_START_SECONDS > 236,
                "after the draw driver's report"
            );
        }
        const {
            assert!(DEFAULT_HOLD_SECONDS >= MIN_HOLD_SECONDS);
        }
        const {
            assert!(DEFAULT_REOPEN_HOLD_SECONDS >= MIN_REOPEN_HOLD_SECONDS);
        }
    }

    #[test]
    fn the_applied_patch_is_the_reopened_two_line_payload() {
        // The reopen proof is the round trip: the stored `\P` maps back to a
        // newline, so the payload is exactly the applied draft again.
        assert_eq!(PATCH.matches('\n').count(), 1);
        assert_eq!(PATCH.split('\n').count(), EXPECTED_REOPEN_LINES);
        assert_eq!(PATCH.split('\n').collect::<Vec<_>>(), ["EVIDENCE", "EDIT"]);
    }
}
mod open_step;
mod text_edit_kind;
pub(crate) use open_step::{
    apply_step, close_step, lock_shared, open_step, readmit_step, report_skip, status_after_step,
    verify_step,
};
pub(crate) use text_edit_kind::{
    hold_from_env, hold_seconds, precondition_step, reopen_hold_seconds, schedule_textedit_phase,
    start_seconds, PhaseTimes, APPLY_ACK, DEFAULT_HOLD_SECONDS, DEFAULT_REOPEN_HOLD_SECONDS,
    DEFAULT_START_SECONDS, EXPECTED_REOPEN_LINES, EXPECTED_STORED, MIN_HOLD_SECONDS,
    MIN_REOPEN_HOLD_SECONDS, MIN_START_AFTER_ABOUT_CLOSE, PATCH, PATCH_LOG, READMIT_INPUT_SEQUENCE,
    TEXT_EDIT_KIND,
};
