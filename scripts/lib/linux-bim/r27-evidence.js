/*
 * Round-27 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R27_MODE: assembly | filters | sheets.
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
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R27_MODE === 'string') ? window.__YACR_R27_MODE : 'assembly';
  box.mode = mode;

  if (mode === 'assembly') {
    await run('SELECTALL'); await run('ERASE'); await sleep(700);
    await run('KEYNOTE 1 2 A1');
    await run('SELECTALL');
    await sleep(800);
    var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
    var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '装配'; });
    if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
    await sleep(900);
    var panel = document.querySelector('.bim-assembly');
    var input = panel ? panel.querySelector('.bim-assembly__name') : null;
    var create = panel ? panel.querySelector('.bim-assembly__create') : null;
    if (input) setInput(input, 'Tower A');
    await sleep(400);
    if (create) { create.click(); await sleep(1400); }
    var st = await status();
    box.assemblies = Array.isArray(st.assemblies) ? st.assemblies : null;
    box.rows = panel ? Array.from(panel.querySelectorAll('.bim-assembly__item')).map(function (el) { return (el.textContent || '').trim(); }) : null;
    box.deleteButtons = panel ? panel.querySelectorAll('.bim-assembly__delete').length : 0;
    box.emptyPresent = panel ? panel.querySelector('.bim-assembly__empty') !== null : false;
    reveal(panel);
    await sleep(300);
  } else if (mode === 'filters') {
    var filterButton = Array.from(document.querySelectorAll('button')).find(function (b) { return (b.textContent || '').trim() === '选择过滤器'; });
    box.filterButtonFound = filterButton !== undefined;
    if (filterButton) { filterButton.click(); await sleep(900); }
    var dlg = document.querySelector('.selection-filter');
    box.dialogPresent = dlg !== null;
    box.listboxes = dlg ? dlg.querySelectorAll('[role="listbox"]').length : 0;
    box.options = dlg ? dlg.querySelectorAll('[role="option"]').length : 0;
    box.activeRole = document.activeElement ? document.activeElement.getAttribute('role') : null;
    box.dialogText = dlg ? (dlg.textContent || '').slice(0, 160) : null;
    reveal(dlg);
    await sleep(300);
  } else {
    clickTab('管理'); await sleep(600);
    clickButton('图纸'); await sleep(900);
    var sheet = document.querySelector('.drawing-sheets');
    var row = sheet ? sheet.querySelector('.drawing-sheets__row, .drawing-sheets__line') : null;
    var buttons = row ? Array.from(row.querySelectorAll('.drawing-sheets__action')) : [];
    box.actionTitles = buttons.map(function (b) { return b.getAttribute('title') || b.getAttribute('aria-label') || ''; });
    if (buttons.length >= 3) { buttons[2].click(); await sleep(600); }
    var confirm = sheet ? sheet.querySelector('.drawing-sheets__confirm') : null;
    box.confirmPresent = confirm !== null;
    box.confirmText = confirm ? (confirm.textContent || '').trim().slice(0, 160) : null;
    var confirmButtons = confirm ? Array.from(confirm.querySelectorAll('.drawing-sheets__action')) : [];
    box.confirmTitles = confirmButtons.map(function (b) { return b.getAttribute('title') || b.getAttribute('aria-label') || ''; });
    reveal(confirm || sheet);
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
