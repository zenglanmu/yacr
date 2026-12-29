/*
 * Round-9 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode comes from window.__YACR_R9_MODE:
 *   - `link`: 插入 tab → 链接 IFC opens the link panel, fills the synthetic
 *     fixture path and clicks 链接 IFC, recording entityCount before/after.
 *   - `worksets`: 管理 tab → 工作集 opens the worksets panel, fills a name,
 *     clicks 应用 (WORKSETS ...) and 同步 (SYNC).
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
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R9_MODE === 'string') ? window.__YACR_R9_MODE : 'link';
  box.mode = mode;

  if (mode === 'link') {
    var s0 = await status();
    box.entitiesBefore = s0.entityCount;
    clickTab('插入');
    await sleep(500);
    clickButton('链接 IFC');
    await sleep(900);
    var panel = document.querySelector('.bim-link');
    box.linkPanelPresent = panel !== null;
    box.linkPanelText = panel ? (panel.textContent || '').slice(0, 240) : null;
    if (panel && typeof panel.scrollIntoView === 'function') { panel.scrollIntoView({ block: 'center' }); }
    await sleep(300);
    setInput(document.querySelector('.bim-link__path'),
      '/home/zenglanmu/sources/rust/yacr/fixtures/ifc/synthetic-wall.ifc');
    await sleep(400);
    var btn = document.querySelector('.bim-link__actions button');
    if (btn) { btn.click(); box.clickedLink = true; }
    await sleep(1800);
    var s1 = await status();
    box.entitiesAfter = s1.entityCount;
    box.commitLog = Array.isArray(s1.commandLog) ? s1.commandLog.slice(-3) : null;
  } else {
    clickTab('协作');
    await sleep(500);
    clickButton('工作集');
    await sleep(900);
    var panel2 = document.querySelector('.bim-worksets');
    box.worksetsPanelPresent = panel2 !== null;
    box.worksetsPanelText = panel2 ? (panel2.textContent || '').slice(0, 240) : null;
    if (panel2 && typeof panel2.scrollIntoView === 'function') { panel2.scrollIntoView({ block: 'center' }); }
    await sleep(300);
    setInput(document.querySelector('.bim-worksets__name'), 'Main Model');
    await sleep(300);
    var buttons = Array.from(document.querySelectorAll('.bim-worksets__actions button'));
    if (buttons[0]) { buttons[0].click(); box.clickedApply = true; }
    await sleep(700);
    if (buttons[1]) { buttons[1].click(); box.clickedSync = true; }
    await sleep(700);
    var s2 = await status();
    box.commitLog = Array.isArray(s2.commandLog) ? s2.commandLog.slice(-4) : null;
  }
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
