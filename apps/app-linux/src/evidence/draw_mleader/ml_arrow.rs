#![allow(unused_imports, unused_macros)]
use super::*;

/// Arrowhead pick, in nominal logical px: the bottom of the clear corridor
/// between the ring (ends x ≈ 221) and the hatch (starts x ≈ 339), above both
/// full-width horizontal strokes (y ≈ 269.5 and y ≈ 291.5).
pub(crate) const ML_ARROW: (f64, f64) = (270.0, 240.0);
/// Landing (content connection) pick, in nominal logical px: 150 px above the
/// arrow and 15 px to its left, so the leader is slanted and the derived dogleg
/// forms a visible elbow instead of continuing the leader line. The dogleg start
/// is derived from it by the pinned style, so it is not a third pick.
pub(crate) const ML_LANDING: (f64, f64) = (255.0, 90.0);
/// Select click at the midpoint of the **displayed** arrow→dogleg segment
/// (`arrow → landing − dogleg_length`), the one point on the leader with no
/// coincident stroke: 41 px from the hatch border, 78 px from the ring.
pub(crate) const ML_SELECT: (f64, f64) = (298.0, 165.0);
/// Click-free pointer park so the viewport-spanning crosshair leaves the leader.
pub(crate) const ML_PARK: (f64, f64) = (10.0, 337.0);
/// The terminal annotation string: short, ASCII, four glyphs (≈ 82 px wide) so
/// the centred text stays 43 px clear of the hatch border. It renders one text
/// height **above** the landing point (attachment `2` + `TextAlignV::Top`).
pub(crate) const ML_TEXT: &str = "LEAD";
/// Schedule the P7c `MLEADER` phase relative to the driver start.
///
/// It starts at driver t=206 s (after the P6b hatch phases, which end at
/// t=204.5 s) and steps every 400–600 ms; the combined report is scheduled after
/// it at t=236 s (see [`super::super::draw_edit::schedule_draw_report`]). Every step
/// reads the real `cad_status`; a dispatch that merely posts is not a pass.
///
/// The timeline:
/// * t=206 s: `cad_command MLEADER`, then a status read (tool active,
///   `points = 0`, `awaiting_text = false`) and a gate that aborts the phase if
///   the real selector did not start;
/// * t=207.2 s..208 s: arrowhead pick at px (270, 240), read `points = 1`, gate;
/// * t=208.4 s..209.2 s: landing pick at px (255, 90), read `points = 2` and
///   `awaiting_text = true` (`ready` false), gate;
/// * t=209.6 s..210.6 s: submit `LEAD` through `cad_set_tool_text`, read
///   `entityCount` (**+1**), `tool` `null`, `awaiting_text` `false`, `error`
///   `null`, gate;
/// * t=211 s..211.8 s: click-select at px (298, 165), read `selection.count` and
///   the real property rows, gate;
/// * t=212 s: click-free pointer move to (10, 337) so the viewport-spanning
///   crosshair is parked outside the leader;
/// * t=212.4 s: build `window.__yacr_mleader_summary`, which the combined report
///   appends as the `mleader_*`/`ml_*`/`s_ml_*` fields.
pub(crate) fn schedule_mleader_phases(webview: &tauri::Webview, start: &Instant) {
    // ---- Start the real selector and prove it is active ----
    schedule_draw_ms(start, 206_000, "cad_command MLEADER", || {
        webview.eval(draw_command_js("MLEADER", "ml_start"))
    });
    schedule_draw_ms(
        start,
        206_400,
        "mleader-start cad_status (tool draw.mleader, points 0, not awaiting text)",
        || webview.eval(ml_status_js("s_ml_start")),
    );
    // The gate checks the authoritative state, not the ack: `cad_command`'s
    // `{accepted:true}` means "queued", and a promise that resolves a few
    // milliseconds late must not abort a run that actually started. The ack is
    // still reported in the summary.
    let gate_start = ml_expect_js(
        "ml_gate_start",
        &[
            ("s_ml_start_done", "true"),
            ("s_ml_start_tool", "'draw.mleader'"),
            ("s_ml_start_points", "0"),
            ("s_ml_start_awaiting", "false"),
        ],
    );
    schedule_draw_ms(
        start,
        206_800,
        "mleader-start gate (aborts the phase if the selector did not start)",
        || webview.eval(gate_start),
    );

    // ---- Arrowhead pick ----
    let arrow = ml_click_px_js(ML_ARROW.0, ML_ARROW.1, "ml_arrow");
    schedule_draw_ms(
        start,
        207_200,
        "mleader arrowhead click at px (270, 240)",
        || webview.eval(arrow),
    );
    schedule_draw_ms(
        start,
        207_600,
        "mleader-arrow cad_status (points 1, still not awaiting text)",
        || webview.eval(ml_status_js("s_ml_arrow")),
    );
    let gate_arrow = ml_expect_js(
        "ml_gate_arrow",
        &[
            ("ml_arrow_dispatched", "true"),
            ("s_ml_arrow_done", "true"),
            ("s_ml_arrow_points", "1"),
        ],
    );
    schedule_draw_ms(
        start,
        208_000,
        "mleader-arrow gate (aborts if the arrowhead point was not captured)",
        || webview.eval(gate_arrow),
    );

    // ---- Landing pick: the point complement is complete, the text prompt opens ----
    let landing = ml_click_px_js(ML_LANDING.0, ML_LANDING.1, "ml_landing");
    schedule_draw_ms(
        start,
        208_400,
        "mleader landing click at px (255, 90)",
        || webview.eval(landing),
    );
    schedule_draw_ms(
        start,
        208_800,
        "mleader-landing cad_status (points 2, awaiting_text true, ready false)",
        || webview.eval(ml_status_js("s_ml_landing")),
    );
    let gate_landing = ml_expect_js(
        "ml_gate_landing",
        &[
            ("ml_landing_dispatched", "true"),
            ("s_ml_landing_done", "true"),
            ("s_ml_landing_points", "2"),
            ("s_ml_landing_awaiting", "true"),
        ],
    );
    schedule_draw_ms(
        start,
        209_200,
        "mleader-landing gate (aborts unless the text prompt is open)",
        || webview.eval(gate_landing),
    );

    // ---- Terminal text through the real IPC admission ----
    let text = ml_text_js(ML_TEXT, "ml_text");
    schedule_draw_ms(
        start,
        209_600,
        "cad_set_tool_text 'LEAD' (real IPC; admit_tool_text into cad_tool_texts)",
        || webview.eval(text),
    );
    schedule_draw_ms(
        start,
        210_200,
        "mleader-after cad_status (entityCount +1, tool null, awaiting_text false)",
        || webview.eval(ml_status_js("s_ml_text")),
    );
    // Same discipline as the start gate: the admission ack is reported, but the
    // pass criterion is the authoritative outcome (completion, delta, error), so
    // a late-resolving ack cannot abort a command that really completed.
    let gate_text = ml_expect_js(
        "ml_gate_text",
        &[
            ("s_ml_text_done", "true"),
            ("s_ml_text_tool", "null"),
            ("s_ml_text_awaiting", "false"),
            ("s_ml_text_error", "null"),
            ("s_ml_text_delta_from_start", "1"),
        ],
    );
    schedule_draw_ms(
        start,
        210_600,
        "mleader-after gate (delta 1, tool cleared, awaiting_text cleared, no error)",
        || webview.eval(gate_text),
    );

    // ---- Select the new entity and read its real property rows ----
    let select = ml_click_px_js(ML_SELECT.0, ML_SELECT.1, "ml_select");
    schedule_draw_ms(
        start,
        211_000,
        "mleader select click on its own ink at px (298, 165)",
        || webview.eval(select),
    );
    schedule_draw_ms(
        start,
        211_400,
        "mleader-selected cad_status (selection.count 1, rows are the real projection)",
        || webview.eval(ml_status_js("s_ml_select")),
    );
    let gate_select = ml_expect_js(
        "ml_gate_select",
        &[
            ("ml_select_dispatched", "true"),
            ("s_ml_select_done", "true"),
            ("s_ml_select_selection", "1"),
        ],
    );
    schedule_draw_ms(
        start,
        211_800,
        "mleader-select gate (aborts unless exactly the new leader is selected)",
        || webview.eval(gate_select),
    );

    // ---- Park the crosshair outside the leader, then build the report fragment ----
    let park = ml_move_px_js(ML_PARK.0, ML_PARK.1, "ml_park");
    schedule_draw_ms(
        start,
        212_000,
        "mleader click-free pointer move to px (10, 337)",
        || webview.eval(park),
    );
    schedule_draw_ms(start, 212_400, "mleader summary fragment", || {
        webview.eval(ml_summary_js())
    });
}
/// Build the named status read for this phase (`s_ml_start`, ...).
///
/// Unlike [`super::super::draw::draw_status_js`] this read also records
/// `awaiting_text` and the single-selection property rows, and derives the real
/// `entityCount` delta against the phase's own baseline — the three fields this
/// phase's pass criterion needs.
pub(crate) fn ml_status_js(name: &str) -> String {
    ML_STATUS_TEMPLATE.replace("__NAME__", name)
}
/// Build one synthetic click at a **logical-pixel** position on the CAD surface.
///
/// Same diagnostics as the hatch click (`*_frac`, `*_px`, `*_dispatched`,
/// `*_failed`, `d.clicks`); the position is scaled from the nominal surface onto
/// the live `.native-input` rect. Synthetic, **not a real mouse**.
pub(crate) fn ml_click_px_js(x: f64, y: f64, label: &str) -> String {
    ML_CLICK_TEMPLATE
        .replace("__X__", &x.to_string())
        .replace("__Y__", &y.to_string())
        .replace("__LABEL__", label)
}
/// Build a click-free pointer move at a **logical-pixel** position.
///
/// Only `pointermove` is dispatched: no press, no release, no selection change.
/// Used to park the renderer's viewport-spanning crosshair away from the leader.
pub(crate) fn ml_move_px_js(x: f64, y: f64, label: &str) -> String {
    ML_MOVE_TEMPLATE
        .replace("__X__", &x.to_string())
        .replace("__Y__", &y.to_string())
        .replace("__LABEL__", label)
}
/// Build the terminal-text submission through the real `cad_set_tool_text` IPC.
///
/// The host command calls `admit_tool_text` on the shared `cad_tool_texts`
/// queue; the owner tick drains it into `CadSession::set_tool_text`, which is the
/// only authority on "is a tool awaiting text". `{accepted:true}` is admission
/// only; the outcome is read back from `cad_status`.
pub(crate) fn ml_text_js(text: &str, label: &str) -> String {
    ML_TEXT_TEMPLATE
        .replace("__TEXT__", text)
        .replace("__LABEL__", label)
}
/// Build the phase summary script (the combined report appends its fragment).
pub(crate) fn ml_summary_js() -> String {
    ML_SUMMARY_TEMPLATE.to_string()
}
/// Build one expectation gate over the recorded reads.
///
/// `checks` are `(recorded key, JS literal expected value)` pairs compared with
/// `!==` against `window.__yacr_draw[key]`. The first mismatch sets
/// `mleader_abort` and logs the reason immediately; every later dispatch step
/// checks that flag and skips. This is how the driver stops instead of
/// continuing as if a failed step had worked.
pub(crate) fn ml_expect_js(label: &str, checks: &[(&str, &str)]) -> String {
    let list = checks
        .iter()
        .map(|(key, value)| format!("['{key}', {value}]"))
        .collect::<Vec<_>>()
        .join(",");
    ML_EXPECT_TEMPLATE
        .replace("__LABEL__", label)
        .replace("__CHECKS__", &list)
}
/// Read the real `cad_status` and record the fields this phase compares.
///
/// `*_delta_from_start` is only a number when both `entityCount` reads exist; a
/// missing side leaves it `null` (reported as `-`), never a fabricated zero.
pub(crate) const ML_STATUS_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw = window.__yacr_draw || {};
  var name = '__NAME__';
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      d[name + '_failed'] = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_status').then(function (s) {
      d[name + '_done'] = true;
      d[name + '_count'] = s.entityCount;
      d[name + '_tool'] = s.tool ? s.tool.key : null;
      d[name + '_points'] = s.tool ? s.tool.points : -1;
      d[name + '_ready'] = s.tool ? !!s.tool.ready : false;
      d[name + '_awaiting'] = s.tool ? !!s.tool.awaiting_text : false;
      d[name + '_selection'] = s.selection ? s.selection.count : null;
      d[name + '_rows'] = (s.selection && s.selection.rows)
        ? s.selection.rows.map(function (r) { return String(r.key) + ':' + String(r.value); })
        : [];
      d[name + '_error'] = s.error;
      d[name + '_delta_from_start'] =
        (typeof d.s_ml_start_count === 'number' && typeof s.entityCount === 'number')
          ? (s.entityCount - d.s_ml_start_count)
          : null;
      if (s.camera && s.camera.center && s.camera.center.length === 2) {
        d[name + '_camera'] = [s.camera.center[0], s.camera.center[1], s.camera.scale];
      }
    }).catch(function (err) { d[name + '_failed'] = String(err); });
    return name + '-dispatched';
  } catch (err) {
    try { d[name + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// One synthetic click at a logical-pixel position, skipped once the phase has
/// aborted. Synthetic, **not a real mouse**.
pub(crate) const ML_CLICK_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw = window.__yacr_draw || {};
  var label = '__LABEL__';
  if (d.mleader_abort) { d[label + '_skipped'] = d.mleader_abort; return 'aborted'; }
  try {
    var el = document.querySelector('.native-input');
    if (!el) { d[label + '_failed'] = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      d[label + '_failed'] = 'tiny-rect:' + r.width + 'x' + r.height;
      return 'tiny-rect:' + r.width + 'x' + r.height;
    }
    var fx = (__X__ * (r.width / 926.0)) / r.width;
    var fy = (__Y__ * (r.height / 341.0)) / r.height;
    d[label + '_frac'] = [fx, fy];
    if (!(fx >= 0 && fx <= 1 && fy >= 0 && fy <= 1)) {
      d[label + '_failed'] = 'outside-canvas:' + fx + ',' + fy;
      return 'outside-canvas:' + fx + ',' + fy;
    }
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    function fire(type, x, y, button, buttons) {
      el.dispatchEvent(new PointerEvent(type, {
        pointerId: 1, pointerType: 'mouse', isPrimary: true,
        button: button, buttons: buttons,
        clientX: x, clientY: y, bubbles: true, cancelable: true
      }));
    }
    var x = r.left + r.width * fx;
    var y = r.top + r.height * fy;
    fire('pointermove', x, y, -1, 0);
    fire('pointerdown', x, y, 0, 1);
    fire('pointerup', x, y, 0, 0);
    d.clicks = (d.clicks || 0) + 1;
    d[label + '_px'] = [Math.round(x - r.left), Math.round(y - r.top)];
    d[label + '_dispatched'] = true;
    return label + '-dispatched';
  } catch (err) {
    try { d[label + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// One click-free synthetic pointer move at a logical-pixel position.
///
/// Unlike the click/text steps this one **keeps running after an abort**: a
/// `pointermove` captures no point, changes no selection and completes nothing,
/// so it cannot fake a failed step, and parking the viewport-spanning crosshair
/// keeps the captured frame (including a failure frame) readable.
/// Synthetic, **not a real mouse**.
pub(crate) const ML_MOVE_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw = window.__yacr_draw || {};
  var label = '__LABEL__';
  try {
    var el = document.querySelector('.native-input');
    if (!el) { d[label + '_failed'] = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      d[label + '_failed'] = 'tiny-rect:' + r.width + 'x' + r.height;
      return 'tiny-rect';
    }
    var fx = (__X__ * (r.width / 926.0)) / r.width;
    var fy = (__Y__ * (r.height / 341.0)) / r.height;
    d[label + '_frac'] = [fx, fy];
    if (!(fx >= 0 && fx <= 1 && fy >= 0 && fy <= 1)) {
      d[label + '_failed'] = 'outside-canvas:' + fx + ',' + fy;
      return 'outside-canvas';
    }
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    var x = r.left + r.width * fx;
    var y = r.top + r.height * fy;
    el.dispatchEvent(new PointerEvent('pointermove', {
      pointerId: 1, pointerType: 'mouse', isPrimary: true,
      button: -1, buttons: 0,
      clientX: x, clientY: y, bubbles: true, cancelable: true
    }));
    d[label + '_px'] = [Math.round(x - r.left), Math.round(y - r.top)];
    d[label + '_dispatched'] = true;
    return label + '-moved';
  } catch (err) {
    try { d[label + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
