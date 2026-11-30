/*
 * Focused Linux-client evidence for concept-domain face/edge inference
 * (ADR-0109), evaluated by YACR_PROBE_CAD_SCRIPT_FILE in the real WebView.
 *
 * It builds one Follow Me tube with a vertical path, turns OSNAP on, reads the
 * mesh-vertex snap kind, then draws a two-point LINE on the tube's horizontal
 * wall. Both captured endpoints must lie on that face plane: z is non-zero and
 * equal. Synthetic DOM pointer events only; NOT an OS mouse.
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
  function element() {
    return document.querySelector('.native-input');
  }
  function fire(type, fx, fy, button, buttons) {
    var el = element();
    if (!el) return false;
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) return false;
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    el.dispatchEvent(new PointerEvent(type, {
      pointerId: 1, pointerType: 'mouse', isPrimary: true,
      button: button, buttons: buttons,
      clientX: r.left + r.width * fx, clientY: r.top + r.height * fy,
      bubbles: true, cancelable: true
    }));
    return true;
  }
  function clickFrac(fx, fy) {
    if (!fire('pointermove', fx, fy, -1, 0)) return false;
    if (!fire('pointerdown', fx, fy, 0, 1)) return false;
    fire('pointerup', fx, fy, 0, 0);
    return true;
  }
  function moveTo(fx, fy) {
    return fire('pointermove', fx, fy, -1, 0);
  }
  function nudgePointer() {
    moveTo(0.5, 0.5);
  }
  async function setSnap(enabled) {
    var state = await status();
    if (Boolean(state.snapEnabled) === enabled) return;
    await invoke('cad_command', { command: 'OSNAP' });
    nudgePointer();
    await waitFor(function (s) { return Boolean(s.snapEnabled) === enabled; }, 'snap ' + enabled, 5000);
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
      await sleep(150);
    }
    await invoke('cad_command', { command: 'CONFIRM' });
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount === before.entityCount + 1;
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
  function rowsAfter(out, minimumId, needle) {
    return (out.rows || []).filter(function (row) {
      return row.selectable && row.id > minimumId && row.label.indexOf(needle) >= 0;
    });
  }
  function selectionRows(state) {
    var rows = {};
    ((state && state.selection && state.selection.rows) || []).forEach(function (row) {
      rows[row.key] = row.value;
    });
    return rows;
  }
  async function selectEntity(entityId, expectType) {
    await invoke('cad_select_entities', { entityIds: [entityId] });
    nudgePointer();
    return waitFor(function (s) {
      if (!s.selection || s.selection.count !== 1) return false;
      if (!expectType) return true;
      return selectionRows(s).type === expectType;
    }, 'select ' + entityId, 6000);
  }
  function parsePoint(value) {
    if (typeof value !== 'string') return null;
    var parts = value.split(',').map(function (part) { return Number(part.trim()); });
    if (parts.length !== 3 || parts.some(function (part) { return !isFinite(part); })) return null;
    return parts;
  }
  async function followMe(profileIds, pathIds) {
    var before = await status();
    await invoke('cad_select_entities', { entityIds: profileIds.concat(pathIds) });
    nudgePointer();
    await waitFor(function (s) { return s.selection && s.selection.count === 2; }, 'followme select', 6000);
    var ack = null;
    var started = null;
    for (var attempt = 0; attempt < 3 && !(started && started.tool); attempt += 1) {
      try {
        ack = await invoke('cad_command', { command: 'FOLLOWME' });
      } catch (error) {
        ack = 'threw: ' + String(error);
      }
      nudgePointer();
      started = await waitFor(function (s) { return s.tool != null; }, 'followme start ' + attempt, 3000);
    }
    if (!started || !started.tool) {
      box.steps.push({ step: 'followme-start', ack: ack, error: started && started.error });
      return null;
    }
    await invoke('cad_command', { command: 'CONFIRM' });
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount === before.entityCount + 1;
    }, 'followme commit', 20000);
    box.steps.push({ step: 'followme', before: before.entityCount, after: after && after.entityCount });
    return after;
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
    await setSnap(false);

    var baseOutliner = await outliner();
    var maxId = 0;
    (baseOutliner.rows || []).forEach(function (row) {
      if (typeof row.id === 'number' && row.id > maxId) maxId = row.id;
    });

    // One tube in a clean area; the vertical path gives it a horizontal wall.
    await draw('RECTANG', [[0.14, 0.58], [0.20, 0.64]]);
    await draw('LINE', [[0.17, 0.61], [0.17, 0.45]]);
    var beforeFollow = await outliner();
    var polys = rowsAfter(beforeFollow, maxId, 'AcDbPolyline');
    var lines = rowsAfter(beforeFollow, maxId, 'AcDbLine');
    if (polys.length === 0 || lines.length === 0) {
      box.failed = 'missing profile or path';
      return 'missing profile or path';
    }
    var profile = polys[polys.length - 1];
    var path = lines[lines.length - 1];
    await followMe(profile.selectIds, path.selectIds);

    // Start the LINE first: face inference and snap candidates are active only
    // while a drawing capture owns the cursor.
    await setSnap(true);
    await invoke('cad_command', { command: 'LINE' });
    nudgePointer();
    var started = await waitFor(function (s) { return s.tool != null; }, 'inference line start', 6000);
    if (!started || !started.tool) {
      box.failed = 'inference line did not start';
      return 'inference line did not start';
    }
    // Vertex snap: move near each wall corner until the status reports an
    // endpoint candidate.
    var corners = [
      [0.143, 0.607], [0.197, 0.607], [0.143, 0.453], [0.197, 0.453],
      [0.17, 0.607], [0.17, 0.453]
    ];
    var snapKind = null;
    for (var cornerIndex = 0; cornerIndex < corners.length; cornerIndex += 1) {
      moveTo(corners[cornerIndex][0], corners[cornerIndex][1]);
      await sleep(350);
      var state = await status();
      if (state.snapKind === 'endpoint') {
        snapKind = 'endpoint';
        break;
      }
      if (!snapKind && state.snapKind) snapKind = state.snapKind;
    }
    box.vertexSnapOk = snapKind === 'endpoint';

    // Face inference: the active LINE's two interior clicks land on the wall.
    clickFrac(0.16, 0.55);
    await sleep(160);
    clickFrac(0.18, 0.55);
    await sleep(160);
    await invoke('cad_command', { command: 'CONFIRM' });
    await waitFor(function (s) { return s.tool == null; }, 'inference line commit', 12000);
    await sleep(300);
    var inferenceOut = await outliner();
    var inferenceLines = rowsAfter(inferenceOut, maxId, 'AcDbLine');
    var inferenceId = inferenceLines.length ? inferenceLines[inferenceLines.length - 1].id : null;
    var inferenceRows = {};
    if (inferenceId) {
      var selected = await selectEntity(inferenceId, 'AcDbLine');
      inferenceRows = selectionRows(selected);
    }
    var startPoint = parsePoint(inferenceRows.start);
    var endPoint = parsePoint(inferenceRows.end);
    box.faceInference = {
      entity: inferenceId,
      snapKind: snapKind,
      start: startPoint,
      end: endPoint
    };
    box.faceInferenceOk = Boolean(
      startPoint && endPoint &&
      Math.abs(startPoint[2]) > 1e-6 &&
      Math.abs(endPoint[2]) > 1e-6 &&
      Math.abs(startPoint[2] - endPoint[2]) < 1e-6
    );
    box.ok = Boolean(box.vertexSnapOk && box.faceInferenceOk);
    return box.ok ? 'inference-linux-ok' : 'inference-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
