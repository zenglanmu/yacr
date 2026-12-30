/*
 * Round-22 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R22_MODE: filters | sheets | legend.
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
  var mode = (typeof window.__YACR_R22_MODE === 'string') ? window.__YACR_R22_MODE : 'filters';
  box.mode = mode;

  if (mode === 'filters') {
    await run('SCOPEBOX 0 0 4 3 Zone');
    await run('VIEWFILTER ADD Boxes scope_box PARAM Name Zone');
    await run('VIEWFILTER APPLY Boxes');
    await sleep(700);
    clickTab('管理'); await sleep(500);
    clickButton('视图过滤器'); await sleep(900);
    var panel = document.querySelector('.bim-viewfilters');
    box.panelPresent = panel !== null;
    box.activeItems = Array.from(document.querySelectorAll('.bim-viewfilters__item.is-active')).map(function (el) { return (el.textContent || '').trim(); });
    var st = await status();
    box.activeViewFilters = Array.isArray(st.activeViewFilters) ? st.activeViewFilters : null;
    reveal(panel);
    await sleep(300);
  } else if (mode === 'sheets') {
    await run('NEWSHEET A3');
    await run('DRAWTITLE TITLE MAIN');
    await sleep(800);
    clickTab('管理'); await sleep(600);
    clickButton('图纸'); await sleep(900);
    var sheet = document.querySelector('.drawing-sheets');
    box.sheetsPanelPresent = sheet !== null;
    box.sheetsText = sheet ? (sheet.textContent || '').slice(0, 240) : null;
    box.formatButtons = sheet ? sheet.querySelectorAll('.drawing-sheet-format__button').length : 0;
    var st2 = await status();
    box.layouts = Array.isArray(st2.layouts) ? st2.layouts.length : null;
    reveal(sheet);
    await sleep(300);
  } else {
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(900);
    await run('LEGEND 0 0 Types');
    await sleep(500);
    await run('LEGENDREFRESH Legend 1');
    await run('FIT');
    await sleep(900);
    var st3 = await status();
    box.entityCount = st3.entityCount;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
