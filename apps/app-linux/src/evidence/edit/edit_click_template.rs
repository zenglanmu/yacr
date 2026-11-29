#![allow(unused_imports, unused_macros)]
use super::*;

/// One synthetic click at a **world** point.
///
/// Reads the real `cad_status.camera` (`center`, world-per-logical-pixel) and
/// the live `.native-input` rect, converts the world point to rect fractions,
/// then dispatches `pointermove` (hover), `pointerdown` (button 0 / buttons 1)
/// and `pointerup` (button 0 / buttons 0). Pointer capture is shimmed because
/// these events are not backed by a device. `__WX__`/`__WY__` are world
/// coordinates; `__LABEL__` names the click. Synthetic, **not a real mouse**.
pub(crate) const EDIT_CLICK_TEMPLATE: &str = r#"
(function () {
  var e = window.__yacr_edit = window.__yacr_edit || {};
  var label = '__LABEL__';
  try {
    var el = document.querySelector('.native-input');
    if (!el) { e[label + '_failed'] = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      e[label + '_failed'] = 'tiny-rect:' + r.width + 'x' + r.height;
      return 'tiny-rect:' + r.width + 'x' + r.height;
    }
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      e[label + '_failed'] = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_status').then(function (s) {
      if (!s.camera || !(s.camera.scale > 0)) {
        e[label + '_failed'] = 'no-camera';
        return;
      }
      var cx = s.camera.center[0];
      var cy = s.camera.center[1];
      var sc = s.camera.scale;
      var fx = 0.5 + (__WX__ - cx) / (sc * r.width);
      var fy = 0.5 - (__WY__ - cy) / (sc * r.height);
      e[label + '_world'] = [__WX__, __WY__];
      e[label + '_frac'] = [fx, fy];
      e.camera = [cx, cy, sc];
      e.rect = [r.left, r.top, r.width, r.height];
      if (!(fx >= 0 && fx <= 1 && fy >= 0 && fy <= 1)) {
        e[label + '_failed'] = 'outside-canvas:' + fx + ',' + fy;
        return;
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
      e.clicks = (e.clicks || 0) + 1;
      e[label + '_px'] = [Math.round(x - r.left), Math.round(y - r.top)];
      e[label + '_dispatched'] = true;
    }).catch(function (err) { e[label + '_failed'] = String(err); });
    return label + '-dispatched';
  } catch (err) {
    try { e[label + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// Single-line report over `window.__yacr_edit`.
///
/// Fields are whitespace-flattened so the line stays tokenizable; `-` means
/// absent and `-1` a value that was never read. `entity_delta` is only a real
/// number when both counts were read. `miss_advanced` is derived from the real
/// capture-point counts. `extend_demonstrable=false` is the honest fixture
/// conclusion (no non-parallel boundary entity exists), not a failed attempt.
pub(crate) const EDIT_REPORT_JS: &str = r#"
(function () {
  var e = window.__yacr_edit || {};
  function v(x) {
    if (x === null || typeof x === 'undefined') { return '-'; }
    try { return String(x).replace(/\s+/g, '_'); } catch (err) { return '?'; }
  }
  function n(x) { return (typeof x === 'number') ? x : -1; }
  function arr(x) {
    if (!x || !x.length) { return '-'; }
    try { return x.map(function (k) { return String(k); }).join(','); } catch (err) { return '?'; }
  }
  var before = n(e.s_base_count);
  var after = n(e.s_confirmed_count);
  var delta = (before >= 0 && after >= 0) ? (after - before) : -1;
  var miss_advanced = n(e.s_miss_points) > n(e.s_trim_started_points);
  var erase_before = n(e.s_erase_before_count);
  var erase_after = n(e.s_erase_after_count);
  var erase_delta = (erase_before >= 0 && erase_after >= 0) ? (erase_after - erase_before) : -1;
  var erase_selection_ok = (n(e.s_erase_before_selection) === 1 &&
    n(e.s_erase_after_selection) === 0);
  var status_failed = e.s_base_failed || e.s_trim_started_failed || e.s_miss_failed ||
    e.s_target_failed || e.s_boundary_failed || e.s_confirmed_failed ||
    e.s_cancelled_failed || e.s_erase_before_failed || e.s_erase_after_failed;
  var text = 'trim_synthetic=1_not_a_real_mouse' +
    ' before_count=' + v(e.s_base_count) +
    ' after_count=' + v(e.s_confirmed_count) +
    ' entity_delta=' + delta +
    ' before_selection=' + v(e.s_base_selection) +
    ' after_selection=' + v(e.s_confirmed_selection) +
    ' trim_start_ack=' + v(e.start_ack) +
    ' trim_started_tool=' + v(e.s_trim_started_tool) +
    ' trim_started_points=' + v(e.s_trim_started_points) +
    ' miss_points_before=' + v(e.s_trim_started_points) +
    ' miss_points_after=' + v(e.s_miss_points) +
    ' miss_advanced=' + miss_advanced +
    ' miss_error=' + v(e.s_miss_error) +
    ' target_points=' + v(e.s_target_points) +
    ' target_tool=' + v(e.s_target_tool) +
    ' target_error=' + v(e.s_target_error) +
    ' boundary_points=' + v(e.s_boundary_points) +
    ' boundary_ready=' + v(e.s_boundary_ready) +
    ' boundary_error=' + v(e.s_boundary_error) +
    ' confirm_ack=' + v(e.confirm_ack) +
    ' confirmed_tool=' + v(e.s_confirmed_tool) +
    ' confirmed_points=' + v(e.s_confirmed_points) +
    ' confirmed_error=' + v(e.s_confirmed_error) +
    ' cancel_ack=' + v(e.cancel_ack) +
    ' cancelled_tool=' + v(e.s_cancelled_tool) +
    ' erase_before_count=' + v(e.s_erase_before_count) +
    ' erase_before_selection=' + v(e.s_erase_before_selection) +
    ' erase_ack=' + v(e.erase_ack) +
    ' erase_after_count=' + v(e.s_erase_after_count) +
    ' erase_after_selection=' + v(e.s_erase_after_selection) +
    ' erase_count_delta=' + erase_delta +
    ' erase_selection_ok=' + erase_selection_ok +
    ' erase_after_error=' + v(e.s_erase_after_error) +
    ' erase_world=' + arr(e.erase_select_world) +
    ' erase_frac=' + arr(e.erase_select_frac) +
    ' camera=' + arr(e.camera) +
    ' rect=' + arr(e.rect) +
    ' miss_world=' + arr(e.miss_world) +
    ' miss_frac=' + arr(e.miss_frac) +
    ' target_world=' + arr(e.target_world) +
    ' target_frac=' + arr(e.target_frac) +
    ' boundary_world=' + arr(e.boundary_world) +
    ' boundary_frac=' + arr(e.boundary_frac) +
    ' extend_demonstrable=false' +
    ' extend_reason=fixture_has_no_non_parallel_boundary' +
    ' geometry_channel=none_cad_status_has_no_entity_geometry_or_revision' +
    ' clicks=' + n(e.clicks) +
    ' start_failed=' + v(e.start_failed) +
    ' confirm_failed=' + v(e.confirm_failed) +
    ' cancel_failed=' + v(e.cancel_failed) +
    ' miss_failed=' + v(e.miss_failed) +
    ' target_failed=' + v(e.target_failed) +
    ' boundary_failed=' + v(e.boundary_failed) +
    ' erase_failed=' + v(e.erase_failed) +
    ' erase_select_failed=' + v(e.erase_select_failed) +
    ' status_failed=' + v(status_failed);
  try { console.log('[probe] edit evidence report: ' + text); } catch (err) {}
  return text;
})()
"#;
