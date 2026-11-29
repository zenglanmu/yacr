//! The `DIMCONTINUE` phase: the same base, three chained points to its right.
//!
//! Scheduled at driver t=226.4 s..233.2 s; the chained picks advance strictly in
//! X along the base direction, and the final gate requires `entityCount` +3.

use std::time::Instant;

use super::super::draw::schedule_draw_ms;
use super::super::draw_baseline_continue_js::{
    bc_click_px_js, bc_command_js, bc_expect_js, bc_status_js,
};
use super::geometry::{BC_BASE_PICK, BC_CONTINUE_POINTS};

pub(super) fn schedule_continue(webview: &tauri::Webview, start: &Instant) {
    // ---- DIMCONTINUE: same base, three chained points ----
    schedule_draw_ms(start, 226_400, "cad_command DIMCONTINUE", || {
        webview.eval(bc_command_js("DIMCONTINUE", "bc_continue"))
    });
    schedule_draw_ms(
        start,
        226_800,
        "bc-continue-start cad_status (tool draw.dimcontinue, points 0)",
        || webview.eval(bc_status_js("s_bc_ct_start", "s_bc_ct_start")),
    );
    schedule_draw_ms(
        start,
        227_200,
        "bc-continue-start gate (aborts unless the real selector is active)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_ct_start",
                &[
                    ("s_bc_ct_start_done", "true"),
                    ("s_bc_ct_start_tool", "'draw.dimcontinue'"),
                    ("s_bc_ct_start_points", "0"),
                ],
            ))
        },
    );
    let continue_pick = bc_click_px_js(BC_BASE_PICK.0, BC_BASE_PICK.1, "bc_continue_pick");
    schedule_draw_ms(
        start,
        227_600,
        "bc continue base pick at px (280, 315) (the same base dimension line)",
        || webview.eval(continue_pick),
    );
    schedule_draw_ms(
        start,
        228_000,
        "bc-continue-pick cad_status (points 1: the base pick advanced the capture)",
        || webview.eval(bc_status_js("s_bc_ct_pick", "s_bc_ct_start")),
    );
    schedule_draw_ms(
        start,
        228_400,
        "bc-continue-pick gate (base pick captured, tool still active, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_ct_pick",
                &[
                    ("bc_continue_pick_dispatched", "true"),
                    ("s_bc_ct_pick_done", "true"),
                    ("s_bc_ct_pick_tool", "'draw.dimcontinue'"),
                    ("s_bc_ct_pick_points", "1"),
                    ("s_bc_ct_pick_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(
        start,
        228_800,
        "bc continue chained point 1 click at px (450, 325)",
        || {
            webview.eval(bc_click_px_js(
                BC_CONTINUE_POINTS[0].0,
                BC_CONTINUE_POINTS[0].1,
                "bc_ct_p1",
            ))
        },
    );
    schedule_draw_ms(
        start,
        229_200,
        "bc-continue-p1 cad_status (points 2)",
        || webview.eval(bc_status_js("s_bc_ct_p1", "s_bc_ct_start")),
    );
    schedule_draw_ms(
        start,
        229_600,
        "bc-continue-p1 gate (points 2, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_ct_p1",
                &[
                    ("bc_ct_p1_dispatched", "true"),
                    ("s_bc_ct_p1_done", "true"),
                    ("s_bc_ct_p1_points", "2"),
                    ("s_bc_ct_p1_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(
        start,
        230_000,
        "bc continue chained point 2 click at px (530, 325)",
        || {
            webview.eval(bc_click_px_js(
                BC_CONTINUE_POINTS[1].0,
                BC_CONTINUE_POINTS[1].1,
                "bc_ct_p2",
            ))
        },
    );
    schedule_draw_ms(
        start,
        230_400,
        "bc-continue-p2 cad_status (points 3)",
        || webview.eval(bc_status_js("s_bc_ct_p2", "s_bc_ct_start")),
    );
    schedule_draw_ms(
        start,
        230_800,
        "bc-continue-p2 gate (points 3, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_ct_p2",
                &[
                    ("bc_ct_p2_dispatched", "true"),
                    ("s_bc_ct_p2_done", "true"),
                    ("s_bc_ct_p2_points", "3"),
                    ("s_bc_ct_p2_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(
        start,
        231_200,
        "bc continue chained point 3 click at px (610, 325)",
        || {
            webview.eval(bc_click_px_js(
                BC_CONTINUE_POINTS[2].0,
                BC_CONTINUE_POINTS[2].1,
                "bc_ct_p3",
            ))
        },
    );
    schedule_draw_ms(
        start,
        231_600,
        "bc-continue-p3 cad_status (points 4, ready)",
        || webview.eval(bc_status_js("s_bc_ct_p3", "s_bc_ct_start")),
    );
    schedule_draw_ms(
        start,
        232_000,
        "bc-continue-p3 gate (base pick + 3 chained points, confirmable)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_ct_p3",
                &[
                    ("bc_ct_p3_dispatched", "true"),
                    ("s_bc_ct_p3_done", "true"),
                    ("s_bc_ct_p3_points", "4"),
                    ("s_bc_ct_p3_ready", "true"),
                    ("s_bc_ct_p3_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(start, 232_400, "cad_command CONFIRM (dimcontinue)", || {
        webview.eval(bc_command_js("CONFIRM", "bc_continue_confirm"))
    });
    schedule_draw_ms(
        start,
        232_800,
        "bc-continue-after cad_status (entityCount +3, tool null)",
        || webview.eval(bc_status_js("s_bc_ct_after", "s_bc_ct_start")),
    );
    schedule_draw_ms(
        start,
        233_200,
        "bc-continue-after gate (delta 3, tool cleared, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_ct_after",
                &[
                    ("s_bc_ct_after_done", "true"),
                    ("s_bc_ct_after_delta", "3"),
                    ("s_bc_ct_after_tool", "null"),
                    ("s_bc_ct_after_error", "null"),
                ],
            ))
        },
    );
}
