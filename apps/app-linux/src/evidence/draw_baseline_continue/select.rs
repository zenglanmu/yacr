//! The informational select read, the crosshair park and the summary fragment.
//!
//! Scheduled at driver t=233.6 s..235.2 s. Only the read itself is gated: the
//! selected identity is reported verbatim, never asserted as part of `bc_pass`,
//! because several created dimensions share that band.

use std::time::Instant;

use super::super::draw::schedule_draw_ms;
use super::super::draw_baseline_continue_js::{
    bc_click_px_js, bc_expect_js, bc_move_px_js, bc_status_js, bc_summary_js,
};
use super::geometry::{BC_PARK, BC_SELECT};

pub(super) fn schedule_select_and_park(webview: &tauri::Webview, start: &Instant) {
    // ---- Informational: select the created ink and read the real rows ----
    schedule_draw_ms(
        start,
        233_600,
        "bc select click at px (280, 315) (real created dimension ink)",
        || webview.eval(bc_click_px_js(BC_SELECT.0, BC_SELECT.1, "bc_select")),
    );
    schedule_draw_ms(
        start,
        234_000,
        "bc-selected cad_status (selection count + real rows, reported verbatim)",
        || webview.eval(bc_status_js("s_bc_select", "s_bc_ct_start")),
    );
    schedule_draw_ms(
        start,
        234_400,
        "bc-select gate (the read completed; count/rows are not asserted)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_select",
                &[
                    ("bc_select_dispatched", "true"),
                    ("s_bc_select_done", "true"),
                ],
            ))
        },
    );

    // ---- Park the crosshair, then build the report fragment ----
    schedule_draw_ms(
        start,
        234_800,
        "bc click-free pointer move to px (10, 337)",
        || webview.eval(bc_move_px_js(BC_PARK.0, BC_PARK.1, "bc_park")),
    );
    schedule_draw_ms(start, 235_200, "baseline/continue summary fragment", || {
        webview.eval(bc_summary_js())
    });
}
