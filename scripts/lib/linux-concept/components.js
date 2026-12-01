/*
 * The Linux-client **Components / MAKEUNIQUE** sequence, evaluated by
 * `YACR_PROBE_CAD_SCRIPT_FILE` inside the real Tauri WebView of `yacr`.
 *
 * What it does (all against the real opened document; the default fixture is the
 * committed `fixtures/dwg/synthetic-four-lines.dwg`):
 *   - switches the document's `application_domain` to `concept` through the same
 *     shared sink the dock switcher uses;
 *   - selects one existing model LINE from `cad_outliner`, defines a block from
 *     it with the typed `BLOCK <name>` capture (one synthetic base-point click),
 *     then places a second reference with the typed `INSERT <name>` capture —
 *     two INSERTs from one definition, built through the real commands;
 *   - selects exactly one INSERT from its `cad_outliner` row (`kind === "insert"`)
 *     and runs `MAKEUNIQUE`;
 *   - reads `cad_status.blocks` verbatim: the block count must grow by one, a
 *     `"<source> unique"` row must appear, the original definition must still be
 *     present, and the other reference must stay on it;
 *   - `UNDO` must restore the old block count, `REDO` must restore the clone, and
 *     a typed `INSERT "<new name>"` must place a third reference on the clone.
 *
 * This is evidence-only and default OFF. It never drives the kernel/evdev/XInput
 * path and never fakes a status: every number/name is read from `cad_status` or
 * `cad_outliner` on the real Linux host. `scripts/linux-concept-evidence.sh
 * --sequence components` runs it and gates on the logged JSON. If the opened
 * document has no model LINE, the script fails honestly instead of inventing a
 * block.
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
  async function outliner() {
    return invoke('cad_outliner');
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
  async function waitToolStart(label, timeout) {
    var started = Date.now();
    var last = null;
    var phase = 0;
    while (Date.now() - started < (timeout || 6000)) {
      phase += 1;
      nudgePointer(0.5 + (phase % 3) * 0.0007, 0.5 + (phase % 5) * 0.0005);
      last = await status();
      if (last.tool != null) return last;
      await sleep(150);
    }
    box.steps.push({ step: label, timeout: true, count: last && last.entityCount });
    return last;
  }
  // A zero-point BeginDraw submitted right after an edit can be admitted but not
  // arm on the first pass; re-sending the same selector is idempotent. Record the
  // retry instead of pretending the first attempt worked.
  async function startCapture(command, label) {
    var started = null;
    var ack = null;
    var attempts = 0;
    for (var attempt = 0; attempt < 2; attempt += 1) {
      attempts += 1;
      try {
        ack = await invoke('cad_command', { command: command });
      } catch (error) {
        ack = 'threw: ' + String(error);
      }
      started = await waitToolStart(label + ' start ' + attempt, 6000);
      if (started && started.tool != null) break;
      await sleep(400);
    }
    if (attempts > 1) box.steps.push({ step: label + ' start retried', attempts: attempts });
    if (!started || started.tool == null) {
      box.steps.push({ step: label + ' start', failed: true, ack: ack, error: started && started.error });
    }
    return started;
  }
  async function capturePoint(command, label, point) {
    var started = await startCapture(command, label);
    if (!started || started.tool == null) return { started: false, status: started };
    var before = started;
    if (!clickFrac(point[0], point[1])) return { started: true, status: before };
    await sleep(300);
    var after = await waitFor(function (s) {
      return s.tool == null && s.entityCount === before.entityCount + 1;
    }, label + ' commit', 15000);
    box.steps.push({
      step: label,
      before: before.entityCount,
      after: after && after.entityCount,
      error: after && after.error
    });
    return { started: true, status: after, committed: Boolean(after && after.tool == null && after.entityCount === before.entityCount + 1) };
  }
  function insertRows(out, name) {
    var prefix = name + ' #';
    return (out.rows || []).filter(function (row) {
      return row.kind === 'insert' && typeof row.label === 'string' && row.label.indexOf(prefix) === 0;
    });
  }
  function blockNames(state) {
    return (state.blocks || []).map(function (row) { return row.name; });
  }
  function fail(message) {
    box.failed = message;
    throw new Error(message);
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
    await waitFor(function (s) { return s.applicationDomain === 'concept'; }, 'domain concept', 5000);
    await invoke('cad_standard_view', { view: 'top' });
    await sleep(300);
    // Synthetic picks should not be pulled onto arbitrary existing geometry.
    var snapStatus = await status();
    if (snapStatus.snapEnabled) {
      await invoke('cad_command', { command: 'OSNAP' });
      await waitFor(function (s) { return s.snapEnabled === false; }, 'osnap off', 5000);
    }
    box.snapEnabled = (await status()).snapEnabled;

    // A unique source name: an existing block of the same name would make BLOCK
    // refuse by name, so pick the first free suffix up front.
    var startNames = blockNames(await status());
    var sourceName = 'MuSource';
    var suffix = 1;
    while (startNames.some(function (name) {
      return typeof name === 'string' && name.toLowerCase() === sourceName.toLowerCase();
    })) {
      suffix += 1;
      sourceName = 'MuSource' + suffix;
    }

    // One existing model LINE is the block definition source.
    var startOutliner = await outliner();
    var lines = (startOutliner.rows || []).filter(function (row) {
      return row.kind === 'entity' && row.selectable &&
        typeof row.label === 'string' && row.label.indexOf('AcDbLine') >= 0 &&
        row.selectIds && row.selectIds.length === 1;
    });
    if (lines.length === 0) {
      fail('the opened document has no selectable model LINE to define a block from');
    }
    var lineId = lines[0].selectIds[0];
    await invoke('cad_select_entities', { entityIds: [lineId] });
    await waitFor(function (s) { return s.selection && s.selection.count === 1; }, 'select source line', 5000);

    var define = await capturePoint('BLOCK ' + sourceName, 'BLOCK', [0.55, 0.55]);
    if (!define.committed) fail('BLOCK ' + sourceName + ' did not commit');

    var place = await capturePoint('INSERT ' + sourceName, 'INSERT', [0.65, 0.55]);
    if (!place.committed) fail('INSERT ' + sourceName + ' did not commit');

    var twoUp = await outliner();
    var sourceRows = insertRows(twoUp, sourceName);
    box.twoInstances = {
      source: sourceName,
      rows: sourceRows.map(function (row) { return { id: row.id, label: row.label }; }),
      count: sourceRows.length
    };
    if (sourceRows.length !== 2) {
      fail('expected two INSERT rows for ' + sourceName + ', got ' + sourceRows.length);
    }

    // Select exactly one INSERT through its outliner row, then make it unique.
    await invoke('cad_select_entities', { entityIds: sourceRows[0].selectIds });
    await waitFor(function (s) { return s.selection && s.selection.count === 1; }, 'select one insert', 5000);
    var before = await status();
    var beforeNames = blockNames(before);
    var selectedId = sourceRows[0].id;

    await invoke('cad_command', { command: 'MAKEUNIQUE' });
    var after = await waitFor(function (s) {
      return (s.blocks || []).length === beforeNames.length + 1;
    }, 'makeunique commit', 12000);

    var afterNames = blockNames(after);
    var newNames = afterNames.filter(function (name) { return beforeNames.indexOf(name) < 0; });
    var newName = newNames.length === 1 ? newNames[0] : null;
    var afterOutliner = await outliner();
    var originalRows = insertRows(afterOutliner, sourceName);
    var newRows = newName ? insertRows(afterOutliner, newName) : [];

    box.makeUnique = {
      selectedId: selectedId,
      blocksBefore: beforeNames,
      blocksAfter: afterNames,
      newName: newName,
      originalPresent: beforeNames.indexOf(sourceName) >= 0 && afterNames.indexOf(sourceName) >= 0,
      originalStillHasOneInstance: originalRows.length === 1,
      uniqueInstanceOnNewDefinition: newRows.length === 1,
      error: after && after.error
    };
    if (!newName || newName.indexOf(sourceName + ' unique') !== 0) {
      fail('MAKEUNIQUE did not create a "<source> unique" block: ' + JSON.stringify(newNames));
    }
    if (afterNames.length !== beforeNames.length + 1) {
      fail('block count did not grow by exactly one');
    }
    if (originalRows.length !== 1 || newRows.length !== 1) {
      fail('expected exactly one instance left on each definition, got original=' +
        originalRows.length + ', unique=' + newRows.length);
    }

    // UNDO must restore the old block count (and the original reference target).
    await invoke('cad_command', { command: 'UNDO' });
    var undone = await waitFor(function (s) {
      return (s.blocks || []).length === beforeNames.length;
    }, 'undo makeunique', 10000);
    var undoneNames = blockNames(undone);
    var undoneOutliner = await outliner();
    box.undo = {
      blocks: undoneNames,
      originalRestored: undoneNames.indexOf(sourceName) >= 0,
      cloneGone: undoneNames.indexOf(newName) < 0,
      sourceInstances: insertRows(undoneOutliner, sourceName).length,
      error: undone && undone.error
    };
    if (!box.undo.originalRestored || !box.undo.cloneGone || box.undo.sourceInstances !== 2) {
      fail('UNDO did not restore the original definition and both instances');
    }

    // REDO restores the clone, then the derived name must be INSERT-able.
    await invoke('cad_command', { command: 'REDO' });
    var redone = await waitFor(function (s) {
      return (s.blocks || []).length === beforeNames.length + 1;
    }, 'redo makeunique', 10000);
    box.redo = {
      blocks: blockNames(redone),
      error: redone && redone.error
    };

    var insertNew = await capturePoint('INSERT ' + newName, 'INSERT unique', [0.75, 0.55]);
    if (!insertNew.committed) fail('INSERT "' + newName + '" did not commit');
    var finalOutliner = await outliner();
    var finalNewRows = insertRows(finalOutliner, newName);
    box.insertNewName = {
      name: newName,
      instances: finalNewRows.map(function (row) { return row.id; }),
      error: insertNew.status && insertNew.status.error
    };
    if (finalNewRows.length !== 2) {
      fail('INSERT "' + newName + '" did not add a second reference to the clone');
    }

    box.end = {
      count: insertNew.status && insertNew.status.entityCount,
      error: insertNew.status && insertNew.status.error,
      domain: insertNew.status && insertNew.status.applicationDomain
    };
    box.ok = Boolean(
      box.makeUnique &&
      newName &&
      box.makeUnique.originalPresent &&
      box.makeUnique.originalStillHasOneInstance &&
      box.makeUnique.uniqueInstanceOnNewDefinition &&
      !box.makeUnique.error &&
      box.undo &&
      box.undo.originalRestored &&
      box.undo.cloneGone &&
      box.redo &&
      box.insertNewName &&
      box.insertNewName.instances.length === 2
    );
    return box.ok ? 'components-linux-ok' : 'components-linux-not-ok';
  } catch (error) {
    box.failed = String(error);
    return 'error:' + error;
  }
})();
