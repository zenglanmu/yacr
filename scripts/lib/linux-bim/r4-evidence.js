/*
 * Round-4 BIM System Browser evidence probe (evaluated by
 * `YACR_PROBE_CAD_SCRIPT_FILE` inside the real Linux WebView of `yacr`).
 *
 * Switches the opened document to `bim`, creates a small MEP scene through the
 * ordinary `cad_command` wire, clicks the `系统` ribbon tab, clicks the live
 * `系统浏览器` ribbon action to open the tray panel, reads the panel's DOM text
 * and counters, clicks the first row's Select button, and records the
 * resulting host selection count. All DOM interaction is synthetic (no OS
 * mouse/keyboard); the PNG is written by `cad_capture_full`.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  box.steps = [];
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') {
    box.failed = 'no-tauri-internals';
    return 'no-tauri-internals';
  }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now();
    var last = null;
    while (Date.now() - started < (timeout || 15000)) {
      last = await status();
      if (predicate(last)) return last;
      await sleep(150);
    }
    box.steps.push({ step: label, timeout: true });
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

  var before = await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0
      && typeof s.entityCount === 'number' && s.entityCount >= 4;
  }, 'document', 25000);
  if (box.steps.length > 0) { box.failed = 'no-document'; return 'no-document'; }
  box.entityBefore = before.entityCount;
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);

  var commands = [
    'DUCT 0 6 0 2 6 0 0.4 0.2 D1',
    'DUCT 2 6 0 4 6 0 0.4 0.2 D2',
    'PIPE 0 8 0 3 8 0 0.2 P1',
    'CABLETRAY 0 10 0 2 10 0 0.3 0.1 T1',
    'CONDUIT 0 12 0 2 12 0 0.1 C1',
    'MECHANICALEQUIPMENT 10 6 1 1 1 AHU 1'
  ];
  for (var index = 0; index < commands.length; index += 1) {
    await run(commands[index]);
    await sleep(220);
  }
  var after = await waitFor(function (s) {
    return typeof s.entityCount === 'number' && s.entityCount > before.entityCount;
  }, 'entities created', 15000);
  box.entityAfter = after.entityCount;

  try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) {}
  await sleep(400);

  var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
  var systemsTab = tabs.find(function (el) { return (el.textContent || '').trim() === '系统'; });
  if (systemsTab) { systemsTab.click(); box.clickedTab = '系统'; }
  await sleep(500);
  var buttons = Array.from(document.querySelectorAll('.ribbon-button'));
  box.ribbonButtons = buttons.map(function (el) { return (el.textContent || '').trim(); });
  var browserButton = buttons.find(function (el) {
    return (el.textContent || '').trim() === '系统浏览器';
  });
  if (browserButton) { browserButton.click(); box.clickedBrowser = true; }
  await sleep(1400);

  var panel = document.querySelector('.bim-system-browser');
  box.browserPresent = panel !== null;
  box.browserText = panel ? (panel.textContent || '').slice(0, 800) : null;
  box.browserDisciplines = document.querySelectorAll('.bim-system-browser__discipline').length;
  box.browserCategories = document.querySelectorAll('.bim-system-browser__category').length;
  box.browserRows = document.querySelectorAll('.bim-system-browser__rows > li').length;
  var selectButton = panel ? panel.querySelector('.bim-system-browser__rows button') : null;
  if (selectButton) {
    selectButton.click();
    box.clickedSelect = true;
    await sleep(900);
  }
  var afterSelect = await status();
  box.selection = afterSelect.selection || null;
  box.done = true;
  return JSON.stringify(box);
})();
