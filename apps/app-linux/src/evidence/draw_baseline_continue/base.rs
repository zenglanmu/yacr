//! The `DIMLINEAR` base dimension the two chain phases pick.
//!
//! Scheduled at driver t=213.2 s..218.8 s, immediately before `DIMBASELINE`.

use std::time::Instant;

use super::super::draw::schedule_draw_ms;
use super::super::draw_baseline_continue_js::{
    bc_click_px_js, bc_command_js, bc_expect_js, bc_status_js,
};
use super::geometry::{BC_LOCATION, BC_ORIGIN1, BC_ORIGIN2};

pub(super) fn schedule_base(webview: &tauri::Webview, start: &Instant) {
    // ---- The linear base dimension both chain commands pick ----
    schedule_draw_ms(
        start,
        213_200,
        "cad_command DIMLINEAR (baseline/continue base)",
        || webview.eval(bc_command_js("DIMLINEAR", "bc_base")),
    );
    schedule_draw_ms(
        start,
        213_600,
        "bc-base-start cad_status (tool draw.dimlinear, points 0)",
        || webview.eval(bc_status_js("s_bc_base_start", "s_bc_base_start")),
    );
    schedule_draw_ms(
        start,
        214_000,
        "bc-base-start gate (aborts unless the real selector is active)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_base_start",
                &[
                    ("s_bc_base_start_done", "true"),
                    ("s_bc_base_start_tool", "'draw.dimlinear'"),
                    ("s_bc_base_start_points", "0"),
                ],
            ))
        },
    );
    let origin1 = bc_click_px_js(BC_ORIGIN1.0, BC_ORIGIN1.1, "bc_origin1");
    schedule_draw_ms(start, 214_400, "bc origin1 click at px (250, 337)", || {
        webview.eval(origin1)
    });
    schedule_draw_ms(start, 214_800, "bc-origin1 cad_status (points 1)", || {
        webview.eval(bc_status_js("s_bc_o1", "s_bc_o1"))
    });
    schedule_draw_ms(
        start,
        215_200,
        "bc-origin1 gate (aborts unless the first origin was captured)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_o1",
                &[
                    ("bc_origin1_dispatched", "true"),
                    ("s_bc_o1_done", "true"),
                    ("s_bc_o1_points", "1"),
                    ("s_bc_o1_error", "null"),
                ],
            ))
        },
    );
    let origin2 = bc_click_px_js(BC_ORIGIN2.0, BC_ORIGIN2.1, "bc_origin2");
    schedule_draw_ms(start, 215_600, "bc origin2 click at px (370, 337)", || {
        webview.eval(origin2)
    });
    schedule_draw_ms(start, 216_000, "bc-origin2 cad_status (points 2)", || {
        webview.eval(bc_status_js("s_bc_o2", "s_bc_o2"))
    });
    schedule_draw_ms(
        start,
        216_400,
        "bc-origin2 gate (aborts unless the second origin was captured)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_o2",
                &[
                    ("bc_origin2_dispatched", "true"),
                    ("s_bc_o2_done", "true"),
                    ("s_bc_o2_points", "2"),
                    ("s_bc_o2_error", "null"),
                ],
            ))
        },
    );
    let location = bc_click_px_js(BC_LOCATION.0, BC_LOCATION.1, "bc_location");
    schedule_draw_ms(
        start,
        216_800,
        "bc location click at px (310, 315) (purely vertical offset => horizontal dimension)",
        || webview.eval(location),
    );
    schedule_draw_ms(
        start,
        217_200,
        "bc-location cad_status (points 3, ready)",
        || webview.eval(bc_status_js("s_bc_loc", "s_bc_loc")),
    );
    schedule_draw_ms(
        start,
        217_600,
        "bc-location gate (aborts unless the base is confirmable)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_loc",
                &[
                    ("bc_location_dispatched", "true"),
                    ("s_bc_loc_done", "true"),
                    ("s_bc_loc_points", "3"),
                    ("s_bc_loc_ready", "true"),
                    ("s_bc_loc_error", "null"),
                ],
            ))
        },
    );
    schedule_draw_ms(
        start,
        218_000,
        "cad_command CONFIRM (base DIMLINEAR)",
        || webview.eval(bc_command_js("CONFIRM", "bc_base_confirm")),
    );
    schedule_draw_ms(
        start,
        218_400,
        "bc-base-after cad_status (entityCount +1, tool null)",
        || webview.eval(bc_status_js("s_bc_base_after", "s_bc_base_start")),
    );
    schedule_draw_ms(
        start,
        218_800,
        "bc-base-after gate (delta 1, tool cleared, no error)",
        || {
            webview.eval(bc_expect_js(
                "bc_gate_base_after",
                &[
                    ("s_bc_base_after_done", "true"),
                    ("s_bc_base_after_delta", "1"),
                    ("s_bc_base_after_tool", "null"),
                    ("s_bc_base_after_error", "null"),
                ],
            ))
        },
    );
}
