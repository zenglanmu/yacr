/*
 * Round-6 BIM UI evidence probe (evaluated by `YACR_PROBE_CAD_SCRIPT_FILE`
 * inside the real Linux WebView of `yacr`).
 *
 * Mode comes from the runner prelude (`window.__YACR_R6_MODE`):
 *   - `icons`: click the 建筑 ribbon tab (colorful BIM tool icons);
 *   - `workplane`: run WORKPLANESET Z 0 + WORKPLANESHOW ON, click 视图;
 *   - `cover`: click 结构 tab and the 保护层 ribbon row, wait for the panel.
 * The probe records command acks, the status workPlaneVisible flag and the
 * panel text under `window.__yacr_cad_script`. DOM clicks are synthetic.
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
      box.commands.push({ command: command, error: String(error).slice(0, 300) });
      return false;
    }
  }
  var before = await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  box.entityBefore = before.entityCount;
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  box.ribbonTabs = Array.from(document.querySelectorAll('.ribbon-tab')).map(function (el) { return (el.textContent || '').trim(); });

  var mode = (typeof window.__YACR_R6_MODE === 'string') ? window.__YACR_R6_MODE : 'icons';
  box.mode = mode;

  function clickTab(label) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedTab = label; return true; }
    box.ribbonTabsAfter = tabs.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }
  function clickButton(label) {
    var buttons = Array.from(document.querySelectorAll('.ribbon-button'));
    var target = buttons.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedButton = label; return true; }
    box.ribbonButtons = buttons.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }

  if (mode === 'workplane') {
    await run('WORKPLANESET Z 0');
    await sleep(300);
    await run('WORKPLANESHOW ON');
    await sleep(600);
    var s = await status();
    box.ucs = s.ucs || null;
    box.workPlaneVisible = s.ucs ? s.ucs.workPlaneVisible : null;
    box.overlay = document.querySelector('.work-plane-overlay, [data-work-plane-overlay]') !== null;
    box.overlaySvg = document.querySelectorAll('.work-plane-overlay svg, [data-work-plane-overlay] svg').length;
    clickTab('视图');
    await sleep(500);
  } else if (mode === 'cover') {
    clickTab('结构');
    await sleep(500);
    box.ribbonText = Array.from(document.querySelectorAll('.ribbon-panel'))
      .map(function (el) { return (el.textContent || '').trim(); }).slice(0, 40);
    clickButton('保护层');
    await sleep(900);
    var panel = document.querySelector('.bim-cover');
    box.coverPanelPresent = panel !== null;
    box.coverPanelText = panel ? (panel.textContent || '').slice(0, 400) : null;
  } else {
    clickTab('建筑');
    await sleep(600);
    box.coloredIcons = document.querySelectorAll('.ribbon-button svg [fill^="#"], .ribbon-button svg [stroke^="#"]').length;
    box.ribbonButtons = Array.from(document.querySelectorAll('.ribbon-button'))
      .slice(0, 30).map(function (el) { return (el.textContent || '').trim(); });
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
