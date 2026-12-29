/*
 * Round-3 BIM UI evidence probe (evaluated by `YACR_PROBE_CAD_SCRIPT_FILE`
 * inside the real Linux WebView of `yacr`).
 *
 * Switches the opened document to the `bim` domain, creates the round-3 steel
 * fabrication elements (`PLATE`, `BOLTS`, `WELDS`) and a small MEP scene, runs
 * the read-only `SYSTEMBROWSER` / `CHECKSYSTEMS` reports, clicks the ribbon tab
 * named by the runner's prelude (`window.__YACR_R3_TAB`: `钢` or `系统`) and
 * records the command acks, DOM tab names and entity counts under
 * `window.__yacr_cad_script`.
 *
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
  async function status() { return invoke('cad_status'); }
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
  async function run(command, record) {
    try {
      var ack = await invoke('cad_command', { command: command });
      var text = String(JSON.stringify(ack));
      box.commands.push({ command: command, ack: text.slice(0, record ? 1200 : 200) });
      return ack;
    } catch (error) {
      box.commands.push({ command: command, error: String(error).slice(0, 400) });
      return null;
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
    'PLATE 0 0 4 2 0.25 Plate A',
    'BOLTS 0 0 4 0 1 0.5 1 3 Bolt row',
    'WELDS 0 0 0 2 0 0 0.5 Weld A',
    'DUCT 0 6 0 2 6 0 0.4 0.2 D1',
    'DUCT 2 6 0 4 6 0 0.4 0.2 D2',
    'PIPE 0 8 0 3 8 0 0.2 P1',
    'MECHANICALEQUIPMENT 10 6 1 1 1 AHU 1'
  ];
  for (var index = 0; index < commands.length; index += 1) {
    await run(commands[index], false);
    await sleep(220);
  }
  var browser = await run('SYSTEMBROWSER', true);
  await sleep(250);
  var check = await run('CHECKSYSTEMS', true);
  await sleep(250);
  box.systemBrowser = browser;
  box.checkSystems = check;
  var after = await waitFor(function (s) {
    return typeof s.entityCount === 'number' && s.entityCount > before.entityCount;
  }, 'entities created', 15000);
  box.entityAfter = after.entityCount;

  try { await invoke('cad_command', { command: 'ZOOM EXTENTS' }); } catch (error) {}
  await sleep(500);

  var tab = (typeof window.__YACR_R3_TAB === 'string') ? window.__YACR_R3_TAB : '钢';
  var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
  box.ribbonTabs = tabs.map(function (element) { return (element.textContent || '').trim(); });
  var target = tabs.find(function (element) {
    return (element.textContent || '').trim() === tab;
  });
  if (target) { target.click(); box.clickedTab = tab; }
  await sleep(500);
  var activeTab = document.querySelector('.ribbon-tab[aria-selected="true"], .ribbon-tab.is-active, .ribbon-tab--active');
  box.activeTab = activeTab ? (activeTab.textContent || '').trim() : null;
  box.ribbonText = Array.from(document.querySelectorAll('.ribbon-panel, .ribbon-item, .ribbon-button'))
    .map(function (element) { return (element.textContent || '').trim(); })
    .filter(function (text) { return text.length > 0; })
    .slice(0, 120);
  box.done = true;
  return JSON.stringify(box);
})();
