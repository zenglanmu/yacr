#![allow(unused_imports, unused_macros)]
use super::*;

/// Run the draw evidence sequence relative to driver start:
///
/// * t=10s read the real `cad_status` baseline (`entityCount`, `tool`);
/// * **FILLET geometry** (pair A): t=12s start `LINE`; t=13/14s click the two
///   endpoints of the horizontal; t=15s `CONFIRM`; t=16s read; t=17s start
///   `LINE`; t=18/19s click the two endpoints of the vertical; t=20s `CONFIRM`;
///   t=21s read (`entityCount` +2);
/// * **FILLET**: t=22s `cad_set_tool_parameter filletRadius=0.12`; t=23s start
///   `FILLET`; t=24s read (`tool.params.filletRadius` visible); t=25s click an
///   **empty** point (deliberate miss); t=26s read (refusal in `error`, points
///   unchanged); t=27s pick the horizontal; t=28s read (points = 1); t=29s pick
///   the vertical; t=30s read (points = 2, ready); t=31s `CONFIRM`; t=32s read
///   (`entityCount` +1, `tool` `null`);
/// * **CHAMFER geometry** (pair B): t=33s start `LINE`; t=34/35s click the
///   horizontal endpoints; t=36s `CONFIRM`; t=37s read; t=38s start `LINE`;
///   t=39/40s click the vertical endpoints; t=41s `CONFIRM`; t=42s read
///   (`entityCount` +2);
/// * **CHAMFER**: t=43s set `chamferDistanceA=0.05`; t=44s set
///   `chamferDistanceB=0.05`; t=45s start `CHAMFER`; t=46s read (a/b visible);
///   t=47s pick the horizontal; t=48s read (points = 1); t=49s pick the vertical;
///   t=50s read (points = 2, ready); t=51s `CONFIRM`; t=52s read (`entityCount`
///   +1, `tool` `null`). The FILLET ARC and the CHAMFER LINE are now on screen;
///   the PLINE/POLYGON/POINT/RECTANG phases follow in the t=68..98 span;
/// * **PLINE**: t=68s start `PLINE`; t=69/70/71s click three world points; t=72s
///   read (`points` = 3); t=73s `CONFIRM`; t=74s read (`entityCount` +1);
/// * **POLYGON**: t=76s `cad_set_tool_parameter polygonSides=6`; t=77s start
///   `POLYGON`; t=78s read (`tool.params.sides` = 6); t=79s
///   `cad_set_tool_parameter polygonSides=2` (out of range); t=80s read (refusal
///   in `error`, `sides` still 6); t=81/82s click centre + radius; t=83s read
///   (`points` = 2); t=84s `CONFIRM`; t=85s read (`entityCount` +1, `tool`
///   `null`);
/// * **POINT**: t=87s start `POINT`; t=88s click one world point; t=89s read
///   (`points` = 1); t=90s `CONFIRM`; t=91s read (`entityCount` +1);
/// * **RECTANG**: t=93s start `RECTANG`; t=94/95s click two corners; t=96s read
///   (`points` = 2); t=97s `CONFIRM`; t=98s read (`entityCount` +1);
/// * then the **P4 edit-command phases** (ARRAYRECT / ARRAYPOLAR / ALIGN /
///   STRETCH / EXPLODE) run on a sub-second step (t=100s..135.5s), the **P5c
///   dimension-creation phases** (DIMLINEAR / DIMALIGNED, [`super::super::draw_dimension`])
///   at t=137s..144.5s, the **P5d radial-dimension phases** (DIMRADIUS /
///   DIMDIAMETER / DIMCENTER, [`super::super::draw_dimension_radial`]) at
///   t=145s..163s, the **P5e angular/ordinate phases** (DIMANGULAR /
///   DIMORDINATE, [`super::super::draw_dimension_angular_ordinate`]) at
///   t=163.5s..177.5s, the **P6b hatch phases** (HATCH, [`super::super::draw_hatch`]) at
///   t=178s..204.5s, the **P7c `MLEADER` phase** (arrow + landing picks, the real
///   `cad_set_tool_text` admission, select; [`super::super::draw_mleader`]) at
///   t=206s..212.4s, the **P5f `DIMBASELINE`/`DIMCONTINUE` phases** (linear base,
///   base pick on its dimension line, then 3 measured/chained points,
///   [`super::super::draw_baseline_continue`]) at t=213.2s..235.2s, and the combined
///   report lands at t=236s (P4 phases + report in [`super::super::draw_edit`], which
///   documents the per-step timeline). An external `--capture-at` should land
///   after the park (≈ driver t=235s, i.e. a launch delay of ≈ 243s) so a
///   reviewer sees the arrays, the EXPLODE result, the P5c/P5d/P5e dimensions,
///   the hatch frames, the multileader **and** the P5f chain dimensions.
///
/// Every step is a dispatch only; the **real** outcome is the `cad_status`
/// snapshot read from the host, never a value synthesized here. Pointer
/// positions are computed from the app's own `cad_status.camera` (centre +
/// world-per-logical-pixel) and the live `.native-input` rect.
pub(crate) fn run_draw_evidence(webview: tauri::Webview) {
    let start = Instant::now();

    schedule_draw(&start, 10, "baseline cad_status", || {
        webview.eval(draw_status_js("s_base"))
    });

    // FILLET geometry (pair A): a horizontal and a vertical LINE that cross at
    // (1.5, 0.6). Drawn first, on the otherwise empty canvas.
    schedule_draw(
        &start,
        12,
        "cad_command LINE (fillet pair A horizontal)",
        || webview.eval(draw_start_js("LINE")),
    );
    let a_h1 = draw_click_world_js(0.4, 0.6, "a_h1");
    schedule_draw(&start, 13, "click a_h1 at world (0.4, 0.6)", || {
        webview.eval(a_h1)
    });
    let a_h2 = draw_click_world_js(2.6, 0.6, "a_h2");
    schedule_draw(&start, 14, "click a_h2 at world (2.6, 0.6)", || {
        webview.eval(a_h2)
    });
    schedule_draw(&start, 15, "cad_command CONFIRM (a_h)", || {
        webview.eval(draw_confirm_js("confirm_a_h"))
    });
    schedule_draw(&start, 16, "a_h-after cad_status", || {
        webview.eval(draw_status_js("s_line_a_h_after"))
    });
    schedule_draw(
        &start,
        17,
        "cad_command LINE (fillet pair A vertical)",
        || webview.eval(draw_start_js("LINE")),
    );
    let a_v1 = draw_click_world_js(1.5, 0.2, "a_v1");
    schedule_draw(&start, 18, "click a_v1 at world (1.5, 0.2)", || {
        webview.eval(a_v1)
    });
    let a_v2 = draw_click_world_js(1.5, 0.8, "a_v2");
    schedule_draw(&start, 19, "click a_v2 at world (1.5, 0.8)", || {
        webview.eval(a_v2)
    });
    schedule_draw(&start, 20, "cad_command CONFIRM (a_v)", || {
        webview.eval(draw_confirm_js("confirm_a_v"))
    });
    schedule_draw(&start, 21, "a_v-after cad_status (entityCount +2)", || {
        webview.eval(draw_status_js("s_line_a_v_after"))
    });

    // FILLET: set the radius, prove it is visible, prove an empty-space pick is
    // refused without advancing, then pick the two lines and commit.
    schedule_draw(
        &start,
        22,
        "cad_set_tool_parameter filletRadius=0.12",
        || {
            webview.eval(draw_set_parameter_number_js(
                "filletRadius",
                0.12,
                "fillet_radius",
            ))
        },
    );
    schedule_draw(&start, 23, "cad_command FILLET", || {
        webview.eval(draw_start_js("FILLET"))
    });
    schedule_draw(
        &start,
        24,
        "fillet-active cad_status (radius must read 0.12)",
        || webview.eval(draw_status_js("s_fillet_active")),
    );
    let fillet_miss = draw_click_world_js(2.3, 0.35, "fillet_miss");
    schedule_draw(
        &start,
        25,
        "fillet deliberate miss click at empty world (2.3, 0.35)",
        || webview.eval(fillet_miss),
    );
    schedule_draw(
        &start,
        26,
        "fillet-miss cad_status (refusal + capture must not advance)",
        || webview.eval(draw_status_js("s_fillet_miss")),
    );
    let fillet_pick1 = draw_click_world_js(2.3, 0.6, "fillet_pick1");
    schedule_draw(
        &start,
        27,
        "fillet pick 1 at world (2.3, 0.6) (pair A horizontal)",
        || webview.eval(fillet_pick1),
    );
    schedule_draw(&start, 28, "fillet-pick1 cad_status", || {
        webview.eval(draw_status_js("s_fillet_pick1"))
    });
    let fillet_pick2 = draw_click_world_js(1.5, 0.35, "fillet_pick2");
    schedule_draw(
        &start,
        29,
        "fillet pick 2 at world (1.5, 0.35) (pair A vertical)",
        || webview.eval(fillet_pick2),
    );
    schedule_draw(&start, 30, "fillet-pick2 cad_status", || {
        webview.eval(draw_status_js("s_fillet_pick2"))
    });
    schedule_draw(&start, 31, "cad_command CONFIRM (fillet)", || {
        webview.eval(draw_confirm_js("confirm_fillet"))
    });
    schedule_draw(
        &start,
        32,
        "fillet-after cad_status (entityCount +1)",
        || webview.eval(draw_status_js("s_fillet_after")),
    );

    // CHAMFER geometry (pair B): a second crossing pair, because FILLET trimmed
    // the first. Crosses at (2.3, 0.35).
    schedule_draw(
        &start,
        33,
        "cad_command LINE (chamfer pair B horizontal)",
        || webview.eval(draw_start_js("LINE")),
    );
    let b_h1 = draw_click_world_js(0.6, 0.35, "b_h1");
    schedule_draw(&start, 34, "click b_h1 at world (0.6, 0.35)", || {
        webview.eval(b_h1)
    });
    let b_h2 = draw_click_world_js(2.8, 0.35, "b_h2");
    schedule_draw(&start, 35, "click b_h2 at world (2.8, 0.35)", || {
        webview.eval(b_h2)
    });
    schedule_draw(&start, 36, "cad_command CONFIRM (b_h)", || {
        webview.eval(draw_confirm_js("confirm_b_h"))
    });
    schedule_draw(&start, 37, "b_h-after cad_status", || {
        webview.eval(draw_status_js("s_line_b_h_after"))
    });
    schedule_draw(
        &start,
        38,
        "cad_command LINE (chamfer pair B vertical)",
        || webview.eval(draw_start_js("LINE")),
    );
    let b_v1 = draw_click_world_js(2.3, 0.2, "b_v1");
    schedule_draw(&start, 39, "click b_v1 at world (2.3, 0.2)", || {
        webview.eval(b_v1)
    });
    let b_v2 = draw_click_world_js(2.3, 0.8, "b_v2");
    schedule_draw(&start, 40, "click b_v2 at world (2.3, 0.8)", || {
        webview.eval(b_v2)
    });
    schedule_draw(&start, 41, "cad_command CONFIRM (b_v)", || {
        webview.eval(draw_confirm_js("confirm_b_v"))
    });
    schedule_draw(&start, 42, "b_v-after cad_status (entityCount +2)", || {
        webview.eval(draw_status_js("s_line_b_v_after"))
    });

    // CHAMFER: set the two distances, prove they are visible, pick the two lines
    // and commit.
    schedule_draw(
        &start,
        43,
        "cad_set_tool_parameter chamferDistanceA=0.05",
        || {
            webview.eval(draw_set_parameter_number_js(
                "chamferDistanceA",
                0.05,
                "chamfer_a",
            ))
        },
    );
    schedule_draw(
        &start,
        44,
        "cad_set_tool_parameter chamferDistanceB=0.05",
        || {
            webview.eval(draw_set_parameter_number_js(
                "chamferDistanceB",
                0.05,
                "chamfer_b",
            ))
        },
    );
    schedule_draw(&start, 45, "cad_command CHAMFER", || {
        webview.eval(draw_start_js("CHAMFER"))
    });
    schedule_draw(
        &start,
        46,
        "chamfer-active cad_status (a/b must read 0.05)",
        || webview.eval(draw_status_js("s_chamfer_active")),
    );
    let chamfer_pick1 = draw_click_world_js(2.5, 0.35, "chamfer_pick1");
    schedule_draw(
        &start,
        47,
        "chamfer pick 1 at world (2.5, 0.35) (pair B horizontal)",
        || webview.eval(chamfer_pick1),
    );
    schedule_draw(&start, 48, "chamfer-pick1 cad_status", || {
        webview.eval(draw_status_js("s_chamfer_pick1"))
    });
    let chamfer_pick2 = draw_click_world_js(2.3, 0.28, "chamfer_pick2");
    schedule_draw(
        &start,
        49,
        "chamfer pick 2 at world (2.3, 0.28) (pair B vertical)",
        || webview.eval(chamfer_pick2),
    );
    schedule_draw(&start, 50, "chamfer-pick2 cad_status", || {
        webview.eval(draw_status_js("s_chamfer_pick2"))
    });
    schedule_draw(&start, 51, "cad_command CONFIRM (chamfer)", || {
        webview.eval(draw_confirm_js("confirm_chamfer"))
    });
    schedule_draw(
        &start,
        52,
        "chamfer-after cad_status (entityCount +1)",
        || webview.eval(draw_status_js("s_chamfer_after")),
    );
    // The FILLET ARC and CHAMFER LINE are now on screen; the PLINE/POLYGON/
    // POINT/RECTANG phases follow, then the P4 edit-command phases in
    // `super::super::draw_edit`. The recommended external `--capture-at` lands after
    // those P4 phases so the arrays and the EXPLODE result are on screen.

    // PLINE: three points + CONFIRM.
    schedule_draw(&start, 68, "cad_command PLINE", || {
        webview.eval(draw_start_js("PLINE"))
    });
    let pline_a = draw_click_world_js(0.4, 0.3, "pline_a");
    schedule_draw(&start, 69, "pline click A at world (0.4, 0.3)", || {
        webview.eval(pline_a)
    });
    let pline_b = draw_click_world_js(1.5, 0.8, "pline_b");
    schedule_draw(&start, 70, "pline click B at world (1.5, 0.8)", || {
        webview.eval(pline_b)
    });
    let pline_c = draw_click_world_js(2.6, 0.3, "pline_c");
    schedule_draw(&start, 71, "pline click C at world (2.6, 0.3)", || {
        webview.eval(pline_c)
    });
    schedule_draw(&start, 72, "pline-points cad_status", || {
        webview.eval(draw_status_js("s_pline_points"))
    });
    schedule_draw(&start, 73, "cad_command CONFIRM (pline)", || {
        webview.eval(draw_confirm_js("confirm_pline"))
    });
    schedule_draw(&start, 74, "pline-after cad_status", || {
        webview.eval(draw_status_js("s_pline_after"))
    });

    // POLYGON: set a non-default side count through the general IPC, prove it is
    // visible, prove an out-of-range value is refused without changing it, then
    // commit.
    schedule_draw(&start, 76, "cad_set_tool_parameter polygonSides=6", || {
        webview.eval(draw_set_parameter_number_js("polygonSides", 6.0, "sides_6"))
    });
    schedule_draw(&start, 77, "cad_command POLYGON", || {
        webview.eval(draw_start_js("POLYGON"))
    });
    schedule_draw(
        &start,
        78,
        "polygon-active cad_status (sides must read 6)",
        || webview.eval(draw_status_js("s_polygon_active")),
    );
    schedule_draw(
        &start,
        79,
        "cad_set_tool_parameter polygonSides=2 (out of range)",
        || webview.eval(draw_set_parameter_number_js("polygonSides", 2.0, "sides_2")),
    );
    schedule_draw(
        &start,
        80,
        "polygon-bad-sides cad_status (refusal + unchanged value)",
        || webview.eval(draw_status_js("s_polygon_bad")),
    );
    let poly_c = draw_click_world_js(1.5, 0.4, "polygon_center");
    schedule_draw(
        &start,
        81,
        "polygon centre click at world (1.5, 0.4)",
        || webview.eval(poly_c),
    );
    let poly_r = draw_click_world_js(2.1, 0.4, "polygon_radius");
    schedule_draw(
        &start,
        82,
        "polygon radius click at world (2.1, 0.4)",
        || webview.eval(poly_r),
    );
    schedule_draw(&start, 83, "polygon-points cad_status", || {
        webview.eval(draw_status_js("s_polygon_points"))
    });
    schedule_draw(&start, 84, "cad_command CONFIRM (polygon)", || {
        webview.eval(draw_confirm_js("confirm_polygon"))
    });
    schedule_draw(&start, 85, "polygon-after cad_status", || {
        webview.eval(draw_status_js("s_polygon_after"))
    });

    // POINT: one point + CONFIRM.
    schedule_draw(&start, 87, "cad_command POINT", || {
        webview.eval(draw_start_js("POINT"))
    });
    let point_a = draw_click_world_js(2.4, 0.7, "point");
    schedule_draw(&start, 88, "point click at world (2.4, 0.7)", || {
        webview.eval(point_a)
    });
    schedule_draw(&start, 89, "point-points cad_status", || {
        webview.eval(draw_status_js("s_point_points"))
    });
    schedule_draw(&start, 90, "cad_command CONFIRM (point)", || {
        webview.eval(draw_confirm_js("confirm_point"))
    });
    schedule_draw(&start, 91, "point-after cad_status", || {
        webview.eval(draw_status_js("s_point_after"))
    });

    // RECTANG: same funnel, one more `entityCount` delta.
    schedule_draw(&start, 93, "cad_command RECTANG", || {
        webview.eval(draw_start_js("RECTANG"))
    });
    let rect_a = draw_click_world_js(0.3, 0.2, "rectang_a");
    schedule_draw(&start, 94, "rectang click A at world (0.3, 0.2)", || {
        webview.eval(rect_a)
    });
    let rect_b = draw_click_world_js(1.1, 0.7, "rectang_b");
    schedule_draw(&start, 95, "rectang click B at world (1.1, 0.7)", || {
        webview.eval(rect_b)
    });
    schedule_draw(&start, 96, "rectang-points cad_status", || {
        webview.eval(draw_status_js("s_rectang_points"))
    });
    schedule_draw(&start, 97, "cad_command CONFIRM (rectang)", || {
        webview.eval(draw_confirm_js("confirm_rectang"))
    });
    schedule_draw(&start, 98, "rectang-after cad_status", || {
        webview.eval(draw_status_js("s_rectang_after"))
    });

    // P4 edit-command phases (ARRAYRECT / ARRAYPOLAR / ALIGN / STRETCH / EXPLODE)
    // run after the drawing phases above, then the P5c dimension-creation phases
    // (DIMLINEAR / DIMALIGNED), the P5d radial-dimension phases (DIMRADIUS /
    // DIMDIAMETER / DIMCENTER), the P5e angular/ordinate phases, the P6b hatch
    // phases, the P7c MLEADER phase and the P5f DIMBASELINE/DIMCONTINUE phases,
    // followed by the single-line report. They are sub-second-stepped
    // (`schedule_draw_ms`) so the whole pass finishes inside the bounded evidence
    // timeout; see [`super::super::draw_edit`], [`super::super::draw_dimension`],
    // [`super::super::draw_dimension_radial`], [`super::super::draw_hatch`],
    // [`super::super::draw_mleader`] and [`super::super::draw_baseline_continue`].
    super::super::draw_edit::schedule_draw_edit_phases(&webview, &start);
    super::super::draw_dimension::schedule_dimension_phases(&webview, &start);
    super::super::draw_dimension_radial::schedule_radial_dimension_phases(&webview, &start);
    super::super::draw_dimension_angular_ordinate::schedule_angular_ordinate_phases(
        &webview, &start,
    );
    super::super::draw_hatch::schedule_hatch_phases(&webview, &start);
    super::super::draw_mleader::schedule_mleader_phases(&webview, &start);
    super::super::draw_baseline_continue::schedule_baseline_continue_phases(&webview, &start);
    super::super::draw_edit::schedule_draw_report(&webview, &start);
}
