#![allow(unused_imports, unused_macros)]
use super::*;

/// Sleep until `millis` after `start`, run `action`, and log the dispatch result
/// under the view3d prefix. Only the **dispatch** is reported here; the
/// observable outcome comes from the `cad_status` reads.
pub(crate) fn schedule_view3d(
    start: &Instant,
    millis: u64,
    label: &str,
    action: impl FnOnce() -> tauri::Result<()>,
) {
    let target = Duration::from_millis(millis);
    let elapsed = start.elapsed();
    if target > elapsed {
        std::thread::sleep(target - elapsed);
    }
    match action() {
        Ok(()) => eprintln!("[probe] view3d step: {label} -> dispatched"),
        Err(error) => eprintln!("[probe] view3d step: {label} -> dispatch error: {error}"),
    }
}
/// Build the named status-read script (`before`, `after_switch`, `after_orbit`,
/// `after_click_2d`, `after_click_3d_empty`, `after_click_3d`).
pub(crate) fn view3d_status_js(name: &str) -> String {
    VIEW3D_STATUS_TEMPLATE.replace("__NAME__", name)
}
/// Build the labeled synthetic click at canvas fractions `(fx, fy)`.
pub(crate) fn view3d_click_js(label: &str, fx: f64, fy: f64) -> String {
    VIEW3D_CLICK_TEMPLATE
        .replace("__LABEL__", label)
        .replace("__FX__", &fx.to_string())
        .replace("__FY__", &fy.to_string())
}
/// Build the report script for the mode that actually ran (`__PICK__` is `true`
/// only when the picking phase was enabled, so the report never prints a
/// selection field for a phase that was never dispatched).
pub(crate) fn view3d_report_js(pick: bool) -> String {
    VIEW3D_REPORT_TEMPLATE.replace("__PICK__", if pick { "true" } else { "false" })
}
/// Read the real `cad_status` and record it under `__NAME__` on
/// `window.__yacr_view3d`.
///
/// `camera` is the **real presence** of the 2D camera block (`center` +
/// `scale`), `entity_count`/`document` the real drawing state, `selection_*` the
/// real `cad_status.selection` block (count, display rows such as
/// `id`/`handle`/`type`/`layer`, mixed keys, text present), `tool`/`hover_*`/
/// `snap_kind` the cheap real tool/hover fields, and `error` the real technical
/// error string (the surfaced refusal, if any). A 3D view reports `camera: null`
/// because the host only projects a 2D orthographic camera.
pub(crate) const VIEW3D_STATUS_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_view3d = window.__yacr_view3d || {};
  var name = '__NAME__';
  try {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') {
      d[name + '_failed'] = 'no-tauri-internals';
      return 'no-tauri-internals';
    }
    internals.invoke('cad_status').then(function (s) {
      var cam = !!(s.camera && s.camera.center && s.camera.center.length === 2 && s.camera.scale > 0);
      var sel = s.selection || null;
      d[name] = {
        camera: cam,
        center: cam ? [s.camera.center[0], s.camera.center[1]] : null,
        scale: cam ? s.camera.scale : null,
        entity_count: (typeof s.entityCount === 'number') ? s.entityCount : null,
        document: s.documentLabel || null,
        crosshair: !!s.crosshair,
        selection_count: (sel && typeof sel.count === 'number') ? sel.count : null,
        selection_rows: (sel && sel.rows) ? sel.rows.map(function (row) {
          return row.key + '=' + row.value;
        }) : [],
        selection_mixed_keys: (sel && sel.mixedKeys) ? sel.mixedKeys : [],
        selection_text_present: !!(sel && sel.text),
        tool: s.tool ? s.tool.key : null,
        tool_points: (s.tool && typeof s.tool.points === 'number') ? s.tool.points : null,
        hover_preview: !!s.hoverPreview,
        snap_kind: s.snapKind || null,
        error: s.error || null
      };
    }).catch(function (err) { d[name + '_failed'] = String(err); });
    return name + '-dispatched';
  } catch (err) {
    try { d[name + '_failed'] = 'fatal:' + err; } catch (_) {}
    return 'error:' + err;
  }
})()
"#;
/// Build one synthetic **click** at a fraction of the `.native-input` rect
/// (`__LABEL__` names the report slot, `__FX__`/`__FY__` are canvas fractions).
///
/// The sequence is: one idle `pointermove` (lets the host resolve its hover
/// state) then `pointerdown` + `pointerup` at the **same point**. That exact
/// press+release pair is what the input lane classifies as a click; any move
/// past the drag threshold turns it into a gesture, which never selects.
/// Pointer capture is shimmed because these events are not backed by a device.
/// Synthetic, **not a real mouse**.
pub(crate) const VIEW3D_CLICK_TEMPLATE: &str = r#"
(function () {
  var d = window.__yacr_view3d = window.__yacr_view3d || {};
  var label = '__LABEL__';
  try {
    var el = document.querySelector('.native-input');
    if (!el) { d[label + '_failed'] = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      d[label + '_failed'] = 'tiny-rect:' + r.width + 'x' + r.height;
      return 'tiny-rect:' + r.width + 'x' + r.height;
    }
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    var x = r.left + r.width * __FX__;
    var y = r.top + r.height * __FY__;
    var info = {
      client: [Math.round(x * 100) / 100, Math.round(y * 100) / 100],
      canvas: [Math.round((x - r.left) * 100) / 100, Math.round((y - r.top) * 100) / 100],
      rect: [r.left, r.top, r.width, r.height],
      fractions: [__FX__, __FY__],
      hover_moves: 0,
      downs: 0,
      ups: 0,
      failed: ''
    };
    d[label] = info;
    function fire(type, button, buttons) {
      el.dispatchEvent(new PointerEvent(type, {
        pointerId: 1, pointerType: 'mouse', isPrimary: true,
        button: button, buttons: buttons,
        clientX: x, clientY: y, bubbles: true, cancelable: true
      }));
    }
    try { fire('pointermove', -1, 0); info.hover_moves++; }
    catch (e) { info.failed = 'move:' + e; }
    try { fire('pointerdown', 0, 1); info.downs++; }
    catch (e) { info.failed = 'down:' + e; }
    try { fire('pointerup', 0, 0); info.ups++; }
    catch (e) { info.failed = 'up:' + e; }
    return label + '-dispatched client=' + info.client.join(',');
  } catch (e) {
    try {
      var d2 = window.__yacr_view3d = window.__yacr_view3d || {};
      d2[label + '_failed'] = 'fatal:' + e;
    } catch (_) {}
    return 'error:' + e;
  }
})()
"#;
/// The synthetic **primary orbit drag** (rAF-paced DOM pointer events, **not** a
/// real mouse).
///
/// Press at 35% width / 50% height, then move right/down over `DURATION` ms and
/// **always** release with a `pointerup`. The documented target is ~60% width /
/// 65% height; on a wide partition that would be a multi-radian yaw, so the
/// pixel delta is capped at ~90 px right and ~70 px down (0.0035 rad/px at the
/// default `orbitSensitivityPercent = 100` -> ~0.32 rad yaw / ~0.25 rad pitch),
/// which shows a clearly oblique cube. The real
/// pixel start/end/deltas are recorded, never a computed angle.
///
/// A timer stall-guard keeps the gesture advancing when rAF is throttled or
/// absent, and a hard `setTimeout` guarantees the final `pointerup`. Counts are
/// recorded on `window.__yacr_view3d` (`downs`/`moves`/`ups`/`failed`).
pub(crate) const VIEW3D_ORBIT_JS: &str = r#"
(function () {
  try {
    var d = window.__yacr_view3d = window.__yacr_view3d || {};
    var el = document.querySelector('.native-input');
    if (!el) { d.failed = 'no-element'; return 'no-element'; }
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) {
      d.failed = 'tiny-rect:' + r.width + 'x' + r.height;
      return 'tiny-rect:' + r.width + 'x' + r.height;
    }
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    var x0 = r.left + r.width * 0.35;
    var y0 = r.top + r.height * 0.50;
    var dx = Math.min(r.width * 0.25, 90);
    var dy = Math.min(r.height * 0.15, 70);
    var x1 = x0 + dx;
    var y1 = y0 + dy;
    var DURATION = 600;
    var now0 = performance.now();
    d.downs = 0;
    d.moves = 0;
    d.ups = 0;
    d.failed = '';
    d.rect = [r.left, r.top, r.width, r.height];
    d.start_px = [Math.round(x0 - r.left), Math.round(y0 - r.top)];
    d.end_px = [Math.round(x1 - r.left), Math.round(y1 - r.top)];
    d.dx_px = Math.round(dx);
    d.dy_px = Math.round(dy);
    d.drag_done = false;
    d.drag_start = now0;
    d.drag_elapsed_ms = -1;
    d.last_step = now0;
    function fire(type, x, y, button, buttons) {
      el.dispatchEvent(new PointerEvent(type, {
        pointerId: 1, pointerType: 'mouse', isPrimary: true,
        button: button, buttons: buttons,
        clientX: x, clientY: y, bubbles: true, cancelable: true
      }));
    }
    function end(x, y) {
      if (d.drag_done) { return; }
      d.drag_done = true;
      d.drag_elapsed_ms = Math.round(performance.now() - d.drag_start);
      try { fire('pointerup', x, y, 0, 0); d.ups++; }
      catch (e) { d.failed = 'up:' + e; }
      try { clearInterval(timer); } catch (e) {}
    }
    function step() {
      if (d.drag_done) { return; }
      var t = (performance.now() - d.drag_start) / DURATION;
      if (t >= 1) { end(x1, y1); return; }
      var p = t < 0 ? 0 : t;
      try {
        fire('pointermove', x0 + (x1 - x0) * p, y0 + (y1 - y0) * p, -1, 1);
        d.moves++;
        d.last_step = performance.now();
      } catch (e) { d.failed = 'move:' + e; }
    }
    try { fire('pointerdown', x0, y0, 0, 1); d.downs++; }
    catch (e) { d.failed = 'down:' + e; }
    function raf() { if (!d.drag_done) { step(); requestAnimationFrame(raf); } }
    requestAnimationFrame(raf);
    // Stall guard: if rAF is throttled/absent, keep the drag advancing.
    var timer = setInterval(function () {
      if (d.drag_done) { clearInterval(timer); return; }
      if (performance.now() - d.last_step > 100) { step(); }
    }, 50);
    // Hard guarantee: end with a pointerup even if every loop stalled.
    setTimeout(function () { end(x1, y1); }, DURATION + 500);
    return 'started start_px=' + d.start_px.join(',') + ' end_px=' + d.end_px.join(',') +
           ' dur=' + DURATION;
  } catch (e) {
    try {
      var d2 = window.__yacr_view3d = window.__yacr_view3d || {};
      d2.failed = 'fatal:' + e;
    } catch (_) {}
    return 'error:' + e;
  }
})()
"#;
/// Assemble the single report line from the **real** stored reads and the
/// driver's own synthetic-event counters.
///
/// Camera fields are `present`/`absent` only when a real read landed; a missing
/// read is `unread:<reason>` (never `absent`, which would be a claim). Errors
/// are the raw technical status strings (`null` when the read reported none).
/// `pick_phase` names the mode that produced the frame, and every click/
/// selection field is `null` in the orbit-only mode because that phase was never
/// dispatched (never a fabricated zero). In the picking mode `selection_2d` /
/// `selection_3d` are the real `cad_status.selection` blocks (count, display rows
/// with `id`/`handle`/`type`/`layer`, mixed keys, whether a text target is
/// present) and `selection_3d_empty` is the deselect control. The 3D camera is
/// not part of `cad_status` and there is no hovered-entity field, so neither a
/// yaw/pitch nor a hovered id is claimed here — only the measured pixel drag and
/// the real status fields. Face-fill separation belongs to the captured frame,
/// so the report never claims it either.
pub(crate) const VIEW3D_REPORT_TEMPLATE: &str = r#"
(function () {
  var PICK = __PICK__;
  try {
    var d = window.__yacr_view3d;
    if (!d || !d.after_orbit) { return 'not-ready'; }
    if (PICK && !d.after_click_3d) { return 'not-ready'; }
    function cam(name) {
      var v = d[name];
      if (!v) { return 'unread:' + (d[name + '_failed'] || 'no-read'); }
      return v.camera ? 'present' : 'absent';
    }
    function err(name) {
      var v = d[name];
      if (!v) { return 'unread:' + (d[name + '_failed'] || 'no-read'); }
      return v.error;
    }
    function field(name, key) {
      var v = d[name];
      if (!v) { return null; }
      return (typeof v[key] === 'undefined') ? null : v[key];
    }
    function sel(name) {
      var v = d[name];
      if (!v) { return null; }
      return {
        count: v.selection_count,
        rows: v.selection_rows,
        mixed_keys: v.selection_mixed_keys,
        text_present: v.selection_text_present,
        document: v.document,
        entity_count: v.entity_count,
        error: v.error,
        tool: v.tool,
        tool_points: v.tool_points,
        hover_preview: v.hover_preview,
        snap_kind: v.snap_kind,
        crosshair: v.crosshair
      };
    }
    function click(name) {
      var c = d[name];
      if (!c) { return null; }
      return {
        client: c.client,
        canvas: c.canvas,
        rect: c.rect,
        fractions: c.fractions,
        hover_moves: c.hover_moves,
        downs: c.downs,
        ups: c.ups,
        failed: c.failed ? String(c.failed) : null
      };
    }
    var raw = window.__yacr_draw || {};
    var result = {
      pick_phase: PICK ? 'on' : 'off',
      camera_before: cam('before'),
      camera_after_switch: cam('after_switch'),
      camera_after_orbit: cam('after_orbit'),
      error_before: err('before'),
      error_after_switch: err('after_switch'),
      error_after_orbit: err('after_orbit'),
      error_after_click_2d: PICK ? err('after_click_2d') : null,
      error_after_click_3d_empty: PICK ? err('after_click_3d_empty') : null,
      error_after_click_3d: PICK ? err('after_click_3d') : null,
      switch_ack: raw['switch_2d3d_ack'] || null,
      switch_failed: raw['switch_2d3d_failed'] || null,
      document: field('after_click_3d', 'document') || field('after_orbit', 'document') ||
                field('before', 'document'),
      entity_before: field('before', 'entity_count'),
      entity_after_orbit: field('after_orbit', 'entity_count'),
      entity_after_click_3d: PICK ? field('after_click_3d', 'entity_count') : null,
      selection_count_after_orbit: field('after_orbit', 'selection_count'),
      selection_count_2d: PICK ? field('after_click_2d', 'selection_count') : null,
      selection_count_3d_empty: PICK ? field('after_click_3d_empty', 'selection_count') : null,
      selection_count_3d: PICK ? field('after_click_3d', 'selection_count') : null,
      selection_2d: PICK ? sel('after_click_2d') : null,
      selection_3d_empty: PICK ? sel('after_click_3d_empty') : null,
      selection_3d: PICK ? sel('after_click_3d') : null,
      click_2d: PICK ? click('click_2d') : null,
      click_3d_empty: PICK ? click('click_3d_empty') : null,
      click_3d: PICK ? click('click_3d') : null,
      downs: d.downs || 0,
      moves: d.moves || 0,
      ups: d.ups || 0,
      failed: d.failed ? String(d.failed) : null,
      drag_done: !!d.drag_done,
      drag_elapsed_ms: (typeof d.drag_elapsed_ms === 'number') ? d.drag_elapsed_ms : -1,
      rect: d.rect || null,
      start_px: d.start_px || null,
      end_px: d.end_px || null,
      dx_px: (typeof d.dx_px === 'number') ? d.dx_px : null,
      dy_px: (typeof d.dy_px === 'number') ? d.dy_px : null,
      click_channel: PICK
        ? 'on (2D control + 3D empty + 3D solid clicks; the final frame carries the solid selection tint)'
        : 'off (no click is dispatched on this path; the final frame carries no selection tint)',
      orbit_angle_channel: 'none (cad_status exposes no 3D camera; drag pixels are the real read)',
      hover_channel: 'none (cad_status has no hovered-entity field; hoverPreview/snapKind only)',
      face_fill_channel: 'none (face fills are a property of the captured frame, not of cad_status)'
    };
    return JSON.stringify(result);
  } catch (e) { return 'error:' + e; }
})()
"#;
