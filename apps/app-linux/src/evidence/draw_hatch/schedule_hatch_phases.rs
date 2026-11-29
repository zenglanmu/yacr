#![allow(unused_imports, unused_macros)]
use super::*;

/// Schedule the P6b `HATCH` phases relative to the driver start.
///
/// They start at driver t=178 s (after the P5e phases, which end at t=177.5 s)
/// and step every 500 ms; the combined single-line report is scheduled after
/// them at t=236 s (see [`super::super::draw_edit::schedule_draw_report`]). Each phase
/// reads the real `cad_status` before and after its commit; a dispatch that
/// merely posts is not a pass.
///
/// The timeline:
/// * t=178 s..179.5 s: `cad_status` (camera), two middle-button pan drags,
///   `cad_status` again — the pair of camera reads proves whether the view
///   actually moved to empty space;
/// * t=180 s..187.5 s: phase 1 — outer `CIRCLE`, inner `CIRCLE`, window-box
///   select both, `HATCH` (defaults: solid, `Normal`), `CONFIRM`, read
///   `entityCount` (**+1** for the hatch; each circle is +1 on its own read) and
///   `tool` `null`;
/// * t=188 s..194.5 s: phase 2 — `RECTANG`, click-select it, set
///   `hatchPatternType=1`, `hatchAngle=30`, `hatchSpacing=0.05`, `HATCH`,
///   `CONFIRM`, read `entityCount` **+1**;
/// * t=195 s..203.5 s: phase 3 — set `hatchPatternType=0` and `hatchStyle=2`,
///   two `CIRCLE`s, window-box select both, `HATCH`, `CONFIRM`, read
///   `entityCount` **+1**;
/// * t=204 s: a click-free pointer move to (10, 337) so the viewport-spanning
///   crosshair is parked outside every measured region;
/// * t=204.5 s: build `window.__yacr_hatch_summary`, which the combined report
///   appends as the `hatch_*`/`h1_*`/`h2_*`/`h3_*` fields.
pub(crate) fn schedule_hatch_phases(webview: &tauri::Webview, start: &Instant) {
    // ---- Pan the view into empty world space (two middle-button drags) ----
    schedule_draw_ms(
        start,
        178_000,
        "hatch-pan-before cad_status (camera before the pan)",
        || webview.eval(draw_status_js("s_hatch_pan_before")),
    );
    let pan1 = hatch_drag_px_js((880.0, 300.0), (60.0, 300.0), 1, "hatch_pan1");
    schedule_draw_ms(
        start,
        178_500,
        "hatch pan drag 1 (middle button, 880,300 -> 60,300)",
        || webview.eval(pan1),
    );
    let pan2 = hatch_drag_px_js((880.0, 300.0), (60.0, 300.0), 1, "hatch_pan2");
    schedule_draw_ms(
        start,
        179_000,
        "hatch pan drag 2 (middle button, 880,300 -> 60,300)",
        || webview.eval(pan2),
    );
    schedule_draw_ms(
        start,
        179_500,
        "hatch-pan-after cad_status (camera after the pan)",
        || webview.eval(draw_status_js("s_hatch_pan_after")),
    );

    // ---- Phase 1: solid hatch on two concentric circles (the hole) ----
    schedule_draw_ms(
        start,
        180_000,
        "cad_command CIRCLE (hatch phase 1 outer)",
        || webview.eval(draw_command_js("CIRCLE", "h1_outer_circle")),
    );
    let h1_oc = hatch_click_px_js(P1_CENTER.0, P1_CENTER.1, "h1_outer_center");
    schedule_draw_ms(
        start,
        180_500,
        "hatch phase 1 outer circle centre click at px (140, 180)",
        || webview.eval(h1_oc),
    );
    let h1_or = hatch_click_px_js(P1_CENTER.0 + P1_OUTER_R, P1_CENTER.1, "h1_outer_radius");
    schedule_draw_ms(
        start,
        181_000,
        "hatch phase 1 outer circle radius click at px (220, 180)",
        || webview.eval(h1_or),
    );
    schedule_draw_ms(
        start,
        181_500,
        "cad_command CONFIRM (hatch phase 1 outer circle)",
        || webview.eval(draw_confirm_js("confirm_h1_outer_circle")),
    );
    schedule_draw_ms(
        start,
        182_000,
        "hatch-phase1-outer-after cad_status (entityCount +1)",
        || webview.eval(draw_status_js("s_h1_outer_after")),
    );
    schedule_draw_ms(
        start,
        182_500,
        "cad_command CIRCLE (hatch phase 1 inner)",
        || webview.eval(draw_command_js("CIRCLE", "h1_inner_circle")),
    );
    let h1_ic = hatch_click_px_js(P1_CENTER.0, P1_CENTER.1, "h1_inner_center");
    schedule_draw_ms(
        start,
        183_000,
        "hatch phase 1 inner circle centre click at px (140, 180)",
        || webview.eval(h1_ic),
    );
    let h1_ir = hatch_click_px_js(P1_CENTER.0 + P1_INNER_R, P1_CENTER.1, "h1_inner_radius");
    schedule_draw_ms(
        start,
        183_500,
        "hatch phase 1 inner circle radius click at px (174, 180)",
        || webview.eval(h1_ir),
    );
    schedule_draw_ms(
        start,
        184_000,
        "cad_command CONFIRM (hatch phase 1 inner circle)",
        || webview.eval(draw_confirm_js("confirm_h1_inner_circle")),
    );
    schedule_draw_ms(
        start,
        184_500,
        "hatch-phase1-inner-after cad_status (entityCount +2 on the pair)",
        || webview.eval(draw_status_js("s_h1_inner_after")),
    );
    let h1_box = hatch_drag_px_js(
        (
            P1_CENTER.0 - P1_OUTER_R - 12.0,
            P1_CENTER.1 - P1_OUTER_R - 12.0,
        ),
        (
            P1_CENTER.0 + P1_OUTER_R + 12.0,
            P1_CENTER.1 + P1_OUTER_R + 12.0,
        ),
        0,
        "h1_box",
    );
    schedule_draw_ms(
        start,
        185_000,
        "hatch phase 1 window box select (primary drag around both circles)",
        || webview.eval(h1_box),
    );
    schedule_draw_ms(
        start,
        185_500,
        "hatch-phase1-selected cad_status (selection.count must read 2)",
        || webview.eval(draw_status_js("s_h1_select")),
    );
    schedule_draw_ms(start, 186_000, "cad_command HATCH (phase 1)", || {
        webview.eval(draw_command_js("HATCH", "h1_hatch"))
    });
    schedule_draw_ms(
        start,
        186_500,
        "hatch-phase1-active cad_status (tool active, params solid + Normal)",
        || webview.eval(draw_status_js("s_h1_active")),
    );
    schedule_draw_ms(
        start,
        187_000,
        "cad_command CONFIRM (hatch phase 1)",
        || webview.eval(draw_confirm_js("confirm_h1_hatch")),
    );
    schedule_draw_ms(
        start,
        187_500,
        "hatch-phase1-after cad_status (entityCount +1, tool null)",
        || webview.eval(draw_status_js("s_h1_after")),
    );

    // ---- Phase 2: user-defined pattern inside a closed rectangle ----
    schedule_draw_ms(
        start,
        188_000,
        "cad_command RECTANG (hatch phase 2 boundary)",
        || webview.eval(draw_command_js("RECTANG", "h2_rect")),
    );
    let h2_c1 = hatch_click_px_js(P2_RECT.0 .0, P2_RECT.0 .1, "h2_rect_a");
    schedule_draw_ms(
        start,
        188_500,
        "hatch phase 2 rectangle corner A at px (340, 40)",
        || webview.eval(h2_c1),
    );
    let h2_c2 = hatch_click_px_js(P2_RECT.1 .0, P2_RECT.1 .1, "h2_rect_b");
    schedule_draw_ms(
        start,
        189_000,
        "hatch phase 2 rectangle corner B at px (600, 250)",
        || webview.eval(h2_c2),
    );
    schedule_draw_ms(
        start,
        189_500,
        "cad_command CONFIRM (hatch phase 2 rectangle)",
        || webview.eval(draw_confirm_js("confirm_h2_rect")),
    );
    schedule_draw_ms(
        start,
        190_000,
        "hatch-phase2-rect-after cad_status (entityCount +1)",
        || webview.eval(draw_status_js("s_h2_rect_after")),
    );
    let h2_pick = hatch_click_px_js(
        (P2_RECT.0 .0 + P2_RECT.1 .0) / 2.0,
        P2_RECT.0 .1,
        "h2_select",
    );
    schedule_draw_ms(
        start,
        190_500,
        "hatch phase 2 click-select on the rectangle's top edge",
        || webview.eval(h2_pick),
    );
    schedule_draw_ms(
        start,
        191_000,
        "hatch-phase2-selected cad_status (selection.count must read 1)",
        || webview.eval(draw_status_js("s_h2_select")),
    );
    schedule_draw_ms(
        start,
        191_500,
        "cad_set_tool_parameter hatchPatternType=1 (user-defined)",
        || {
            webview.eval(draw_set_parameter_number_js(
                "hatchPatternType",
                1.0,
                "h2_pattern",
            ))
        },
    );
    schedule_draw_ms(
        start,
        192_000,
        "cad_set_tool_parameter hatchAngle=30",
        || webview.eval(draw_set_parameter_number_js("hatchAngle", 30.0, "h2_angle")),
    );
    schedule_draw_ms(
        start,
        192_500,
        "cad_set_tool_parameter hatchSpacing=0.05",
        || {
            webview.eval(draw_set_parameter_number_js(
                "hatchSpacing",
                0.05,
                "h2_spacing",
            ))
        },
    );
    schedule_draw_ms(start, 193_000, "cad_command HATCH (phase 2)", || {
        webview.eval(draw_command_js("HATCH", "h2_hatch"))
    });
    schedule_draw_ms(
        start,
        193_500,
        "hatch-phase2-active cad_status (pattern type 1, angle 30, spacing 0.05)",
        || webview.eval(draw_status_js("s_h2_active")),
    );
    schedule_draw_ms(
        start,
        194_000,
        "cad_command CONFIRM (hatch phase 2)",
        || webview.eval(draw_confirm_js("confirm_h2_hatch")),
    );
    schedule_draw_ms(
        start,
        194_500,
        "hatch-phase2-after cad_status (entityCount +1, tool null)",
        || webview.eval(draw_status_js("s_h2_after")),
    );

    // ---- Phase 3: the phase-1 geometry again, style = 2 (Ignore) ----
    schedule_draw_ms(
        start,
        195_000,
        "cad_set_tool_parameter hatchPatternType=0 (solid again)",
        || {
            webview.eval(draw_set_parameter_number_js(
                "hatchPatternType",
                0.0,
                "h3_pattern",
            ))
        },
    );
    schedule_draw_ms(
        start,
        195_500,
        "cad_set_tool_parameter hatchStyle=2 (Ignore)",
        || webview.eval(draw_set_parameter_number_js("hatchStyle", 2.0, "h3_style")),
    );
    schedule_draw_ms(
        start,
        196_000,
        "cad_command CIRCLE (hatch phase 3 outer)",
        || webview.eval(draw_command_js("CIRCLE", "h3_outer_circle")),
    );
    let h3_oc = hatch_click_px_js(P3_CENTER.0, P3_CENTER.1, "h3_outer_center");
    schedule_draw_ms(
        start,
        196_500,
        "hatch phase 3 outer circle centre click at px (790, 180)",
        || webview.eval(h3_oc),
    );
    let h3_or = hatch_click_px_js(P3_CENTER.0 + P1_OUTER_R, P3_CENTER.1, "h3_outer_radius");
    schedule_draw_ms(
        start,
        197_000,
        "hatch phase 3 outer circle radius click at px (870, 180)",
        || webview.eval(h3_or),
    );
    schedule_draw_ms(
        start,
        197_500,
        "cad_command CONFIRM (hatch phase 3 outer circle)",
        || webview.eval(draw_confirm_js("confirm_h3_outer_circle")),
    );
    schedule_draw_ms(
        start,
        198_000,
        "hatch-phase3-outer-after cad_status (entityCount +1)",
        || webview.eval(draw_status_js("s_h3_outer_after")),
    );
    schedule_draw_ms(
        start,
        198_500,
        "cad_command CIRCLE (hatch phase 3 inner)",
        || webview.eval(draw_command_js("CIRCLE", "h3_inner_circle")),
    );
    let h3_ic = hatch_click_px_js(P3_CENTER.0, P3_CENTER.1, "h3_inner_center");
    schedule_draw_ms(
        start,
        199_000,
        "hatch phase 3 inner circle centre click at px (790, 180)",
        || webview.eval(h3_ic),
    );
    let h3_ir = hatch_click_px_js(P3_CENTER.0 + P1_INNER_R, P3_CENTER.1, "h3_inner_radius");
    schedule_draw_ms(
        start,
        199_500,
        "hatch phase 3 inner circle radius click at px (824, 180)",
        || webview.eval(h3_ir),
    );
    schedule_draw_ms(
        start,
        200_000,
        "cad_command CONFIRM (hatch phase 3 inner circle)",
        || webview.eval(draw_confirm_js("confirm_h3_inner_circle")),
    );
    schedule_draw_ms(
        start,
        200_500,
        "hatch-phase3-inner-after cad_status (entityCount +2 on the pair)",
        || webview.eval(draw_status_js("s_h3_inner_after")),
    );
    let h3_box = hatch_drag_px_js(
        (
            P3_CENTER.0 - P1_OUTER_R - 12.0,
            P3_CENTER.1 - P1_OUTER_R - 12.0,
        ),
        (
            P3_CENTER.0 + P1_OUTER_R + 12.0,
            P3_CENTER.1 + P1_OUTER_R + 12.0,
        ),
        0,
        "h3_box",
    );
    schedule_draw_ms(
        start,
        201_000,
        "hatch phase 3 window box select (primary drag around both circles)",
        || webview.eval(h3_box),
    );
    schedule_draw_ms(
        start,
        201_500,
        "hatch-phase3-selected cad_status (selection.count must read 2)",
        || webview.eval(draw_status_js("s_h3_select")),
    );
    schedule_draw_ms(start, 202_000, "cad_command HATCH (phase 3)", || {
        webview.eval(draw_command_js("HATCH", "h3_hatch"))
    });
    schedule_draw_ms(
        start,
        202_500,
        "hatch-phase3-active cad_status (tool active, style 2 Ignore)",
        || webview.eval(draw_status_js("s_h3_active")),
    );
    schedule_draw_ms(
        start,
        203_000,
        "cad_command CONFIRM (hatch phase 3)",
        || webview.eval(draw_confirm_js("confirm_h3_hatch")),
    );
    schedule_draw_ms(
        start,
        203_500,
        "hatch-phase3-after cad_status (entityCount +1, tool null)",
        || webview.eval(draw_status_js("s_h3_after")),
    );

    // ---- Park the cursor: no click, just move the crosshair out of every
    // measured region (top-left corner, below/left of all hatch geometry). ----
    let park = hatch_click_free_px_js(10.0, 337.0, "hatch_park");
    schedule_draw_ms(
        start,
        204_000,
        "hatch_park click-free pointer move to px (10, 337)",
        || webview.eval(park),
    );

    // ---- Build the hatch report fragment the combined report appends. ----
    schedule_draw_ms(start, 204_500, "hatch summary", || {
        webview.eval(hatch_summary_js())
    });
}
