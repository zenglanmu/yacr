/*
 * Round-24 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R24_MODE: props | manage | roomtag | sheet.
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
  var mode = (typeof window.__YACR_R24_MODE === 'string') ? window.__YACR_R24_MODE : 'props';
  box.mode = mode;

  if (mode === 'props') {
    await run('SELECTALL'); await run('ERASE'); await sleep(700);
    await run('KEYNOTE 1 2 A1');
    await run('SELECTALL');
    await sleep(1200);
    box.psetTitles = Array.from(document.querySelectorAll('.bim-dock__pset-title')).map(function (el) { return (el.textContent || '').trim(); });
    box.rowLabels = Array.from(document.querySelectorAll('.bim-dock__row-label')).map(function (el) { return (el.textContent || '').trim(); });
    var firstRow = document.querySelector('.bim-dock__pset-title') || document.querySelector('.bim-dock__row');
    reveal(firstRow);
    await sleep(300);
  } else if (mode === 'manage') {
    clickTab('管理'); await sleep(700);
    box.ribbonButtons = Array.from(document.querySelectorAll('.ribbon-button')).map(function (el) { return (el.textContent || '').trim(); }).filter(Boolean);
    box.truncated = Array.from(document.querySelectorAll('.ribbon-button__label')).filter(function (el) { return el.scrollWidth > el.clientWidth + 1; }).map(function (el) { return (el.textContent || '').trim(); });
  } else if (mode === 'roomtag') {
    clickTab('注释'); await sleep(600);
    clickButton('注释工具'); await sleep(900);
    var panel = document.querySelector('.bim-annotationtools');
    box.panelPresent = panel !== null;
    var groups = panel ? panel.querySelectorAll('.bim-annotationtools__group') : [];
    box.groups = groups.length;
    var last = groups[groups.length - 1];
    box.lastGroupText = last ? (last.textContent || '').slice(0, 120) : null;
    reveal(last);
    await sleep(300);
  } else {
    clickTab('管理'); await sleep(600);
    clickButton('图纸'); await sleep(900);
    var sheet = document.querySelector('.drawing-sheets');
    box.sheetsPanelPresent = sheet !== null;
    var label = sheet ? sheet.querySelector('.drawing-sheet-format__label') : null;
    box.formatLabelWhiteSpace = label ? getComputedStyle(label).whiteSpace : null;
    var grid = sheet ? sheet.querySelector('.drawing-sheet-format__grid') : null;
    box.gridChildren = grid ? grid.children.length : 0;
    box.gridColumns = grid ? getComputedStyle(grid).gridTemplateColumns : null;
    var actions = sheet ? Array.from(sheet.querySelectorAll('.drawing-sheets__action')) : [];
    box.actionHeights = actions.slice(0, 4).map(function (el) { return Math.round(el.getBoundingClientRect().height); });
    reveal(sheet);
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
