//! `YACR_PROBE_POPUP_EVIDENCE`: the modal-popup pipeline evidence driver
//! (ADR-0021 D1/D2).
//!
//! Evidence-only, default OFF, independent of every other probe driver. It drives
//! the **real** host popup pipeline against a real running host and proves, in
//! one bounded timeline, that the popup opens, that the host modal gate really
//! refuses input/commands while it is open, and that the gate is really released
//! after it closes.
//!
//! Unlike the drawing phases in [`super::draw`] this driver is **host-side**: the
//! popup's open/closed state and the modal gate both live in the host shell
//! state, so the driver exercises the same host functions the IPC commands call
//! and reads the same `cad_status` the frontend reads. Since WP3 the popup is an
//! **in-DOM overlay** in the single UI tree, so it has no native window of its
//! own; the driver reports `handle=dom_overlay` and `xid=-` instead of a window
//! handle, and there is no separate X11 target to grab.
//!
//! ## Timeline (seconds after driver start)
//!
//! * `t=3`: `cad_status` before (its `popup` must be `null`), then the open path
//!   `cad_open_popup` uses; log the ack, read `cad_status` again and log the
//!   `popup` block (`kind:label:modal`), then log `handle=dom_overlay xid=-` on
//!   the distinctive line `[probe] popup evidence: overlay handle=dom_overlay …`.
//!   The overlay renders in the app window, so the whole-window capture already
//!   contains it; there is no popup window to grab.
//! * `t=4`: gate proof — the admission functions `probe_input` and `cad_command`
//!   use (`queue_cad_input`, `admit_command`) are exercised on the live shell.
//!   Both must refuse with `popup.modal_open` and must enqueue nothing.
//! * `t=3+hold`: the **same** close path `cad_close_popup` uses; log its ack.
//!   An explicit close clears the modal gate directly (it is trigger ① of the
//!   four-trigger lifecycle), so no window `Destroyed` event is needed.
//!   `hold` is `YACR_PROBE_POPUP_HOLD` seconds (default **30**), floored at
//!   [`MIN_HOLD_SECONDS`] so an external whole-window capture always has a
//!   window in which the overlay is open.
//! * `t=3+hold+1` and `+2`: read `cad_status.popup` (must be `null`; the gate is
//!   cleared by the explicit close, so the driver retries once instead of
//!   assuming an instantaneous projection).
//! * `t=3+hold+3`: re-admission — the same two admission functions must now
//!   **accept**, which proves the gate is released rather than merely reported as
//!   released.
//! * `t=3+hold+4`: one summary line.
//! * from `YACR_PROBE_POPUP_TEXTEDIT_AT` (default `238`) onwards: the
//!   **text-edit** phase ([`super::popup_textedit`]), gated by this same variable
//!   but with its own start second and grab hold (the modal gate refuses CAD input
//!   while a popup is open, so stretching this phase's hold to reach the draw
//!   driver's selection would block that driver): precondition on the real
//!   selection, `textEdit` open with the host-derived payload, a replacement
//!   admitted through the real `cad_set_selected_text` queue and drained by the
//!   owner tick, a status verification (stored `\P` form, multiline, entity
//!   count, tool/error), close, gate re-admission, then a **reopen** of the same
//!   dialog to show the stored result (two lines, focused) for an external grab
//!   and a final close. It has its own `[probe] popup textedit evidence:` summary
//!   line.
//!
//! ## Honest limits
//!
//! The **trigger** is the probe driver, not a real mouse click on a ribbon
//! button, so the summary says `popup_synthetic=1` and
//! `popup_trigger=probe_driver_not_a_real_click`; everything downstream of the
//! trigger (overlay state, gate, status projection, close) is the production
//! path. The popup has no native handle any more: the driver logs
//! `handle=dom_overlay xid=-`, and a capture of the app window contains the
//! overlay. A screenshot is only pixels; it is not a visual-correctness,
//! precision or cross-platform claim.
//!
//! ## Failure behaviour
//!
//! A step that fails its expectation logs `[probe] popup evidence: <step> FAILED:
//! …` immediately, records the step, and every later step logs `skipped` instead
//! of running. The summary always prints, with `popup_pass=0` and the failed
//! step named, so a run that stopped early can never read as a pass.

