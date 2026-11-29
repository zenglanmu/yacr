#![allow(unused_imports, unused_macros)]
use super::*;

/// One synthetic click at a **world** point: the script reads the real
/// `cad_status.camera` and the live `.native-input` rect and converts the world
/// point to rect fractions before dispatching `pointermove` (hover),
/// `pointerdown` (button 0 / buttons 1) and `pointerup` (button 0 / buttons 0).
/// Pointer capture is shimmed because these events are not backed by a device.
/// `__WX__`/`__WY__` are world coordinates; `__LABEL__` names the click.
/// Synthetic, **not a real mouse**.
pub(crate) const TOOL_CLICK_TEMPLATE: &str = r#"
(function () {
  var t = window.__yacr_tool = window.__yacr_tool || {};
  var label = '__LABEL__';
  try {
    var el = document.querySelector('.native-input');
    if (!el) { t.clicks_failed = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      t.clicks_failed = 'tiny-rect:' + r.width + 'x' + r.height;
      return 'tiny-rect:' + r.width + 'x' + r.height;
    }
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      t.clicks_failed = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_status').then(function (s) {
      if (!s.camera || !(s.camera.scale > 0)) {
        t.clicks_failed = label + ':no-camera';
        return;
      }
      var cx = s.camera.center[0];
      var cy = s.camera.center[1];
      var sc = s.camera.scale;
      var fx = 0.5 + (__WX__ - cx) / (sc * r.width);
      var fy = 0.5 - (__WY__ - cy) / (sc * r.height);
      t.last_world = [__WX__, __WY__];
      if (!(fx >= 0 && fx <= 1 && fy >= 0 && fy <= 1)) {
        t.clicks_failed = label + ':outside-canvas:' + fx + ',' + fy;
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
      t.clicks = (t.clicks || 0) + 1;
      t.last_click = label + '@world(' + __WX__ + ',' + __WY__ + ') px(' +
        Math.round(x - r.left) + ',' + Math.round(y - r.top) + ')';
    }).catch(function (e) { t.clicks_failed = label + ':' + String(e); });
    return 'click-dispatched ' + label;
  } catch (e) {
    try { t.clicks_failed = label + ':' + e; } catch (_) {}
    return 'error:' + e;
  }
})()
"#;
/// Single-line report over `window.__yacr_tool`. Fields are whitespace-flattened
/// so the line stays tokenizable; `-` means absent. `delta` is only a real number
/// when both counts were actually read (`-1` otherwise).
pub(crate) const TOOL_REPORT_JS: &str = r#"
(function () {
  var t = window.__yacr_tool || {};
  function v(x) {
    if (x === null || typeof x === 'undefined') { return '-'; }
    try { return String(x).replace(/\s+/g, '_'); } catch (e) { return '?'; }
  }
  var before = (typeof t.before_count === 'number') ? t.before_count : -1;
  var after = (typeof t.after_count === 'number') ? t.after_count : -1;
  var delta = (before >= 0 && after >= 0) ? (after - before) : -1;
  var text = 'clicks=' + (t.clicks || 0) +
    ' before_count=' + v(t.before_count) +
    ' after_count=' + v(t.after_count) +
    ' delta=' + delta +
    ' before_tool=' + v(t.before_tool) +
    ' after_tool=' + v(t.after_tool) +
    ' start_ack=' + v(t.start_ack) +
    ' start_failed=' + v(t.start_failed) +
    ' confirm_ack=' + v(t.confirm_ack) +
    ' confirm_failed=' + v(t.confirm_failed) +
    ' before_failed=' + v(t.before_failed) +
    ' after_failed=' + v(t.after_failed) +
    ' clicks_failed=' + v(t.clicks_failed) +
    ' error=' + v(t.error);
  try { console.log('[probe] tool evidence report: ' + text); } catch (e) {}
  return text;
})()
"#;
/// One **move-only** synthetic probe at a **world** point: the script reads the
/// real `cad_status.camera` and the live `.native-input` rect, converts the world
/// point to rect fractions and dispatches a single `pointermove` (hover) — no
/// press, so the active tool captures no point. Synthetic, **not a real mouse**.
pub(crate) const TOOL_HOVER_TEMPLATE: &str = r#"
(function () {
  var t = window.__yacr_tool = window.__yacr_tool || {};
  var label = '__LABEL__';
  try {
    var el = document.querySelector('.native-input');
    if (!el) { t.hover_failed = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      t.hover_failed = 'tiny-rect:' + r.width + 'x' + r.height;
      return 'tiny-rect:' + r.width + 'x' + r.height;
    }
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      t.hover_failed = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_status').then(function (s) {
      if (!s.camera || !(s.camera.scale > 0)) { t.hover_failed = label + ':no-camera'; return; }
      var cx = s.camera.center[0];
      var cy = s.camera.center[1];
      var sc = s.camera.scale;
      var fx = 0.5 + (__WX__ - cx) / (sc * r.width);
      var fy = 0.5 - (__WY__ - cy) / (sc * r.height);
      if (!(fx >= 0 && fx <= 1 && fy >= 0 && fy <= 1)) {
        t.hover_failed = label + ':outside-canvas:' + fx + ',' + fy;
        return;
      }
      el.dispatchEvent(new PointerEvent('pointermove', {
        pointerId: 1, pointerType: 'mouse', isPrimary: true,
        button: -1, buttons: 0,
        clientX: r.left + r.width * fx, clientY: r.top + r.height * fy,
        bubbles: true, cancelable: true
      }));
      t.last_hover = label + '@world(' + __WX__ + ',' + __WY__ + ') px(' +
        Math.round(r.width * fx) + ',' + Math.round(r.height * fy) + ')';
    }).catch(function (e) { t.hover_failed = label + ':' + String(e); });
    return 'hover-dispatched ' + label;
  } catch (e) {
    try { t.hover_failed = label + ':' + e; } catch (_) {}
    return 'error:' + e;
  }
})()
"#;
