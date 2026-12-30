/*
 * Round-30 UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R30_MODE: materials | options | plot.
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
  function clickButton(label, selector) {
    var buttons = Array.from(document.querySelectorAll(selector || '.ribbon-button'));
    var target = buttons.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedButton = label; return true; }
    box.availableButtons = buttons.map(function (el) { return (el.textContent || '').trim(); }).slice(0, 20); return false;
  }
  function reveal(el) { if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' }); }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R30_MODE === 'string') ? window.__YACR_R30_MODE : 'materials';
  box.mode = mode;

  if (mode === 'materials') {
    var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
    var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '材质'; });
    box.moreSummaries = details.map(function (el) { var s = el.querySelector('summary'); return s ? (s.textContent || '').trim() : ''; }).slice(0, 30);
    if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
    await sleep(900);
    var panel = document.querySelector('.concept-materialsPanel');
    box.panelPresent = panel !== null;
    box.wrapperPresent = panel ? panel.closest('.bim-materials-tray') !== null : false;
    box.rootWidth = panel ? Math.round(panel.getBoundingClientRect().width) : 0;
    box.rootDisplay = panel ? getComputedStyle(panel).display : null;
    var tiles = panel ? Array.from(panel.querySelectorAll('button')).map(function (b) { return (b.textContent || '').trim(); }).filter(Boolean) : [];
    box.buttons = tiles.slice(0, 12);
    reveal(panel);
    await sleep(300);
  } else if (mode === 'options') {
    clickTab('文件'); await sleep(700);
    clickButton('选项', '.backstage__nav-item, .backstage button, nav button'); await sleep(900);
    var shell = document.querySelector('.options-shell');
    box.dialogPresent = shell !== null;
    box.ariaRole = shell && shell.closest('[role="dialog"]') ? shell.closest('[role="dialog"]').getAttribute('role') : null;
    box.activeInside = shell ? shell.contains(document.activeElement) : false;
    box.activeClass = document.activeElement ? document.activeElement.className : null;
    box.tabs = shell ? Array.from(shell.querySelectorAll('.options-tab')).map(function (b) { return (b.textContent || '').trim(); }).slice(0, 12) : [];
    reveal(shell);
    await sleep(300);
  } else {
    clickTab('文件'); await sleep(700);
    clickButton('出图', '.backstage__nav-item, .backstage button, nav button'); await sleep(900);
    var plot = document.querySelector('.plot-dialog');
    box.dialogPresent = plot !== null;
    box.ariaModal = plot ? plot.getAttribute('aria-modal') : null;
    box.activeInside = plot ? plot.contains(document.activeElement) : false;
    box.buttons = plot ? Array.from(plot.querySelectorAll('button')).map(function (b) { return (b.textContent || '').trim(); }).filter(Boolean).slice(0, 10) : [];
    reveal(plot);
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
