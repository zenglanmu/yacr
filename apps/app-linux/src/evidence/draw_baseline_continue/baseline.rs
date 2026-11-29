//! The `DIMBASELINE` phase: pick the created base, then three measured points.
//!
//! Scheduled at driver t=219.2 s..226.0 s; every gate asserts the real selector
//! advanced its capture before the next click.

use std::time::Instant;

use super::super::draw::schedule_draw_ms;
use super::super::draw_baseline_continue_js::{
    bc_click_px_js, bc_command_js, bc_expect_js, bc_status_js,
};
use super::geometry::{BC_BASELINE_POINTS, BC_BASE_PICK};

pub(super) fn schedule_baseline(webview: &tauri::Webview, start: &Instant) {
    // ---- DIMBASELINE: pick the base on its dimension line, then 3 measured points ----
    schedule_draw_ms(start, 219_200, "cad_command DIMBASELINE", || {
        webview.eval(bc_command_js("DIMBASELINE", "bc_baseline"))
    });
    schedule_draw_ms(
        start,
        219_600,
        "bc-baseline-start cad_status (tool draw.dimbaseline, points 0)",
        || webview.eval(bc_status_js("s_bc_bl_start", "s_bc_bl_start")),
    );
    schedule_draw_ms(
        start,
        220_000,
        "bc-baseline-start gate (aborts unless the real selector is active)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_bl_start",
                &[
                    ("s_bc_bl_start_done", "true"),
                    ("s_bc_bl_start_tool", "'draw.dimbaseline'"),
                    ("s_bc_bl_start_points", "0"),
                ],
            ))
        },
    );
    let baseline_pick = bc_click_px_js(BC_BASE_PICK.0, BC_BASE_PICK.1, "bc_baseline_pick");
    schedule_draw_ms(
        start,
        220_400,
        "bc baseline base pick at px (280, 315) (on the base dimension line)",
        || webview.eval(baseline_pick),
    );
    schedule_draw_ms(
        start,
        220_800,
        "bc-baseline-pick cad_status (points 1: the base pick advanced the capture)",
        || webview.eval(bc_status_js("s_bc_bl_pick", "s_bc_bl_start")),
    );
    schedule_draw_ms(
        start,
        221_200,
        "bc-baseline-pick gate (base pick captured, tool still active, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_bl_pick",
                &[
                    ("bc_baseline_pick_dispatched", "true"),
                    ("s_bc_bl_pick_done", "true"),
                    ("s_bc_bl_pick_tool", "'draw.dimbaseline'"),
                    ("s_bc_bl_pick_points", "1"),
                    ("s_bc_bl_pick_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(
        start,
        221_600,
        "bc baseline measured point 1 click at px (450, 330)",
        || {
            webview.eval(bc_click_px_js(
                BC_BASELINE_POINTS[0].0,
                BC_BASELINE_POINTS[0].1,
                "bc_bl_p1",
            ))
        },
    );
    schedule_draw_ms(
        start,
        222_000,
        "bc-baseline-p1 cad_status (points 2)",
        || webview.eval(bc_status_js("s_bc_bl_p1", "s_bc_bl_start")),
    );
    schedule_draw_ms(
        start,
        222_400,
        "bc-baseline-p1 gate (points 2, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_bl_p1",
                &[
                    ("bc_bl_p1_dispatched", "true"),
                    ("s_bc_bl_p1_done", "true"),
                    ("s_bc_bl_p1_points", "2"),
                    ("s_bc_bl_p1_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(
        start,
        222_800,
        "bc baseline measured point 2 click at px (530, 330)",
        || {
            webview.eval(bc_click_px_js(
                BC_BASELINE_POINTS[1].0,
                BC_BASELINE_POINTS[1].1,
                "bc_bl_p2",
            ))
        },
    );
    schedule_draw_ms(
        start,
        223_200,
        "bc-baseline-p2 cad_status (points 3)",
        || webview.eval(bc_status_js("s_bc_bl_p2", "s_bc_bl_start")),
    );
    schedule_draw_ms(
        start,
        223_600,
        "bc-baseline-p2 gate (points 3, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_bl_p2",
                &[
                    ("bc_bl_p2_dispatched", "true"),
                    ("s_bc_bl_p2_done", "true"),
                    ("s_bc_bl_p2_points", "3"),
                    ("s_bc_bl_p2_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(
        start,
        224_000,
        "bc baseline measured point 3 click at px (610, 330)",
        || {
            webview.eval(bc_click_px_js(
                BC_BASELINE_POINTS[2].0,
                BC_BASELINE_POINTS[2].1,
                "bc_bl_p3",
            ))
        },
    );
    schedule_draw_ms(
        start,
        224_400,
        "bc-baseline-p3 cad_status (points 4, ready)",
        || webview.eval(bc_status_js("s_bc_bl_p3", "s_bc_bl_start")),
    );
    schedule_draw_ms(
        start,
        224_800,
        "bc-baseline-p3 gate (base pick + 3 measured points, confirmable)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_bl_p3",
                &[
                    ("bc_bl_p3_dispatched", "true"),
                    ("s_bc_bl_p3_done", "true"),
                    ("s_bc_bl_p3_points", "4"),
                    ("s_bc_bl_p3_ready", "true"),
                    ("s_bc_bl_p3_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(start, 225_200, "cad_command CONFIRM (dimbaseline)", || {
        webview.eval(bc_command_js("CONFIRM", "bc_baseline_confirm"))
    });
    schedule_draw_ms(
        start,
        225_600,
        "bc-baseline-after cad_status (entityCount +3, tool null)",
        || webview.eval(bc_status_js("s_bc_bl_after", "s_bc_bl_start")),
    );
    schedule_draw_ms(
        start,
        226_000,
        "bc-baseline-after gate (delta 3, tool cleared, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_bl_after",
                &[
                    ("s_bc_bl_after_done", "true"),
                    ("s_bc_bl_after_delta", "3"),
                    ("s_bc_bl_after_tool", "null"),
                    ("s_bc_bl_after_error", "null"),
                ],
            ))
        },
    );
}
