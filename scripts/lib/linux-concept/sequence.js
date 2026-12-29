// file-size-exempt: single evaluated script body cannot be split into modules
/*
 * The Linux-client concept-domain sequence, evaluated by
 * `YACR_PROBE_CAD_SCRIPT_FILE` inside the real Tauri WebView of `yacr`.
 *
 * What it does (all against the real opened document, here `house.skp`):
 *   - switches the document's `application_domain` to `concept` through the same
 *     shared sink the dock switcher uses;
 *   - draws a rectangle profile and a straight LINE path with **synthetic DOM
 *     pointer events on `.native-input`** (the real pointer lane; NOT an OS
 *     mouse), for two separate bodies;
 *   - selects the newest profile+path from the host's `cad_outliner` projection
 *     and runs `FOLLOWME` + `CONFIRM`;
 *   - selects the two new `AcDbSubDMesh` rows and runs `UNION`, waiting for the
 *     native worker to replace both operands with one result;
 *   - stashes counts, labels and errors under `window.__yacr_cad_script`, which
 *     the host logs after `YACR_PROBE_CAD_SCRIPT_READBACK` seconds.
 *
 * This is evidence-only and default OFF. It never drives the kernel/evdev/XInput
 * path and never fakes a status: every number comes from `cad_status` or
 * `cad_outliner` on the real Linux host. `scripts/linux-concept-evidence.sh`
 * runs it and gates on the logged JSON.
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
      last = await status();
      if (predicate(last)) return last;
      await sleep(120);
    }
    box.steps.push({ step: label, timeout: true, count: last && last.entityCount, error: last && last.error });
    return last;
  }
  function clickFrac(fx, fy) {
    var el = document.querySelector('.native-input');
    if (!el) return false;
    var r = el.getBoundingClientRect();
    if (!(r.width > 20 && r.height > 20)) return false;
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
    return true;
  }
  // A pointer move pumps the host's interaction lane without capturing a point.
  // A zero-point BeginDraw that was deferred inside a busy pass starts on it.
  function nudgePointer(fx, fy) {
    var el = document.querySelector('.native-input');
    if (!el) return;
    var r = el.getBoundingClientRect();
    el.dispatchEvent(new PointerEvent('pointermove', {
      pointerId: 1, pointerType: 'mouse', isPrimary: true,
      button: -1, buttons: 0,
      clientX: r.left + r.width * (fx == null ? 0.5 : fx),
      clientY: r.top + r.height * (fy == null ? 0.5 : fy),
      bubbles: true, cancelable: true
    }));
  }
  // A zero-point BeginDraw can be admitted while the host is still inside a
  // pass; it starts on the next pointer pump. Keep nudging instead of declaring
  // a start failure after one move (the old single nudge made RECTANG starts
  // flaky right after an edit).
  async function waitToolStart(label, timeout) {
    var started = Date.now();
    var last = null;
    var phase = 0;
    while (Date.now() - started < (timeout || 6000)) {
      // Vary the point: an identical pointermove can be deduplicated, which
      // would leave a deferred BeginDraw waiting for a real state change.
      phase += 1;
      nudgePointer(0.5 + (phase % 3) * 0.0007, 0.5 + (phase % 5) * 0.0005);
      last = await status();
      if (last.tool != null) return last;
      await sleep(150);
    }
    box.steps.push({ step: label, timeout: true, count: last && last.entityCount });
    return last;
  }
  async function draw(tool, points) {
    var before = await status();
    var startAck = null;
    var started = null;
    var attempts = 0;
    // A tool selector right after a committed edit can be admitted but not
    // arm on the first try (the queued zero-point begin does not run). A real
    // user re-clicking the tool is the same recovery, so re-send it once and
    // record how many attempts it took instead of pretending the first one
    // worked.
    for (var startAttempt = 0; startAttempt < 2; startAttempt += 1) {
      attempts += 1;
      try {
        startAck = await invoke('cad_command', { command: tool });
      } catch (startError) {
        startAck = 'threw: ' + String(startError);
      }
      started = await waitToolStart(tool + ' start ' + startAttempt, 6000);
      if (started && started.tool != null) break;
      await sleep(400);
    }
    if (!started || started.tool == null) {
      box.steps.push({
        step: tool,
        startFailed: true,
        attempts: attempts,
        ack: startAck,
        error: started && started.error,
        pendingPrompt: started && started.pendingPrompt,
        selection: started && started.selection && started.selection.count,
        count: started && started.entityCount
      });
      return started;
    }
    if (attempts > 1) {
      box.steps.push({ step: tool + ' start retried', attempts: attempts });
    }
    for (var i = 0; i < points.length; i += 1) {
      clickFrac(points[i][0], points[i][1]);
      await sleep(140);
    }
    var picked = await status();
    if (picked.tool != null) {
      await invoke('cad_command', { command: 'CONFIRM' });
    }
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount === (before.entityCount + 1);
    }, tool + ' commit', 10000);
    box.steps.push({
      step: tool,
      before: before.entityCount,
      after: after && after.entityCount,
      picks: picked.tool ? picked.tool.points : null,
      error: after && after.error
    });
    return after;
  }
  // The closing LINE can insert both the line and the loop face (two
  // transactions), so wait for at least one new row rather than exactly one.
  async function drawClosingLine(points) {
    var before = await status();
    await invoke('cad_command', { command: 'LINE' });
    var started = await waitToolStart('line close start', 6000);
    if (started && started.tool) {
      for (var index = 0; index < points.length; index += 1) {
        clickFrac(points[index][0], points[index][1]);
        await sleep(140);
      }
      await invoke('cad_command', { command: 'CONFIRM' });
    }
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount >= before.entityCount + 1;
    }, 'line close commit', 15000);
    box.steps.push({
      step: 'LINE closing',
      before: before.entityCount,
      after: after && after.entityCount,
      error: after && after.error
    });
    await sleep(500);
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
  // Union is recorded by identity, not by a positional or global count: the
  // outliner after the commit must no longer contain either selected operand and
  // must contain exactly one mesh row that did not exist before the command.
  function unionFacts(rows, beforeIds, mesh1Id, mesh2Id, minimumId) {
    var beforeSet = {};
    beforeIds.forEach(function (id) { beforeSet[id] = true; });
    var operandsGone = !rows.some(function (row) {
      return row.id === mesh1Id || row.id === mesh2Id;
    });
    var newMeshRows = rows.filter(function (row) {
      return row.selectable && row.id > minimumId &&
        row.label.indexOf('AcDbSubDMesh') >= 0 && !beforeSet[row.id];
    });
    return {
      operandsGone: operandsGone,
      newRowIds: newMeshRows.map(function (row) { return row.id; }),
      resultId: newMeshRows.length === 1 ? newMeshRows[0].id : null,
      // "Surviving other rows + result": the untouched edge body and the product.
      meshRows: rows.filter(function (row) {
        return row.selectable && row.id > minimumId &&
          row.label.indexOf('AcDbSubDMesh') >= 0;
      }).map(function (row) { return row.label; })
    };
  }
  async function waitForUnion(mesh1Id, mesh2Id, beforeIds, beforeCount, minimumId) {
    var started = Date.now();
    var last = null;
    while (Date.now() - started < 30000) {
      last = await status();
      if (last.tool == null && last.entityCount === beforeCount - 1) {
        var facts = unionFacts((await outliner()).rows || [],
          beforeIds, mesh1Id, mesh2Id, minimumId);
        if (facts.operandsGone && facts.newRowIds.length === 1 && facts.resultId) {
          return { status: last, settled: true };
        }
      }
      await sleep(150);
    }
    box.steps.push({
      step: 'union settle',
      timeout: true,
      count: last && last.entityCount,
      error: last && last.error
    });
    return { status: last, settled: false };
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
    return waitFor(function (s) { return s.selection && s.selection.count === 1; },
      'select mesh row ' + entityId, 5000);
  }
  // The Eraser's face behaviour: click one face of the swept tube (the tube's
  // centreline is above the still-present path LINE in a top view), read the
  // whole-row vertices/faces/triangles from `cad_status.selection`, ERASE it,
  // re-select the row to read the product, then UNDO and read it back.
  async function cancelActiveTool() {
    var state = await status();
    if (!state.tool) return;
    try {
      await invoke('cad_command', { command: 'CANCEL' });
    } catch (cancelError) {
      box.steps.push({ step: 'cancel-tool', error: String(cancelError) });
    }
    await waitFor(function (s) { return s.tool == null; }, 'cancel tool', 3000);
  }
  async function meshStats(entityId) {
    var state = await selectEntity(entityId);
    var rows = selectionRows(state);
    return {
      faces: Number(rows.faces),
      triangles: Number(rows.triangles),
      error: state && state.error
    };
  }
  async function eraseOneFace(points) {
    await cancelActiveTool();
    var picked = null;
    var rows = {};
    var entity = null;
    var key = null;
    for (var pointIndex = 0; pointIndex < points.length; pointIndex += 1) {
      if (!clickFrac(points[pointIndex][0], points[pointIndex][1])) continue;
      await sleep(300);
      picked = await status();
      rows = selectionRows(picked);
      // A click near a triangle edge resolves the edge sub-element first; the
      // eraser-face slice needs a face key, so keep trying interior points.
      if (rows.id && rows.sub_element && rows.sub_element.indexOf('mesh:edge:') !== 0) {
        entity = Number(rows.id);
        key = rows.sub_element;
        break;
      }
    }
    if (!entity || !key) {
      box.steps.push({
        step: 'erase-face',
        picked: rows,
        count: picked && picked.selection && picked.selection.count
      });
      box.eraseOk = false;
      return;
    }
    var before = Number(rows.triangles);
    var facesBefore = Number(rows.faces);
    var ack = null;
    try {
      ack = await invoke('cad_command', { command: 'ERASE' });
    } catch (eraseError) {
      ack = 'threw: ' + String(eraseError);
    }
    var cleared = await waitFor(function (s) {
      return s.selection && s.selection.count === 0;
    }, 'erase face commit', 10000);
    var erased = Boolean(cleared && cleared.selection && cleared.selection.count === 0 && !cleared.error);
    if (!erased) {
      // A refused ERASE must not be followed by UNDO: undo would remove the
      // previous edit (the Follow Me body) instead of reverting this command.
      box.eraseFace = {
        entity: entity,
        key: key,
        ack: ack,
        trianglesBefore: before,
        facesBefore: facesBefore,
        cleared: false,
        error: (cleared && cleared.error) || null
      };
      box.eraseOk = false;
      return;
    }
    var after = await selectEntity(entity);
    var afterRows = selectionRows(after);
    await invoke('cad_command', { command: 'UNDO' });
    await sleep(400);
    var restored = await selectEntity(entity);
    var restoredRows = selectionRows(restored);
    box.eraseFace = {
      entity: entity,
      key: key,
      ack: ack,
      trianglesBefore: before,
      trianglesAfter: Number(afterRows.triangles),
      facesBefore: facesBefore,
      facesAfter: Number(afterRows.faces),
      trianglesRestored: Number(restoredRows.triangles),
      cleared: true,
      error: (restored && restored.error) || null
    };
    box.eraseOk = Boolean(
      Number.isFinite(before) &&
      box.eraseFace.trianglesAfter === before - 2 &&
      box.eraseFace.trianglesRestored === before
    );
  }
  async function selectIds(ids, expected, expectType) {
    // A previous selection can already have the same count, so the count alone
    // does not prove this request was applied. An optional unmixed `type` row
    // (e.g. two mesh rows -> "AcDbSubDMesh") distinguishes the new selection
    // from the previous one without inventing an identity the status lacks.
    await invoke('cad_select_entities', { entityIds: ids });
    return waitFor(function (s) {
      if (!s.selection || s.selection.count !== expected) return false;
      if (!expectType) return true;
      var rows = selectionRows(s);
      return rows.type === expectType;
    }, 'select ' + expected, 5000);
  }
  // A FOLLOWME submit that produced no mesh id is fatal: continuing would let
  // later steps run against a smaller row set and turn a broken body into a
  // false-positive "union of whatever survived".
  function fail(message) {
    box.failed = message;
    throw new Error(message);
  }
  async function maxOutlinerId() {
    var out = await outliner();
    var maximum = 0;
    (out.rows || []).forEach(function (row) {
      if (typeof row.id === 'number' && row.id > maximum) maximum = row.id;
    });
    return maximum;
  }
  async function sweepFollowMe(profile, path) {
    var selected = await selectIds(
      profile.selectIds.concat(path.selectIds), 2);
    if (!selected || selected.selection.count !== 2) {
      box.steps.push({ step: 'followme-select', selection: selected && selected.selection.count });
      fail('followme selection did not take: ' + (selected && selected.selection.count));
    }
    var before = await status();
    // The allocator hands out increasing ids, so the body this command creates
    // is the single mesh row above every id that exists before it runs.
    var preMaxId = await maxOutlinerId();
    var followAck = null;
    // The command is admitted on the wire but applied by the host tick. A submit
    // that lands while the engine is already inside a pass can be deferred until
    // the next pump; re-sending the same zero-point selector is idempotent (it
    // just re-arms the same tool) and makes the evidence deterministic.
    var started = null;
    for (var attempt = 0; attempt < 2 && !(started && started.tool); attempt += 1) {
      try {
        followAck = await invoke('cad_command', { command: 'FOLLOWME' });
      } catch (retryError) {
        followAck = 'threw: ' + String(retryError);
      }
      started = await waitToolStart('followme start ' + attempt, 6000);
    }
    if (started && started.tool != null) {
      await invoke('cad_command', { command: 'CONFIRM' });
    } else {
      box.steps.push({
        step: 'followme-start-failed',
        profile: profile.label,
        path: path.label,
        ack: followAck,
        error: started && started.error,
        selection: selected && selected.selection,
      });
      fail('FOLLOWME did not start');
    }
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount === (before.entityCount + 1);
    }, 'followme commit', 20000);
    var committed = Boolean(after && after.tool == null &&
      after.entityCount === before.entityCount + 1);
    if (!committed || after.error) {
      box.steps.push({
        step: 'followme',
        profile: profile.label,
        path: path.label,
        before: before.entityCount,
        after: after && after.entityCount,
        error: after && after.error
      });
      fail('FOLLOWME did not commit' + (after && after.error ? ': ' + after.error : ''));
    }
    var createdRows = rowsAfter(await outliner(), preMaxId, 'AcDbSubDMesh');
    box.steps.push({
      step: 'followme',
      profile: profile.label,
      path: path.label,
      before: before.entityCount,
      after: after.entityCount,
      created: createdRows.map(function (row) { return row.id; }),
      error: after.error
    });
    if (createdRows.length !== 1) {
      fail('FOLLOWME created ' + createdRows.length + ' mesh rows, expected 1');
    }
    return createdRows[0].id;
  }
  async function followMe(minimumId) {
    var out = await outliner();
    var polys = rowsAfter(out, minimumId, 'AcDbPolyline');
    var lines = rowsAfter(out, minimumId, 'AcDbLine');
    if (polys.length === 0 || lines.length === 0) {
      box.steps.push({ step: 'followme-profile', missing: true, polys: polys.length, lines: lines.length });
      fail('FOLLOWME profile/path rows missing');
    }
    return sweepFollowMe(polys[polys.length - 1], lines[lines.length - 1]);
  }
  // A PLINE path is an open polyline like the profile; the command itself
  // partitions them by closed/open, so the last two polyline rows are enough.
  async function followMePolylines(minimumId) {
    var out = await outliner();
    var polys = rowsAfter(out, minimumId, 'AcDbPolyline');
    if (polys.length < 2) {
      box.steps.push({ step: 'followme-polylines', missing: true, polys: polys.length });
      fail('FOLLOWME polyline profile/path rows missing');
    }
    return sweepFollowMe(polys[polys.length - 2], polys[polys.length - 1]);
  }
  function decodeEdgeKey(key) {
    var match = /^mesh:edge:([0-9a-f]{16})([0-9a-f]{16})([0-9a-f]{16}):([0-9a-f]{16})([0-9a-f]{16})([0-9a-f]{16})$/.exec(key);
    if (!match) return null;
    var buffer = new ArrayBuffer(8);
    var view = new DataView(buffer);
    function value(hex) {
      view.setBigUint64(0, BigInt('0x' + hex));
      return view.getFloat64(0);
    }
    return {
      a: [value(match[1]), value(match[2]), value(match[3])],
      b: [value(match[4]), value(match[5]), value(match[6])]
    };
  }
  // The collinear PLINE path is along world Y, so the junction edge between the
  // two coplanar wall quads is the constant-y edge through the path vertex: the
  // middle of the three constant-y edges (start cap border, junction, end cap
  // border). Click a small grid around the junction until its key is picked.
  async function eraseSharedEdge(meshId, cx, cy) {
    await cancelActiveTool();
    if (!meshId) {
      box.steps.push({ step: 'erase-edge', mesh: null });
      box.edgeEraseOk = false;
      return;
    }
    var offsets = [[0, 0], [0, -0.03], [0, 0.03], [-0.03, 0], [0.03, 0], [0, -0.06], [0, 0.06]];
    var edges = [];
    for (var index = 0; index < offsets.length && edges.length < 3; index += 1) {
      var px = cx + offsets[index][0];
      var py = cy + offsets[index][1];
      if (!clickFrac(px, py)) continue;
      await sleep(280);
      var state = await status();
      var rows = selectionRows(state);
      var key = rows.sub_element || null;
      if (Number(rows.id) !== meshId || !key || key.indexOf('mesh:edge:') !== 0) continue;
      var decoded = decodeEdgeKey(key);
      if (!decoded) continue;
      var constantY = Math.abs(decoded.a[1] - decoded.b[1]) < 1e-6 &&
        Math.abs(decoded.a[2] - decoded.b[2]) < 1e-6 &&
        Math.abs(decoded.a[0] - decoded.b[0]) > 1e-6;
      if (constantY) {
        edges.push({ point: [px, py], key: key, y: decoded.a[1] });
      }
    }
    edges.sort(function (left, right) { return left.y - right.y; });
    var chosen = edges.length >= 3 ? edges[1] : (edges.length ? edges[Math.floor(edges.length / 2)] : null);
    if (!chosen) {
      box.steps.push({ step: 'erase-edge', mesh: meshId, candidates: edges.length });
      box.edgeEraseOk = false;
      return;
    }
    await clickFrac(chosen.point[0], chosen.point[1]);
    await sleep(280);
    var picked = await status();
    var rows2 = selectionRows(picked);
    if (rows2.sub_element !== chosen.key) {
      box.steps.push({ step: 'erase-edge', mesh: meshId, expected: chosen.key, picked: rows2.sub_element });
      box.edgeEraseOk = false;
      return;
    }
    var facesBefore = Number(rows2.faces);
    var trianglesBefore = Number(rows2.triangles);
    try {
      await invoke('cad_command', { command: 'ERASE' });
    } catch (edgeError) {
      box.steps.push({ step: 'erase-edge', key: chosen.key, threw: String(edgeError) });
      box.edgeEraseOk = false;
      return;
    }
    var cleared = await waitFor(function (s) {
      return s.selection && s.selection.count === 0;
    }, 'erase edge commit', 10000);
    if (!cleared || !cleared.selection || cleared.selection.count !== 0 || cleared.error) {
      box.edgeErase = {
        entity: meshId,
        key: chosen.key,
        cleared: false,
        error: (cleared && cleared.error) || null
      };
      box.edgeEraseOk = false;
      return;
    }
    var after = await selectEntity(meshId);
    var afterRows = selectionRows(after);
    var facesAfter = Number(afterRows.faces);
    var trianglesAfter = Number(afterRows.triangles);
    await invoke('cad_command', { command: 'UNDO' });
    await sleep(400);
    var restored = await selectEntity(meshId);
    var facesRestored = Number(selectionRows(restored).faces);
    box.edgeErase = {
      entity: meshId,
      key: chosen.key,
      candidates: edges.length,
      facesBefore: facesBefore,
      facesAfter: facesAfter,
      trianglesBefore: trianglesBefore,
      trianglesAfter: trianglesAfter,
      facesRestored: facesRestored,
      cleared: true,
      error: (restored && restored.error) || null
    };
    box.edgeEraseOk = Boolean(
      Number.isFinite(facesBefore) &&
      facesAfter === facesBefore - 1 &&
      trianglesAfter === trianglesBefore &&
      facesRestored === facesBefore
    );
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
    var domainStatus = await waitFor(function (s) { return s.applicationDomain === 'concept'; },
      'domain concept', 5000);
    box.domain = domainStatus && domainStatus.applicationDomain;

    // A plan view makes the screen-to-world picks unambiguous on an imported
    // 3D house; the native standard-view lane is the same one the UI uses.
    await invoke('cad_standard_view', { view: 'top' });
    await sleep(300);
    // The imported house has many stored edges; object snap would pull the
    // second profile's corners onto different depths and make it non-planar.
    // Turn it off for this synthetic pick sequence (the status reports the real
    // current value, so this never toggles blind).
    var snapStatus = await status();
    if (snapStatus.snapEnabled) {
      await invoke('cad_command', { command: 'OSNAP' });
      await waitFor(function (s) { return s.snapEnabled === false; }, 'osnap off', 5000);
    }
    box.snapEnabled = (await status()).snapEnabled;

    var baseOutliner = await outliner();
    var maxId = 0;
    (baseOutliner.rows || []).forEach(function (row) {
      if (typeof row.id === 'number' && row.id > maxId) maxId = row.id;
    });
    box.baseMaxId = maxId;
    box.baseRows = (baseOutliner.rows || []).length;

    // Third body: a collinear two-segment PLINE path. The two wall quads that
    // meet at the junction are coplanar and carry different source keys, so
    // erasing their shared interior edge merges them into one face (triangles
    // unchanged). UNDO restores the two faces.
    await draw('RECTANG', [[0.26, 0.38], [0.34, 0.46]]);
    await draw('PLINE', [[0.30, 0.42], [0.30, 0.30], [0.30, 0.18]]);
    var edgeBodyId = await followMePolylines(maxId);
    await eraseSharedEdge(edgeBodyId, 0.30, 0.30);

    // Mesh #1: rectangle profile + straight LINE path, both new rows.
    await draw('RECTANG', [[0.18, 0.55], [0.28, 0.65]]);
    await draw('LINE', [[0.23, 0.60], [0.12, 0.78]]);
    var mesh1Id = await followMe(maxId);

    // Mesh #2: a second pair, at a different place.
    await draw('RECTANG', [[0.42, 0.45], [0.52, 0.55]]);
    await draw('LINE', [[0.47, 0.50], [0.47, 0.30]]);
    var mesh2Id = await followMe(maxId);

    // LINE on a face (concept domain only): draw a plan segment across the
    // second body's tube. The command projects it onto the parallel wall plane,
    // splits that source face into two, and keeps the mesh closed.
    var splitMeshId = mesh2Id;
    if (splitMeshId) {
      var splitBefore = await meshStats(splitMeshId);
      await draw('LINE', [[0.40, 0.40], [0.54, 0.40]]);
      var splitAfter = await meshStats(splitMeshId);
      box.faceSplit = {
        entity: splitMeshId,
        facesBefore: splitBefore.faces,
        facesAfter: splitAfter.faces,
        trianglesBefore: splitBefore.triangles,
        trianglesAfter: splitAfter.triangles,
        error: splitAfter.error || null
      };
      box.faceSplitOk = Boolean(
        Number.isFinite(splitBefore.faces) &&
        splitAfter.faces === splitBefore.faces + 1 &&
        splitAfter.triangles > splitBefore.triangles
      );
    } else {
      box.faceSplitOk = false;
    }

    // Eraser face slice on the second Follow Me body, before Union: the sweep
    // tube's centreline midpoint is a top wall in the plan view.
    await eraseOneFace([[0.47, 0.42], [0.45, 0.38], [0.49, 0.38], [0.47, 0.34], [0.44, 0.43]]);

    // Union exactly the two Follow Me bodies returned above: the third body
    // (the edge-merge fixture) is not an operand and must survive untouched.
    var operands = [mesh1Id, mesh2Id];
    var selectedMeshes = await selectIds(operands, 2, 'AcDbSubDMesh');
    box.meshSelection = selectedMeshes && selectedMeshes.selection.count;
    var beforeUnion = await status();
    var beforeIds = ((await outliner()).rows || []).map(function (row) { return row.id; });
    await invoke('cad_command', { command: 'UNION' });
    var unionSettled = await waitForUnion(
      mesh1Id, mesh2Id, beforeIds, beforeUnion.entityCount, maxId);
    var afterUnion = unionSettled.status;
    // One further read is the recorded evidence; the gate recomputes the same
    // identity facts from it.
    var outAfter = await outliner();
    var unionAfter = unionFacts(outAfter.rows || [],
      beforeIds, mesh1Id, mesh2Id, maxId);
    box.union = {
      pair: operands,
      before: beforeUnion.entityCount,
      after: afterUnion && afterUnion.entityCount,
      error: afterUnion && afterUnion.error,
      operandsGone: unionAfter.operandsGone,
      newRowIds: unionAfter.newRowIds,
      resultId: unionAfter.resultId,
      meshRows: unionAfter.meshRows
    };
    if (!unionSettled.settled) {
      box.failed = 'union did not settle on identity';
    }
    // Closed coplanar LINE loop: three concept-domain lines close a triangle and
    // the third commit inserts one open face row with a loop:face key. The face
    // is selectable from the outliner; PAINT Red then creates the document
    // material row (the face-key assignment is pinned by the Rust contract).
    var beforeLoop = await status();
    await draw('LINE', [[0.14, 0.58], [0.20, 0.58]]);
    await draw('LINE', [[0.20, 0.58], [0.20, 0.64]]);
    await drawClosingLine([[0.20, 0.64], [0.14, 0.58]]);
    await sleep(600);
    var loopOut = await outliner();
    var loopRows = rowsAfter(loopOut, maxId, 'AcDbSubDMesh');
    var loopId = loopRows.length ? loopRows[loopRows.length - 1].id : null;
    var loopStats = loopId ? await meshStats(loopId) : { faces: null, triangles: null };
    var afterLoop = await status();
    box.loopFace = {
      entity: loopId,
      faces: loopStats.faces,
      triangles: loopStats.triangles,
      entityRows: afterLoop.entityCount - beforeLoop.entityCount
    };
    box.loopFaceOk = Boolean(
      loopId &&
      loopStats.faces === 1 &&
      loopStats.triangles === 1 &&
      afterLoop.entityCount - beforeLoop.entityCount >= 4
    );

    // Paint the row. First try the face interior (a face sub-element key); fall
    // back to the whole row if the pick lands on the imported house instead.
    var loopKey = null;
    for (var loopPoint of [[0.18, 0.60], [0.17, 0.605], [0.185, 0.615]]) {
      await clickFrac(loopPoint[0], loopPoint[1]);
      await sleep(280);
      var loopPicked = await status();
      var loopSelection = selectionRows(loopPicked);
      if (Number(loopSelection.id) === loopId && loopSelection.sub_element &&
          loopSelection.sub_element.indexOf('loop:face:') === 0) {
        loopKey = loopSelection.sub_element;
        break;
      }
    }
    if (!loopKey && loopId) {
      await selectEntity(loopId);
    }
    await invoke('cad_command', { command: 'PAINT Red' });
    var red = null;
    for (var paintAttempt = 0; paintAttempt < 20; paintAttempt += 1) {
      var materials = await invoke('cad_materials');
      red = (materials.materials || []).find(function (row) { return row.name === 'Red'; });
      if (red) break;
      await sleep(150);
    }
    box.loopPaint = {
      entity: loopId,
      faceKey: loopKey,
      material: red ? red.name : null
    };
    box.loopPaintOk = Boolean(red);

    box.end = {
      count: afterUnion && afterUnion.entityCount,
      error: afterUnion && afterUnion.error,
      domain: afterUnion && afterUnion.applicationDomain
    };
    box.ok = Boolean(
      box.union &&
      box.union.after === box.union.before - 1 &&
      box.union.operandsGone &&
      box.union.newRowIds.length === 1 &&
      box.union.resultId &&
      !box.union.error &&
      box.eraseOk &&
      box.edgeEraseOk &&
      box.faceSplitOk &&
      box.loopFaceOk &&
      box.loopPaintOk
    );
    return box.ok ? 'concept-linux-ok' : 'concept-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
