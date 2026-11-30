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
  async function draw(tool, points) {
    var before = await status();
    await invoke('cad_command', { command: tool });
    var started = await waitFor(function (s) { return s.tool != null; }, tool + ' start', 5000);
    if (!started || started.tool == null) {
      box.steps.push({ step: tool, startFailed: true, error: started && started.error });
      return started;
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
  async function selectEntity(entityId) {
    await invoke('cad_select_entities', { entityIds: [entityId] });
    return waitFor(function (s) { return s.selection && s.selection.count === 1; },
      'select mesh row ' + entityId, 5000);
  }
  // The Eraser's face behaviour: click one face of the swept tube (the tube's
  // centreline is above the still-present path LINE in a top view), read the
  // whole-row vertices/faces/triangles from `cad_status.selection`, ERASE it,
  // re-select the row to read the product, then UNDO and read it back.
  async function eraseOneFace(points) {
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
  async function followMe(minimumId) {
    var out = await outliner();
    var polys = rowsAfter(out, minimumId, 'AcDbPolyline');
    var lines = rowsAfter(out, minimumId, 'AcDbLine');
    if (polys.length === 0 || lines.length === 0) {
      box.steps.push({ step: 'followme-profile', missing: true, polys: polys.length, lines: lines.length });
      return null;
    }
    var profile = polys[polys.length - 1];
    var path = lines[lines.length - 1];
    var selected = await selectIds(
      profile.selectIds.concat(path.selectIds), 2);
    if (!selected || selected.selection.count !== 2) {
      box.steps.push({ step: 'followme-select', selection: selected && selected.selection.count });
      return null;
    }
    var before = await status();
    var followAck = null;
    // The command is admitted on the wire but applied by the host tick. A submit
    // that lands while the engine is already inside a pass can be deferred until
    // the next pump; re-sending the same zero-point selector is idempotent (it
    // just re-arms the same tool) and makes the evidence deterministic.
    var started = null;
    for (var attempt = 0; attempt < 4 && !(started && started.tool); attempt += 1) {
      try {
        followAck = await invoke('cad_command', { command: 'FOLLOWME' });
      } catch (retryError) {
        followAck = 'threw: ' + String(retryError);
      }
      started = await waitFor(function (s) { return s.tool != null; },
        'followme start ' + attempt, 1500);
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
    }
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount === (before.entityCount + 1);
    }, 'followme commit', 20000);
    box.steps.push({
      step: 'followme',
      profile: profile.label,
      path: path.label,
      before: before.entityCount,
      after: after && after.entityCount,
      error: after && after.error
    });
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

    // Mesh #1: rectangle profile + straight LINE path, both new rows.
    await draw('RECTANG', [[0.18, 0.55], [0.28, 0.65]]);
    await draw('LINE', [[0.23, 0.60], [0.12, 0.78]]);
    await followMe(maxId);

    // Mesh #2: a second pair, at a different place.
    await draw('RECTANG', [[0.42, 0.45], [0.52, 0.55]]);
    await draw('LINE', [[0.47, 0.50], [0.60, 0.35]]);
    await followMe(maxId);

    // Eraser face slice on the second Follow Me body, before Union: the sweep
    // tube's centreline midpoint is a top wall in the plan view.
    await eraseOneFace([[0.521, 0.479], [0.484, 0.446], [0.51, 0.47], [0.50, 0.48], [0.53, 0.45]]);

    // The two new meshes are the rows above the baseline id; union them.
    var out = await outliner();
    var meshes = rowsAfter(out, maxId, 'AcDbSubDMesh');
    box.newMeshRows = meshes.map(function (row) { return { label: row.label, id: row.id }; });
    if (meshes.length < 2) {
      box.failed = 'fewer than two new meshes';
      return 'fewer than two new meshes';
    }
    var pair = meshes.slice(-2);
    var selectedMeshes = await selectIds(
      pair[0].selectIds.concat(pair[1].selectIds), 2, 'AcDbSubDMesh');
    box.meshSelection = selectedMeshes && selectedMeshes.selection.count;
    var beforeUnion = await status();
    await invoke('cad_command', { command: 'UNION' });
    var afterUnion = await waitFor(function (s) {
      return s.tool == null && s.entityCount === (beforeUnion.entityCount - 1);
    }, 'union commit', 30000);
    var outAfter = await outliner();
    box.union = {
      before: beforeUnion.entityCount,
      after: afterUnion && afterUnion.entityCount,
      error: afterUnion && afterUnion.error,
      meshRows: rowsAfter(outAfter, maxId, 'AcDbSubDMesh').map(function (row) { return row.label; })
    };
    box.end = {
      count: afterUnion && afterUnion.entityCount,
      error: afterUnion && afterUnion.error,
      domain: afterUnion && afterUnion.applicationDomain
    };
    box.ok = Boolean(
      box.union &&
      box.union.after === box.union.before - 1 &&
      box.union.meshRows.length === 1 &&
      !box.union.error &&
      box.eraseOk
    );
    return box.ok ? 'concept-linux-ok' : 'concept-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
