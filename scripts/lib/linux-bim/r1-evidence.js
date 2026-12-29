/*
 * Round-1 BIM UI evidence probe (evaluated by `YACR_PROBE_CAD_SCRIPT_FILE`
 * inside the real Linux WebView of `yacr`).
 *
 * It switches the opened document's application domain to `bim`, creates one
 * scene with the round-1 BIM commands through the ordinary `cad_command` wire,
 * selects the created wall so the options bar shows its contextual title, fits
 * the view and optionally clicks a ribbon tab / project-browser tab. The
 * prelude this runner prepends sets `window.__YACR_R1_TAB`,
 * `window.__YACR_R1_PB` and `window.__YACR_R1_3D`.
 *
 * The read-back (`window.__yacr_cad_script`) records the real command acks,
 * the entity count before/after, the selected outliner row and the clicked tab.
 * All DOM interaction is synthetic (no OS mouse/keyboard); the PNG is written
 * by the app's own `cad_capture_full` driver, never a system screenshot tool.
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

  var before = await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0
      && typeof s.entityCount === 'number' && s.entityCount >= 4;
  }, 'document', 25000);
  if (box.steps.length > 0) { box.failed = 'no-document'; return 'no-document'; }
  box.entityBefore = before.entityCount;

  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);

  var commands = [
    'WALL 0 0 6 0 0.2 3',
    'WALLFOUNDATION 0 0 6 0 0.6 0.3',
    'RAILING 0 2 6 2 1.1 1.0',
    'TRUSS 0 4.5 6 4.5 1.5 4',
    'PILEFOUNDATION 8 0 0.5 3',
    'REBAR 0 0 0.6 6 0 0.6 0.05',
    'REBARSET 0 0 6 0 1.0 0.04 0.5',
    'MECHANICALEQUIPMENT 9 3 1.2 1.0 1.5',
    'PLUMBINGFIXTURE 11 3 0.8 0.8 1.0',
    'ELECTRICALEQUIPMENT 9 5 0.6 0.4 1.2',
    'LIGHTINGFIXTURE 11 5 0.6 0.6 0.2',
    'DUCTFITTING 0 7 0 0.4 1.2 0.4',
    'PIPEFITTING 3 7 0 0.3 1.0',
    'SYMBOL 12 7 入口'
  ];
  box.commands = [];
  for (var index = 0; index < commands.length; index += 1) {
    var command = commands[index];
    try {
      var ack = await invoke('cad_command', { command: command });
      box.commands.push({ command: command, ack: String(JSON.stringify(ack)).slice(0, 240) });
    } catch (error) {
      box.commands.push({ command: command, error: String(error).slice(0, 240) });
    }
    await sleep(250);
  }
  var after = await waitFor(function (s) {
    return typeof s.entityCount === 'number' && s.entityCount > before.entityCount;
  }, 'entities created', 15000);
  box.entityAfter = after.entityCount;

  try {
    var outliner = await invoke('cad_outliner');
    var rows = (outliner.rows || []).filter(function (row) {
      return row.kind === 'entity' && row.selectable && row.selectIds
        && row.selectIds.length === 1 && typeof row.label === 'string';
    });
    box.outliner = rows.slice(0, 8).map(function (row) { return row.label; });
    var solid = rows.find(function (row) {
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

  try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) { box.zoomError = String(error).slice(0, 120); }
  await sleep(600);
  if (window.__YACR_R1_3D === true) {
    try { await invoke('cad_command', { command: 'SWITCH2D3D' }); } catch (error) { box.switchError = String(error).slice(0, 120); }
    await sleep(600);
    try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) {}
    await sleep(600);
  }

  var tab = (typeof window.__YACR_R1_TAB === 'string') ? window.__YACR_R1_TAB : null;
  if (tab) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (element) {
      return (element.textContent || '').trim() === tab;
    });
    if (target) {
      target.click();
      box.clickedTab = tab;
    } else {
      box.ribbonTabs = tabs.map(function (element) { return (element.textContent || '').trim(); });
    }
    await sleep(400);
  }
  var pbTab = (typeof window.__YACR_R1_PB === 'string') ? window.__YACR_R1_PB : null;
  if (pbTab) {
    var pbTabs = Array.from(document.querySelectorAll('.bim-dock__tab'));
    var pbTarget = pbTabs.find(function (element) {
      return (element.textContent || '').trim() === pbTab;
    });
    if (pbTarget) {
      pbTarget.click();
      box.clickedPbTab = pbTab;
    } else {
      box.projectBrowserTabs = pbTabs.map(function (element) { return (element.textContent || '').trim(); });
    }
    await sleep(400);
  }
  box.optionsBarTitle = (document.querySelector('.bim-optionsbar__title') || {}).textContent || null;
  box.optionsBarPresent = document.querySelector('.bim-optionsbar') !== null;
  box.done = true;
  return JSON.stringify(box);
})();
