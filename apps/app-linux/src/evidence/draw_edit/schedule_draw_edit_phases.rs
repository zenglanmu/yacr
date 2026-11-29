#![allow(unused_imports, unused_macros)]
use super::*;

/// Schedule the P4 edit-command phases relative to the driver start (seconds ×
/// 1000 ms), in the task's order: ARRAYRECT, ARRAYPOLAR, ALIGN, STRETCH, EXPLODE.
///
/// The phases start at t=100 s (after the drawing phases) and step every 500 ms so
/// the whole pass, including the final report at t=137 s, fits inside the bounded
/// evidence timeout. Each phase reads the real `cad_status` before and after its
/// commit; a dispatch that merely posts is not a pass.
///
/// Source geometry is placed in free regions of the visible extent (camera centre
/// (1.5, 0.5), ~0.005032 world/logical-pixel; the fixture is four parallel
/// vertical LINEs at x = 0, 1, 2, 3 spanning y = 0..1): the array sources at
/// y = 1.05 (above the fixture tops), and the ALIGN/STRETCH/EXPLODE geometry in
/// the y = 0.05..0.15 band between the fixture verticals.
pub(crate) fn schedule_draw_edit_phases(webview: &tauri::Webview, start: &Instant) {
    // ---- ARRAYRECT: one selected entity -> 2×3 grid (+5 copies) ----
    schedule_draw_ms(
        start,
        100_000,
        "cad_command LINE (arrayrect source)",
        || webview.eval(draw_command_js("LINE", "arr_line")),
    );
    let arr_a = draw_click_world_js(0.4, 1.05, "arr_src_a");
    schedule_draw_ms(
        start,
        100_500,
        "arrayrect source click A at world (0.4, 1.05)",
        || webview.eval(arr_a),
    );
    let arr_b = draw_click_world_js(0.7, 1.05, "arr_src_b");
    schedule_draw_ms(
        start,
        101_000,
        "arrayrect source click B at world (0.7, 1.05)",
        || webview.eval(arr_b),
    );
    schedule_draw_ms(
        start,
        101_500,
        "cad_command CONFIRM (arrayrect source)",
        || webview.eval(draw_confirm_js("confirm_arr_src")),
    );
    schedule_draw_ms(start, 102_000, "arrayrect-source-after cad_status", || {
        webview.eval(draw_status_js("s_arr_src_after"))
    });
    let arr_sel = draw_click_world_js(0.55, 1.05, "arr_select");
    schedule_draw_ms(
        start,
        102_500,
        "arrayrect click-select at world (0.55, 1.05)",
        || webview.eval(arr_sel),
    );
    schedule_draw_ms(start, 103_000, "arrayrect-selected cad_status", || {
        webview.eval(draw_status_js("s_arr_select"))
    });
    schedule_draw_ms(start, 103_500, "cad_set_tool_parameter arrayRows=2", || {
        webview.eval(draw_set_parameter_number_js("arrayRows", 2.0, "arr_rows"))
    });
    schedule_draw_ms(
        start,
        104_000,
        "cad_set_tool_parameter arrayColumns=3",
        || {
            webview.eval(draw_set_parameter_number_js(
                "arrayColumns",
                3.0,
                "arr_cols",
            ))
        },
    );
    schedule_draw_ms(
        start,
        104_500,
        "cad_set_tool_parameter arrayRowSpacing=0.25",
        || {
            webview.eval(draw_set_parameter_number_js(
                "arrayRowSpacing",
                0.25,
                "arr_row_sp",
            ))
        },
    );
    schedule_draw_ms(
        start,
        105_000,
        "cad_set_tool_parameter arrayColumnSpacing=0.3",
        || {
            webview.eval(draw_set_parameter_number_js(
                "arrayColumnSpacing",
                0.3,
                "arr_col_sp",
            ))
        },
    );
    schedule_draw_ms(start, 105_500, "cad_command ARRAYRECT", || {
        webview.eval(draw_command_js("ARRAYRECT", "arrayrect"))
    });
    schedule_draw_ms(start, 106_000, "arrayrect-active cad_status", || {
        webview.eval(draw_status_js("s_arrayrect_active"))
    });
    schedule_draw_ms(start, 106_500, "cad_command CONFIRM (arrayrect)", || {
        webview.eval(draw_confirm_js("confirm_arrayrect"))
    });
    schedule_draw_ms(start, 107_000, "arrayrect-after cad_status", || {
        webview.eval(draw_status_js("s_arrayrect_after"))
    });

    // ---- ARRAYPOLAR: one selected entity around a captured centre (+3) ----
    schedule_draw_ms(
        start,
        108_000,
        "cad_command LINE (arraypolar source)",
        || webview.eval(draw_command_js("LINE", "pol_line")),
    );
    let pol_a = draw_click_world_js(2.6, 1.05, "pol_src_a");
    schedule_draw_ms(
        start,
        108_500,
        "arraypolar source click A at world (2.6, 1.05)",
        || webview.eval(pol_a),
    );
    let pol_b = draw_click_world_js(2.9, 1.05, "pol_src_b");
    schedule_draw_ms(
        start,
        109_000,
        "arraypolar source click B at world (2.9, 1.05)",
        || webview.eval(pol_b),
    );
    schedule_draw_ms(
        start,
        109_500,
        "cad_command CONFIRM (arraypolar source)",
        || webview.eval(draw_confirm_js("confirm_pol_src")),
    );
    schedule_draw_ms(start, 110_000, "arraypolar-source-after cad_status", || {
        webview.eval(draw_status_js("s_pol_src_after"))
    });
    let pol_sel = draw_click_world_js(2.75, 1.05, "pol_select");
    schedule_draw_ms(
        start,
        110_500,
        "arraypolar click-select at world (2.75, 1.05)",
        || webview.eval(pol_sel),
    );
    schedule_draw_ms(start, 111_000, "arraypolar-selected cad_status", || {
        webview.eval(draw_status_js("s_pol_select"))
    });
    schedule_draw_ms(
        start,
        111_500,
        "cad_set_tool_parameter arrayItems=4",
        || webview.eval(draw_set_parameter_number_js("arrayItems", 4.0, "pol_items")),
    );
    schedule_draw_ms(start, 112_000, "cad_command ARRAYPOLAR", || {
        webview.eval(draw_command_js("ARRAYPOLAR", "arraypolar"))
    });
    schedule_draw_ms(start, 112_500, "arraypolar-active cad_status", || {
        webview.eval(draw_status_js("s_arraypolar_active"))
    });
    let polar_center = draw_click_world_js(2.6, 0.75, "polar_center");
    schedule_draw_ms(
        start,
        113_000,
        "arraypolar centre click at world (2.6, 0.75)",
        || webview.eval(polar_center),
    );
    schedule_draw_ms(start, 113_500, "arraypolar-points cad_status", || {
        webview.eval(draw_status_js("s_arraypolar_points"))
    });
    schedule_draw_ms(start, 114_000, "cad_command CONFIRM (arraypolar)", || {
        webview.eval(draw_confirm_js("confirm_arraypolar"))
    });
    schedule_draw_ms(start, 114_500, "arraypolar-after cad_status", || {
        webview.eval(draw_status_js("s_arraypolar_after"))
    });

    // ---- ALIGN: four captured points, in-place (count unchanged) ----
    schedule_draw_ms(start, 115_500, "cad_command LINE (align source)", || {
        webview.eval(draw_command_js("LINE", "align_line"))
    });
    let align_a = draw_click_world_js(0.3, 0.05, "align_src_a");
    schedule_draw_ms(
        start,
        116_000,
        "align source click A at world (0.3, 0.05)",
        || webview.eval(align_a),
    );
    let align_b = draw_click_world_js(0.7, 0.05, "align_src_b");
    schedule_draw_ms(
        start,
        116_500,
        "align source click B at world (0.7, 0.05)",
        || webview.eval(align_b),
    );
    schedule_draw_ms(start, 117_000, "cad_command CONFIRM (align source)", || {
        webview.eval(draw_confirm_js("confirm_align_src"))
    });
    schedule_draw_ms(start, 117_500, "align-source-after cad_status", || {
        webview.eval(draw_status_js("s_align_src_after"))
    });
    let align_sel = draw_click_world_js(0.5, 0.05, "align_select");
    schedule_draw_ms(
        start,
        118_000,
        "align click-select at world (0.5, 0.05)",
        || webview.eval(align_sel),
    );
    schedule_draw_ms(start, 118_500, "align-selected cad_status", || {
        webview.eval(draw_status_js("s_align_select"))
    });
    schedule_draw_ms(start, 119_000, "cad_command ALIGN", || {
        webview.eval(draw_command_js("ALIGN", "align"))
    });
    schedule_draw_ms(
        start,
        119_500,
        "align-active cad_status (alignScale false)",
        || webview.eval(draw_status_js("s_align_active")),
    );
    let align_s1 = draw_click_world_js(0.5, 0.05, "align_s1");
    schedule_draw_ms(
        start,
        120_000,
        "align source1 click at world (0.5, 0.05)",
        || webview.eval(align_s1),
    );
    let align_d1 = draw_click_world_js(0.5, 0.25, "align_d1");
    schedule_draw_ms(
        start,
        120_500,
        "align dest1 click at world (0.5, 0.25)",
        || webview.eval(align_d1),
    );
    let align_s2 = draw_click_world_js(0.7, 0.05, "align_s2");
    schedule_draw_ms(
        start,
        121_000,
        "align source2 click at world (0.7, 0.05)",
        || webview.eval(align_s2),
    );
    let align_d2 = draw_click_world_js(0.7, 0.25, "align_d2");
    schedule_draw_ms(
        start,
        121_500,
        "align dest2 click at world (0.7, 0.25)",
        || webview.eval(align_d2),
    );
    schedule_draw_ms(start, 122_000, "align-points cad_status", || {
        webview.eval(draw_status_js("s_align_points"))
    });
    schedule_draw_ms(start, 122_500, "cad_command CONFIRM (align)", || {
        webview.eval(draw_confirm_js("confirm_align"))
    });
    schedule_draw_ms(
        start,
        123_000,
        "align-after cad_status (count unchanged)",
        || webview.eval(draw_status_js("s_align_after")),
    );

    // ---- STRETCH: crossing window on one endpoint, in-place (count unchanged) ----
    schedule_draw_ms(start, 124_000, "cad_command LINE (stretch source)", || {
        webview.eval(draw_command_js("LINE", "stretch_line"))
    });
    let st_a = draw_click_world_js(1.4, 0.05, "stretch_src_a");
    schedule_draw_ms(
        start,
        124_500,
        "stretch source click A at world (1.4, 0.05)",
        || webview.eval(st_a),
    );
    let st_b = draw_click_world_js(1.8, 0.05, "stretch_src_b");
    schedule_draw_ms(
        start,
        125_000,
        "stretch source click B at world (1.8, 0.05)",
        || webview.eval(st_b),
    );
    schedule_draw_ms(
        start,
        125_500,
        "cad_command CONFIRM (stretch source)",
        || webview.eval(draw_confirm_js("confirm_stretch_src")),
    );
    schedule_draw_ms(start, 126_000, "stretch-source-after cad_status", || {
        webview.eval(draw_status_js("s_stretch_src_after"))
    });
    schedule_draw_ms(start, 126_500, "cad_command STRETCH", || {
        webview.eval(draw_command_js("STRETCH", "stretch"))
    });
    schedule_draw_ms(start, 127_000, "stretch-active cad_status", || {
        webview.eval(draw_status_js("s_stretch_active"))
    });
    let st_w1 = draw_click_world_js(1.3, -0.05, "stretch_w1");
    schedule_draw_ms(
        start,
        127_500,
        "stretch window corner 1 at world (1.3, -0.05)",
        || webview.eval(st_w1),
    );
    let st_w2 = draw_click_world_js(1.55, 0.15, "stretch_w2");
    schedule_draw_ms(
        start,
        128_000,
        "stretch window corner 2 at world (1.55, 0.15)",
        || webview.eval(st_w2),
    );
    let st_base = draw_click_world_js(1.4, 0.05, "stretch_base");
    schedule_draw_ms(
        start,
        128_500,
        "stretch base click at world (1.4, 0.05)",
        || webview.eval(st_base),
    );
    let st_delta = draw_click_world_js(1.4, 0.25, "stretch_delta");
    schedule_draw_ms(
        start,
        129_000,
        "stretch displacement click at world (1.4, 0.25)",
        || webview.eval(st_delta),
    );
    schedule_draw_ms(start, 129_500, "stretch-points cad_status", || {
        webview.eval(draw_status_js("s_stretch_points"))
    });
    schedule_draw_ms(start, 130_000, "cad_command CONFIRM (stretch)", || {
        webview.eval(draw_confirm_js("confirm_stretch"))
    });
    schedule_draw_ms(
        start,
        130_500,
        "stretch-after cad_status (count unchanged)",
        || webview.eval(draw_status_js("s_stretch_after")),
    );

    // ---- EXPLODE: closed polyline -> four LINEs (+3) ----
    schedule_draw_ms(
        start,
        131_500,
        "cad_command RECTANG (explode source)",
        || webview.eval(draw_command_js("RECTANG", "explode_rect")),
    );
    let ex_a = draw_click_world_js(2.3, 0.05, "explode_rect_a");
    schedule_draw_ms(
        start,
        132_000,
        "explode rect corner A at world (2.3, 0.05)",
        || webview.eval(ex_a),
    );
    let ex_b = draw_click_world_js(2.7, 0.15, "explode_rect_b");
    schedule_draw_ms(
        start,
        132_500,
        "explode rect corner B at world (2.7, 0.15)",
        || webview.eval(ex_b),
    );
    schedule_draw_ms(
        start,
        133_000,
        "cad_command CONFIRM (explode source)",
        || webview.eval(draw_confirm_js("confirm_explode_rect")),
    );
    schedule_draw_ms(start, 133_500, "explode-source-after cad_status", || {
        webview.eval(draw_status_js("s_explode_src_after"))
    });
    let ex_sel = draw_click_world_js(2.5, 0.05, "explode_select");
    schedule_draw_ms(
        start,
        134_000,
        "explode click-select at world (2.5, 0.05)",
        || webview.eval(ex_sel),
    );
    schedule_draw_ms(start, 134_500, "explode-selected cad_status", || {
        webview.eval(draw_status_js("s_explode_select"))
    });
    schedule_draw_ms(start, 135_000, "cad_command EXPLODE", || {
        webview.eval(draw_command_js("EXPLODE", "explode"))
    });
    schedule_draw_ms(start, 135_500, "explode-after cad_status", || {
        webview.eval(draw_status_js("s_explode_after"))
    });
}
