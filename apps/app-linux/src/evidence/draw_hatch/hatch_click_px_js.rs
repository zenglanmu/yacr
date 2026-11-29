#![allow(unused_imports, unused_macros)]
use super::*;

/// Build one synthetic click at a **logical-pixel** position on the CAD surface.
///
/// The position is scaled from the nominal surface ([`NOMINAL_WIDTH`] ×
/// [`NOMINAL_HEIGHT`]) onto the live `.native-input` rect, so the layout stays
/// proportional if the rect is a pixel or two different, and the report records
/// both the fraction and the integer pixel it actually dispatched at. Synthetic,
/// **not a real mouse**.
pub(crate) fn hatch_click_px_js(x: f64, y: f64, label: &str) -> String {
    HATCH_CLICK_TEMPLATE
        .replace("__X__", &x.to_string())
        .replace("__Y__", &y.to_string())
        .replace("__LABEL__", label)
}
/// Build a click-free pointer move at a **logical-pixel** position.
///
/// Only `pointermove` is dispatched: no press, no release, no selection change.
/// Used to park the renderer's viewport-spanning crosshair outside the regions
/// the pixel read measures. Synthetic, **not a real mouse**.
pub(crate) fn hatch_click_free_px_js(x: f64, y: f64, label: &str) -> String {
    HATCH_MOVE_TEMPLATE
        .replace("__X__", &x.to_string())
        .replace("__Y__", &y.to_string())
        .replace("__LABEL__", label)
}
/// Build one synthetic **drag** at logical-pixel positions.
///
/// `button` is the DOM button number (`0` primary — a 2D window/crossing box
/// selection, `1` middle — a pan). One press, one move to the end point and one
/// release: the UI coalesces the move burst into a single latest-wins move, and
/// the host derives the whole drag from press/move/release, so one move is the
/// same gesture a human hand would produce. Synthetic, **not a real mouse**.
pub(crate) fn hatch_drag_px_js(
    from: (f64, f64),
    to: (f64, f64),
    button: u8,
    label: &str,
) -> String {
    let buttons = if button == 1 { "4" } else { "1" };
    HATCH_DRAG_TEMPLATE
        .replace("__X0__", &from.0.to_string())
        .replace("__Y0__", &from.1.to_string())
        .replace("__X1__", &to.0.to_string())
        .replace("__Y1__", &to.1.to_string())
        .replace("__BUTTON__", &button.to_string())
        .replace("__BUTTONS__", buttons)
        .replace("__LABEL__", label)
}
/// Build the summary script the combined report appends.
pub(crate) fn hatch_summary_js() -> String {
    HATCH_SUMMARY_TEMPLATE.to_string()
}
/// One synthetic click at a logical-pixel position on the CAD surface.
///
/// Same diagnostics as the world-point click in [`super::super::draw`] (`*_frac`,
/// `*_px`, `*_dispatched`, `*_failed`, `d.clicks`), but the position is given in
/// nominal surface pixels and scaled onto the live rect instead of being derived
/// from `cad_status.camera`. Synthetic, **not a real mouse**.
pub(crate) const HATCH_CLICK_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw = window.__yacr_draw || {};
  var label = '__LABEL__';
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
pub(crate) const HATCH_MOVE_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw = window.__yacr_draw || {};
  var label = '__LABEL__';
  try {
    var el = document.querySelector('.native-input');
    if (!el) { d[label + '_failed'] = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      d[label + '_failed'] = 'tiny-rect';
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
/// One synthetic drag (press, one move, release) at logical-pixel positions.
///
/// `__BUTTON__` is the DOM button (`0` primary box window, `1` middle pan) and
/// `__BUTTONS__` its `PointerEvent.buttons` mask (`1` / `4`). Synthetic, **not a
/// real mouse**.
pub(crate) const HATCH_DRAG_TEMPLATE: &str = r#"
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
    var fx0 = __X0__ / 926.0, fy0 = __Y0__ / 341.0;
    var fx1 = __X1__ / 926.0, fy1 = __Y1__ / 341.0;
    d[label + '_frac'] = [fx0, fy0, fx1, fy1];
    if (!(fx0 >= 0 && fx0 <= 1 && fy0 >= 0 && fy0 <= 1 &&
          fx1 >= 0 && fx1 <= 1 && fy1 >= 0 && fy1 <= 1)) {
      d[label + '_failed'] = 'outside-canvas';
      return 'outside-canvas';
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
    var x0 = r.left + r.width * fx0, y0 = r.top + r.height * fy0;
    var x1 = r.left + r.width * fx1, y1 = r.top + r.height * fy1;
    fire('pointerdown', x0, y0, __BUTTON__, __BUTTONS__);
    fire('pointermove', x1, y1, -1, __BUTTONS__);
    fire('pointerup', x1, y1, __BUTTON__, 0);
    d[label + '_px'] = [Math.round(x0 - r.left), Math.round(y0 - r.top),
                        Math.round(x1 - r.left), Math.round(y1 - r.top)];
    d[label + '_dispatched'] = true;
    return label + '-dispatched';
  } catch (err) {
    try { d[label + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// The hatch report fragment: one single-line, whitespace-free field list built
/// from the **real** `cad_status` reads the phases recorded in
/// `window.__yacr_draw`, stored in `window.__yacr_hatch_summary` so the combined
/// report in [`super::super::draw_edit`] can append it without duplicating the reads.
///
/// `-` means "absent / never read"; `-1` a delta that could not be computed
/// because one side of the read is missing. `hatch_status_missing` and
/// `hatch_step_failed` are derived from the recorded reads and dispatch errors
/// (never asserted), so a failed status read or a click that could not be
/// dispatched is visible instead of being smoothed over. The trailing
/// `hatch_geometry_channel=none_...` lines are the honest statement that
/// `cad_status` exposes no fill area, no loop count and no per-entity geometry.
pub(crate) const HATCH_SUMMARY_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_draw || {};
  function v(x) {
    if (x === null || typeof x === 'undefined') { return '-'; }
    try { return String(x).replace(/\s+/g, '_'); } catch (err) { return '?'; }
  }
  function n(x) { return (typeof x === 'number') ? x : -1; }
  function arr(x) {
    if (!x || !x.length) { return '-'; }
    try { return x.map(function (k) { return String(k); }).join(','); } catch (err) { return '?'; }
  }
  function delta(before, after) {
    var b = n(before), a = n(after);
    return (b >= 0 && a >= 0) ? (a - b) : -1;
  }
  var reads = ['s_hatch_pan_before', 's_hatch_pan_after',
    's_h1_outer_after', 's_h1_inner_after', 's_h1_select',
    's_h1_active', 's_h1_after',
    's_h2_rect_after', 's_h2_select', 's_h2_active', 's_h2_after',
    's_h3_outer_after', 's_h3_inner_after', 's_h3_select',
    's_h3_active', 's_h3_after'];
  var missing = [];
  for (var i = 0; i < reads.length; i++) {
    if (!d[reads[i] + '_done']) { missing.push(reads[i]); }
  }
  var failed = [];
  for (var key in d) {
    if (/_failed$/.test(key) && d[key]) { failed.push(key + '=' + d[key]); }
  }
  var text = 'hatch_synthetic=1_synthetic_dom_pointer_events_not_a_real_mouse' +
    ' hatch_input=synthetic_dom_pointer_events_not_a_real_mouse' +
    ' hatch_status_missing=' + (missing.length ? missing.join(',') : '-') +
    ' hatch_step_failed=' + (failed.length ? failed.join(',') : '-') +
    ' hatch_pan_before_camera=' + arr(d.s_hatch_pan_before_camera) +
    ' hatch_pan_after_camera=' + arr(d.s_hatch_pan_after_camera) +
    ' hatch_pan1_px=' + arr(d.hatch_pan1_px) +
    ' hatch_pan2_px=' + arr(d.hatch_pan2_px) +
    ' h1_outer_circle_ack=' + v(d['h1_outer_circle_ack']) +
    ' h1_outer_center_px=' + arr(d.h1_outer_center_px) +
    ' h1_outer_radius_px=' + arr(d.h1_outer_radius_px) +
    ' h1_inner_circle_ack=' + v(d['h1_inner_circle_ack']) +
    ' h1_inner_center_px=' + arr(d.h1_inner_center_px) +
    ' h1_inner_radius_px=' + arr(d.h1_inner_radius_px) +
    ' h1_box_px=' + arr(d.h1_box_px) +
    ' h1_select_count=' + v(d.s_h1_select_selection) +
    ' h1_before_count=' + v(d.s_h1_inner_after_count) +
    ' h1_start_ack=' + v(d['h1_hatch_ack']) +
    ' h1_active_tool=' + v(d.s_h1_active_tool) +
    ' h1_active_points=' + v(d.s_h1_active_points) +
    ' h1_active_ready=' + v(d.s_h1_active_ready) +
    ' h1_active_pattern_type=' + v(d.s_h1_active_hatch_pattern_type) +
    ' h1_active_style=' + v(d.s_h1_active_hatch_style) +
    ' h1_confirm_ack=' + v(d.confirm_h1_hatch_ack) +
    ' h1_after_count=' + v(d.s_h1_after_count) +
    ' h1_delta=' + delta(d.s_h1_inner_after_count, d.s_h1_after_count) +
    ' h1_after_tool=' + v(d.s_h1_after_tool) +
    ' h1_after_error=' + v(d.s_h1_after_error) +
    ' h2_rect_ack=' + v(d['h2_rect_ack']) +
    ' h2_rect_corner_a_px=' + arr(d.h2_rect_a_px) +
    ' h2_rect_corner_b_px=' + arr(d.h2_rect_b_px) +
    ' h2_select_px=' + arr(d.h2_select_px) +
    ' h2_select_count=' + v(d.s_h2_select_selection) +
    ' h2_before_count=' + v(d.s_h2_rect_after_count) +
    ' h2_pattern_set_ack=' + v(d['h2_pattern_ack']) +
    ' h2_angle_set_ack=' + v(d['h2_angle_ack']) +
    ' h2_spacing_set_ack=' + v(d['h2_spacing_ack']) +
    ' h2_start_ack=' + v(d['h2_hatch_ack']) +
    ' h2_active_tool=' + v(d.s_h2_active_tool) +
    ' h2_active_pattern_type=' + v(d.s_h2_active_hatch_pattern_type) +
    ' h2_active_spacing=' + v(d.s_h2_active_hatch_spacing) +
    ' h2_active_angle=' + v(d.s_h2_active_hatch_angle) +
    ' h2_active_style=' + v(d.s_h2_active_hatch_style) +
    ' h2_confirm_ack=' + v(d.confirm_h2_hatch_ack) +
    ' h2_after_count=' + v(d.s_h2_after_count) +
    ' h2_delta=' + delta(d.s_h2_rect_after_count, d.s_h2_after_count) +
    ' h2_after_tool=' + v(d.s_h2_after_tool) +
    ' h2_after_error=' + v(d.s_h2_after_error) +
    ' h3_pattern_set_ack=' + v(d['h3_pattern_ack']) +
    ' h3_style_set_ack=' + v(d['h3_style_ack']) +
    ' h3_outer_circle_ack=' + v(d['h3_outer_circle_ack']) +
    ' h3_inner_circle_ack=' + v(d['h3_inner_circle_ack']) +
    ' h3_outer_center_px=' + arr(d.h3_outer_center_px) +
    ' h3_outer_radius_px=' + arr(d.h3_outer_radius_px) +
    ' h3_inner_center_px=' + arr(d.h3_inner_center_px) +
    ' h3_inner_radius_px=' + arr(d.h3_inner_radius_px) +
    ' h3_box_px=' + arr(d.h3_box_px) +
    ' h3_select_count=' + v(d.s_h3_select_selection) +
    ' h3_before_count=' + v(d.s_h3_inner_after_count) +
    ' h3_start_ack=' + v(d['h3_hatch_ack']) +
    ' h3_active_tool=' + v(d.s_h3_active_tool) +
    ' h3_active_style=' + v(d.s_h3_active_hatch_style) +
    ' h3_active_pattern_type=' + v(d.s_h3_active_hatch_pattern_type) +
    ' h3_confirm_ack=' + v(d.confirm_h3_hatch_ack) +
    ' h3_after_count=' + v(d.s_h3_after_count) +
    ' h3_delta=' + delta(d.s_h3_inner_after_count, d.s_h3_after_count) +
    ' h3_after_tool=' + v(d.s_h3_after_tool) +
    ' h3_after_error=' + v(d.s_h3_after_error) +
    ' hatch_park_px=' + arr(d.hatch_park_px) +
    ' hatch_geometry_channel=none_cad_status_has_no_fill_area_loop_count_or_entity_geometry' +
    ' hatch_style_channel=codes_only_0_normal_1_outer_2_ignore_pinned_by_contract_tests' +
    ' hatch_export_channel=none_pinned_by_contract_tests';
  try { window.__yacr_hatch_summary = ' ' + text; } catch (err) {}
  try { console.log('[probe] hatch evidence summary: ' + text); } catch (err) {}
  return text;
})()
"#;
