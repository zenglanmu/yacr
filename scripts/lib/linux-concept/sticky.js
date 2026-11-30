/*
 * Focused Linux-client evidence for sticky edge topology (ADR-0110):
 * drawing a LINE across an existing LINE splits the crossed line at the
 * intersection. Synthetic DOM pointer events only; NOT an OS mouse.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  box.steps = [];
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') {
    box.failed = 'no-tauri-internals';
    return 'no-tauri-internals';
  }
  function invoke(command, args) {
    return internals.invoke(command, args || {});
  }
  function sleep(ms) {
    return new Promise(function (resolve) { setTimeout(resolve, ms); });
  }
  async function status() {
    return invoke('cad_status');
  }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now();
    var last = null;
    while (Date.now() - started < (timeout || 15000)) {
      nudgePointer();
      last = await status();
      if (predicate(last)) return last;
      await sleep(100);
    }
    box.steps.push({ step: label, timeout: true, count: last && last.entityCount, error: last && last.error });
    return last;
  }
  function moveTo(fx, fy) {
    var el = document.querySelector('.native-input');
    if (!el) return false;
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) return false;
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    el.dispatchEvent(new PointerEvent('pointermove', {
      pointerId: 1, pointerType: 'mouse', isPrimary: true,
      button: -1, buttons: 0,
      clientX: r.left + r.width * fx, clientY: r.top + r.height * fy,
      bubbles: true, cancelable: true
    }));
    return true;
  }
  function nudgePointer() {
    moveTo(0.5, 0.5);
  }
  function clickFrac(fx, fy) {
    var el = document.querySelector('.native-input');
    if (!el) return false;
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) return false;
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    function fire(type, button, buttons) {
      el.dispatchEvent(new PointerEvent(type, {
        pointerId: 1, pointerType: 'mouse', isPrimary: true,
        button: button, buttons: buttons,
        clientX: r.left + r.width * fx, clientY: r.top + r.height * fy,
        bubbles: true, cancelable: true
      }));
    }
    fire('pointermove', -1, 0);
    fire('pointerdown', 0, 1);
    fire('pointerup', 0, 0);
    return true;
  }
  async function draw(tool, points) {
    var before = await status();
    await invoke('cad_command', { command: tool });
    nudgePointer();
    var started = await waitFor(function (s) { return s.tool != null; }, tool + ' start', 6000);
    if (!started || started.tool == null) {
      box.steps.push({ step: tool, startFailed: true, error: started && started.error });
      return null;
    }
    for (var index = 0; index < points.length; index += 1) {
      clickFrac(points[index][0], points[index][1]);
      await sleep(160);
    }
    await invoke('cad_command', { command: 'CONFIRM' });
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount >= before.entityCount + 1;
    }, tool + ' commit', 12000);
    box.steps.push({
      step: tool,
      before: before.entityCount,
      after: after && after.entityCount,
      error: after && after.error
    });
    return after;
  }
  async function outliner() {
    return invoke('cad_outliner');
  }
  function selectionRows(state) {
    var rows = {};
    ((state && state.selection && state.selection.rows) || []).forEach(function (row) {
      rows[row.key] = row.value;
    });
    return rows;
  }
  async function selectEntity(entityId) {
    await invoke('cad_select_entities', { entityIds: [entityId] });
    nudgePointer();
    return waitFor(function (s) {
      if (!s.selection || s.selection.count !== 1) return false;
      var rows = selectionRows(s);
      return rows.type === 'AcDbLine' && Number(rows.id) === entityId;
    }, 'select ' + entityId, 6000);
  }
  function parsePoint(value) {
    if (typeof value !== 'string') return null;
    var parts = value.split(',').map(function (part) { return Number(part.trim()); });
    if (parts.length !== 3 || parts.some(function (part) { return !isFinite(part); })) return null;
    return parts;
  }

  try {
    var base = await waitFor(function (s) {
      return s.documentLabel != null && (s.entityCount || 0) > 0;
    }, 'document', 30000);
    box.base = {
      label: base && base.documentLabel,
      count: base && base.entityCount,
      domain: base && base.applicationDomain,
      error: base && base.error
    };
    if (!base || base.documentLabel == null) return 'no document';
    await invoke('cad_set_application_domain', { domain: 'concept' });
    await waitFor(function (s) { return s.applicationDomain === 'concept'; }, 'domain', 5000);
    await invoke('cad_standard_view', { view: 'top' });
    await sleep(300);
    var snap = await status();
    if (snap.snapEnabled) {
      await invoke('cad_command', { command: 'OSNAP' });
      await waitFor(function (s) { return s.snapEnabled === false; }, 'osnap off', 5000);
    }

    var baseOutliner = await outliner();
    var maxId = 0;
    (baseOutliner.rows || []).forEach(function (row) {
      if (typeof row.id === 'number' && row.id > maxId) maxId = row.id;
    });

    // A horizontal line, then a vertical line crossing its interior.
    await draw('LINE', [[0.30, 0.55], [0.60, 0.55]]);
    await draw('LINE', [[0.45, 0.45], [0.45, 0.65]]);
    await sleep(600);

    var out = await outliner();
    var lines = (out.rows || []).filter(function (row) {
      return row.selectable && row.id > maxId && row.label.indexOf('AcDbLine') >= 0;
    });
    var endpoints = [];
    for (var index = 0; index < lines.length; index += 1) {
      var selected = await selectEntity(lines[index].id);
      var rows = selectionRows(selected);
      var start = parsePoint(rows.start);
      var end = parsePoint(rows.end);
      if (start && end) {
        endpoints.push([start, end]);
      }
    }
    function key(point) {
      return point.map(function (value) { return value.toFixed(6); }).join(',');
    }
    var frequency = {};
    endpoints.forEach(function (pair) {
      [pair[0], pair[1]].forEach(function (point) {
        var id = key(point);
        frequency[id] = (frequency[id] || 0) + 1;
      });
    });
    var shared = Object.keys(frequency).filter(function (id) { return frequency[id] >= 2; });
    box.sticky = {
      lines: lines.length,
      endpoints: endpoints,
      shared: shared
    };
    box.ok = Boolean(lines.length === 3 && shared.length >= 1);
    return box.ok ? 'sticky-linux-ok' : 'sticky-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
