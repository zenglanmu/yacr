/*
 * Round-2 BIM UI evidence probe (evaluated by `YACR_PROBE_CAD_SCRIPT_FILE`
 * inside the real Linux WebView of `yacr`).
 *
 * Switches the opened document to the `bim` domain, builds a scene with the
 * round-1 and round-2 typed commands through the ordinary `cad_command` wire,
 * binds the opened drawing's four LINE rows as a ROOM + BIMZONE + HVACZONE,
 * writes one COLORFILLLEGEND, selects the wall for the options bar and
 * optionally starts a tool so the options bar shows its real parameters. The
 * prelude this runner prepends sets `window.__YACR_R2_TAB`,
 * `window.__YACR_R2_PB`, `window.__YACR_R2_3D` and `window.__YACR_R2_TOOL`.
 *
 * All command acks and errors are recorded under `window.__yacr_cad_script`.
 * DOM interaction is synthetic (no OS mouse/keyboard); the PNG is written by
 * the app's own `cad_capture_full` driver.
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
      await sleep(150);
    }
    box.steps.push({ step: label, timeout: true, entities: last && last.entityCount });
    return last;
  }
  box.commands = [];
  async function run(command) {
    try {
      var ack = await invoke('cad_command', { command: command });
      box.commands.push({ command: command, ack: String(JSON.stringify(ack)).slice(0, 200) });
      return true;
    } catch (error) {
      box.commands.push({ command: command, error: String(error).slice(0, 240) });
      return false;
    }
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
  // Draw one closed four-edge rectangle with the real LINE capture (synthetic
  // pointer events on the native input surface; no OS mouse).
  async function drawRectangle() {
    var beforeDraw = await status();
    await invoke('cad_command', { command: 'LINE' });
    var started = await waitFor(function (s) { return s.tool != null; }, 'line tool', 6000);
    if (!started || !started.tool) { box.rectangle = 'no-line-tool'; return false; }
    var points = [[0.28, 0.32], [0.50, 0.32], [0.50, 0.62], [0.28, 0.62], [0.28, 0.32]];
    for (var i = 0; i < points.length; i += 1) {
      clickFrac(points[i][0], points[i][1]);
      await sleep(150);
    }
    await invoke('cad_command', { command: 'CONFIRM' });
    var drawn = await waitFor(function (s) {
      return s.tool == null && s.entityCount >= beforeDraw.entityCount + 4;
    }, 'rectangle lines', 12000);
    box.rectangle = { before: beforeDraw.entityCount, after: drawn && drawn.entityCount };
    await sleep(400);
    return Boolean(drawn && drawn.tool == null && drawn.entityCount >= beforeDraw.entityCount + 4);
  }
  async function selectLineRows() {
    try {
      var outliner = await invoke('cad_outliner');
      var rows = (outliner.rows || []).filter(function (row) {
        return row.kind === 'entity' && row.selectable && row.selectIds
          && row.selectIds.length === 1 && typeof row.label === 'string'
          && row.label.indexOf('AcDbLine') >= 0;
      });
      if (rows.length < 4) return false;
      // Prefer the four newest LINE rows (the drawn rectangle) when present.
      var sorted = rows.slice().sort(function (a, b) { return b.id - a.id; });
      var ids = sorted.slice(0, 4).map(function (row) { return row.selectIds[0]; });
      await invoke('cad_select_entities', { entityIds: ids });
      await sleep(350);
      box.selectedLines = ids;
      return true;
    } catch (error) {
      box.selectLineError = String(error).slice(0, 200);
      return false;
    }
  }

  var before = await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0
      && typeof s.entityCount === 'number' && s.entityCount >= 4;
  }, 'document', 25000);
  if (box.steps.length > 0) { box.failed = 'no-document'; return 'no-document'; }
  box.entityBefore = before.entityCount;
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);

  // Round-1 solids and the round-2 view/site commands.
  var commands = [
    'WALL 0 0 6 0 0.2 3',
    'RAILING 0 2 6 2 1.1 1.0',
    'TRUSS 0 4.5 6 4.5 1.5 4',
    'BUILDINGPAD 0 8 4 12 0.5 Pad A',
    'CALLOUT 0 0 6 6 Detail A',
    'MECHANICALEQUIPMENT 9 3 1.2 1.0 1.5'
  ];
  for (var index = 0; index < commands.length; index += 1) {
    await run(commands[index]);
    await sleep(220);
  }
  // Draw one closed rectangle with the real LINE capture, then bind its four
  // LINE rows as a room, a zone and an HVAC zone and write the color fill legend.
  await drawRectangle();
  await sleep(400);
  if (await selectLineRows()) {
    await run('ROOM Room A');
    await sleep(250);
  }
  if (await selectLineRows()) {
    await run('BIMZONE Zone A');
    await sleep(250);
  }
  if (await selectLineRows()) {
    await run('HVACZONE HVAC A');
    await sleep(250);
  }
  await run('COLORFILLLEGEND 14 10 Legend');
  await sleep(250);
  var after = await waitFor(function (s) {
    return typeof s.entityCount === 'number' && s.entityCount > before.entityCount;
  }, 'entities created', 15000);
  box.entityAfter = after.entityCount;

  // Select the wall (first solid row) for the options bar context.
  try {
    var outliner2 = await invoke('cad_outliner');
    var rows2 = (outliner2.rows || []).filter(function (row) {
      return row.kind === 'entity' && row.selectable && row.selectIds
        && row.selectIds.length === 1 && typeof row.label === 'string';
    });
    var solid = rows2.find(function (row) {
      return row.label.indexOf('3dSolid') >= 0 || row.label.indexOf('3DSOLID') >= 0;
    });
    if (solid) {
      await invoke('cad_select_entities', { entityIds: solid.selectIds });
      box.selected = solid.label;
      await sleep(400);
    }
  } catch (error) {
    box.selectError = String(error).slice(0, 240);
  }

  try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) {}
  await sleep(500);
  if (window.__YACR_R2_3D === true) {
    try { await invoke('cad_command', { command: 'SWITCH2D3D' }); } catch (error) {}
    await sleep(600);
    try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) {}
    await sleep(600);
  }
  if (typeof window.__YACR_R2_TOOL === 'string' && window.__YACR_R2_TOOL.length > 0) {
    await run(window.__YACR_R2_TOOL);
    await sleep(700);
    var toolState = await status();
    box.tool = toolState.tool || null;
  }

  var tab = (typeof window.__YACR_R2_TAB === 'string') ? window.__YACR_R2_TAB : null;
  if (tab) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (element) {
      return (element.textContent || '').trim() === tab;
    });
    if (target) { target.click(); box.clickedTab = tab; }
    else { box.ribbonTabs = tabs.map(function (e) { return (e.textContent || '').trim(); }); }
    await sleep(400);
  }
  var pbTab = (typeof window.__YACR_R2_PB === 'string') ? window.__YACR_R2_PB : null;
  if (pbTab) {
    var pbTabs = Array.from(document.querySelectorAll('.bim-dock__tab'));
    var pbTarget = pbTabs.find(function (element) {
      return (element.textContent || '').trim() === pbTab;
    });
    if (pbTarget) { pbTarget.click(); box.clickedPbTab = pbTab; }
    await sleep(400);
  }
  box.optionsBarTitle = (document.querySelector('.bim-optionsbar__title') || {}).textContent || null;
  box.optionsBarParams = document.querySelectorAll('.bim-optionsbar__params .parameter, .bim-optionsbar__params [class*="parameter"]').length;
  box.optionsBarPresent = document.querySelector('.bim-optionsbar') !== null;
  box.done = true;
  return JSON.stringify(box);
})();
