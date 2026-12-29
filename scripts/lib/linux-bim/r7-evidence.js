/*
 * Round-7 BIM UI evidence probe (evaluated by `YACR_PROBE_CAD_SCRIPT_FILE`
 * inside the real Linux WebView of `yacr`).
 *
 * Mode comes from the runner prelude (`window.__YACR_R7_MODE`):
 *   - `phasing`: 管理 tab → 阶段 opens the phasing panel; also invokes the
 *     PHASING command through the ordinary cad_command wire.
 *   - `loadfamily`: 插入 tab → 载入族 opens the load-family panel; fills the
 *     synthetic fixture path and clicks 载入族, recording bimFamilies before/after.
 * DOM interaction is synthetic (not an OS mouse); the PNG is written by the
 * app's own `cad_capture_full`.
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
    } catch (error) {
      box.commands.push({ command: command, error: String(error).slice(0, 300) });
    }
  }
  function setInput(el, value) {
    if (!el) return false;
    var setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }
  function clickTab(label) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedTab = label; return true; }
    return false;
  }
  function clickButton(label) {
    var buttons = Array.from(document.querySelectorAll('.ribbon-button'));
    var target = buttons.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedButton = label; return true; }
    box.ribbonButtons = buttons.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }
  var before = await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  box.ribbonTabs = Array.from(document.querySelectorAll('.ribbon-tab'))
    .map(function (el) { return (el.textContent || '').trim(); });
  var mode = (typeof window.__YACR_R7_MODE === 'string') ? window.__YACR_R7_MODE : 'phasing';
  box.mode = mode;

  if (mode === 'phasing') {
    await run('PHASING New Construction');
    await sleep(500);
    clickTab('管理');
    await sleep(500);
    clickButton('阶段');
    await sleep(900);
    var panel = document.querySelector('.bim-phasing');
    box.phasingPanelPresent = panel !== null;
    box.phasingPanelText = panel ? (panel.textContent || '').slice(0, 300) : null;
    var input = document.querySelector('.bim-phasing__name');
    setInput(input, 'New Construction');
    await sleep(300);
  } else {
    var s0 = await status();
    box.familiesBefore = Array.isArray(s0.bimFamilies) ? s0.bimFamilies.length : null;
    clickTab('插入');
    await sleep(500);
    clickButton('载入族');
    await sleep(900);
    var panel2 = document.querySelector('.bim-load-family');
    box.loadFamilyPanelPresent = panel2 !== null;
    box.loadFamilyPanelText = panel2 ? (panel2.textContent || '').slice(0, 300) : null;
    setInput(document.querySelector('.bim-load-family__path'),
      '/home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(400);
    var loadButton = document.querySelector('.bim-load-family__actions button');
    if (loadButton) { loadButton.click(); box.clickedLoad = true; }
    await sleep(1600);
    var s1 = await status();
    box.familiesAfter = Array.isArray(s1.bimFamilies) ? s1.bimFamilies.length : null;
    box.familyNames = Array.isArray(s1.bimFamilies)
      ? s1.bimFamilies.map(function (f) { return f.name; }).slice(0, 8) : null;
  }
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