#![allow(unused_imports, unused_macros)]
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use cad_ui_core::protocol::{InputKind, ProbeInput};
use cad_ui_core::session::{CadPopup, CadStatus};
use cad_ui_core::shell::{admit_command, queue_cad_input, POPUP_MODAL_OPEN};
use tauri::Manager;

use crate::host::{ProbeShared, Shared};

use super::schedule;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every read the pass criterion needs, as it looks after a clean run.
    fn passing() -> PopupEvidence {
        PopupEvidence {
            status_before: Some("-".into()),
            open_ack: Some("accepted=true_existing=false".into()),
            status_open: Some("about:popup-1:true".into()),
            input_refused: Some(POPUP_MODAL_OPEN.into()),
            command_refused: Some(POPUP_MODAL_OPEN.into()),
            close_ack: Some("accepted=true".into()),
            status_after: Some("-".into()),
            input_admitted: Some(true),
            command_admitted: Some(true),
            command_dequeued: Some(true),
            xid: Some("0x1".into()),
            handle: Some("x11_xid"),
            closed_confirmed: true,
            failed: Vec::new(),
            aborted: None,
        }
    }

    #[test]
    fn summary_is_one_line_with_the_required_fields_on_a_clean_run() {
        let line = summary_line(&passing(), 30);
        assert!(!line.contains('\n'), "one summary line: {line}");
        for expected in [
            "popup_synthetic=1",
            "popup_opened=1",
            "popup_status_before=-",
            "popup_status_open=about:popup-1:true",
            "popup_input_refused=popup.modal_open",
            "popup_command_refused=popup.modal_open",
            "popup_closed=1",
            "popup_status_after=-",
            "popup_input_admitted=1",
            "popup_command_admitted=1",
            "popup_xid=0x1",
            "popup_pass=1",
        ] {
            assert!(line.contains(expected), "missing {expected}: {line}");
        }
    }

    #[test]
    fn any_missing_or_failed_read_clears_the_pass_flag() {
        let mut wrong_before = passing();
        wrong_before.status_before = Some("about:popup-1:true".into());
        assert!(summary_line(&wrong_before, 30).contains("popup_pass=0"));

        let mut wrong_reason = passing();
        wrong_reason.input_refused = Some("cad_waiting".into());
        assert!(summary_line(&wrong_reason, 30).contains("popup_pass=0"));

        let mut still_open = passing();
        still_open.status_after = Some("about:popup-1:true".into());
        assert!(summary_line(&still_open, 30).contains("popup_pass=0"));

        let mut aborted = passing();
        aborted.aborted = Some("close".into());
        assert!(summary_line(&aborted, 30).contains("popup_pass=0"));
    }
}
mod default_hold_seconds;
mod status_after_step;
pub(crate) use default_hold_seconds::{
    close_step, gate_step, hold_seconds, open_step, run_popup_evidence, DEFAULT_HOLD_SECONDS,
    GATE_AT, MIN_HOLD_SECONDS, OPEN_AT, POPUP_KIND, PROBE_COMMAND, PROBE_INPUT_SEQUENCE,
    PROBE_SURFACE_HEIGHT, PROBE_SURFACE_WIDTH,
};
pub use default_hold_seconds::{maybe_spawn_popup_evidence, popup_evidence_enabled};
pub(crate) use status_after_step::{
    describe_popup, describe_status_popup, flat, lock_evidence, lock_shared,
    log_popup_overlay_handle, probe_pointer_move, readmit_step, status_after_step, summary_line,
    PopupEvidence,
};
