/*
 * Round-29 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R29_MODE: units | tools | families.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  box.steps = [];
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') { box.failed = 'no-tauri-internals'; return 'no-tauri-internals'; }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now(); var last = null;
    while (Date.now() - started < (timeout || 15000)) { last = await status(); if (predicate(last)) return last; await sleep(150); }
    box.steps.push({ step: label, timeout: true }); return last;
  }
  box.commands = [];
  async function run(command) {
    try { var ack = await invoke('cad_command', { command: command }); box.commands.push({ command: command, ack: String(JSON.stringify(ack)).slice(0, 100) }); }
    catch (error) { box.commands.push({ command: command, error: String(error).slice(0, 200) }); }
  }
  function clickTab(label) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedTab = label; return true; }
    box.tabLabels = tabs.map(function (el) { return (el.textContent || '').trim(); }); return false;
  }
  function clickButton(label) {
    var buttons = Array.from(document.querySelectorAll('.ribbon-button'));
    var target = buttons.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedButton = label; return true; }
    box.ribbonButtons = buttons.map(function (el) { return (el.textContent || '').trim(); }); return false;
  }
  function reveal(el) { if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' }); }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R29_MODE === 'string') ? window.__YACR_R29_MODE : 'units';
  box.mode = mode;

  if (mode === 'units') {
    clickTab('管理'); await sleep(600);
    clickButton('项目单位'); await sleep(900);
    var dlg = document.querySelector('.units-dialog');
    box.dialogPresent = dlg !== null;
    box.ariaModal = dlg ? dlg.getAttribute('aria-modal') : null;
    box.role = dlg ? dlg.getAttribute('role') : null;
    box.active = document.activeElement ? { tag: document.activeElement.tagName.toLowerCase(), cls: document.activeElement.className, tagName: document.activeElement.getAttribute('aria-label') || '' } : null;
    box.activeInside = dlg ? dlg.contains(document.activeElement) : false;
    box.dialogText = dlg ? (dlg.textContent || '').trim().slice(0, 160) : null;
    reveal(dlg);
    await sleep(300);
  } else if (mode === 'tools') {
    clickTab('注释'); await sleep(600);
    clickButton('注释工具'); await sleep(900);
    var panel = document.querySelector('.bim-annotationtools');
    box.panelPresent = panel !== null;
    var inputs = panel ? Array.from(panel.querySelectorAll('input')) : [];
    box.inputCount = inputs.length;
    box.inputHeights = inputs.slice(0, 5).map(function (el) { return Math.round(el.getBoundingClientRect().height); });
    box.inputTitles = inputs.slice(0, 5).map(function (el) { return el.getAttribute('title') || ''; });
    box.groups = panel ? panel.querySelectorAll('.bim-annotationtools__group').length : 0;
    reveal(panel);
    await sleep(300);
  } else {
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(900);
    var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
    var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '族'; });
    if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
    await sleep(900);
    var panel2 = document.querySelector('.bim-families');
    box.panelPresent = panel2 !== null;
    var inputs2 = panel2 ? Array.from(panel2.querySelectorAll('input')) : [];
    box.inputTitles = inputs2.slice(0, 6).map(function (el) { return el.getAttribute('title') || ''; });
    box.inputAriaInvalid = inputs2.slice(0, 6).map(function (el) { return el.getAttribute('aria-invalid'); });
    box.emptyPresence = panel2 ? panel2.querySelectorAll('[role="status"]').length : 0;
    reveal(panel2);
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
