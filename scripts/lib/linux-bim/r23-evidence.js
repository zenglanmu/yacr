/*
 * Round-23 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R23_MODE: legendui | familymanage | propsgroups | viewtemplate.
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
  var mode = (typeof window.__YACR_R23_MODE === 'string') ? window.__YACR_R23_MODE : 'legendui';
  box.mode = mode;

  if (mode === 'legendui') {
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(700);
    await run('LEGEND 0 0 Types');
    await run('FIT');
    await sleep(700);
    clickTab('分析'); await sleep(500);
    clickButton('放置表格'); await sleep(900);
    var panel = document.querySelector('.bim-placement-tables');
    var group = panel ? panel.querySelector('.bim-placement-tables__legend-refresh') : null;
    box.legendGroupPresent = group !== null;
    box.legendGroupText = group ? (group.textContent || '').slice(0, 120) : null;
    reveal(group);
    await sleep(300);
  } else if (mode === 'familymanage') {
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(900);
    var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
    var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '族'; });
    box.moreSummaries = details.map(function (el) { var s = el.querySelector('summary'); return s ? (s.textContent || '').trim() : ''; }).slice(0, 20);
    if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
    await sleep(900);
    var panel2 = document.querySelector('.bim-families');
    box.familiesPanelPresent = panel2 !== null;
    var manage = panel2 ? panel2.querySelector('.bim-families__manage') : null;
    box.managePresent = manage !== null;
    var familyInput = panel2 ? panel2.querySelector('.bim-families__edit-family') : null;
    var typeInput = panel2 ? panel2.querySelector('.bim-families__edit-type') : null;
    var newInput = manage ? manage.querySelector('.bim-families__manage-input') : null;
    var renameButton = manage ? manage.querySelector('.bim-families__manage-rename') : null;
    var deleteButton = manage ? manage.querySelector('.bim-families__manage-delete') : null;
    if (familyInput) setInput(familyInput, 'Family A');
    if (typeInput) setInput(typeInput, 'Type A');
    if (newInput) setInput(newInput, 'Type C');
    await sleep(500);
    box.renameDisabled = renameButton ? renameButton.disabled : null;
    box.deleteDisabled = deleteButton ? deleteButton.disabled : null;
    if (renameButton) { renameButton.click(); await sleep(1400); }
    var st = await status();
    var fams = Array.isArray(st.bimFamilies) ? st.bimFamilies : [];
    var fam = fams.find(function (f) { return f.name === 'Family A'; });
    box.types = fam && Array.isArray(fam.types) ? fam.types.map(function (t) { return t.name; }) : null;
    reveal(manage);
    await sleep(300);
  } else if (mode === 'propsgroups') {
    await run('SELECTALL'); await run('ERASE'); await sleep(700);
    await run('KEYNOTE 1 2 A1');
    await run('SELECTALL');
    await sleep(1200);
    var titles = Array.from(document.querySelectorAll('.bim-dock__pset-title')).map(function (el) { return (el.textContent || '').trim(); });
    box.psetTitles = titles;
    reveal(titles.length ? document.querySelector('.bim-dock__pset-title') : null);
    await sleep(300);
  } else {
    await run('SCOPEBOX 0 0 4 3 Zone');
    await run('VIEWFILTER ADD Boxes scope_box PARAM Name Zone');
    await run('VIEWFILTER APPLY Boxes');
    await run('DETAIL FINE');
    await run('VSCURRENT WIREFRAME');
    await run('VIEWTEMPLATE SAVE FinePlan');
    await sleep(500);
    await run('DETAIL COARSE');
    await run('VSCURRENT SHADED');
    await run('VIEWFILTER CLEAR');
    await sleep(500);
    await run('VIEWTEMPLATE APPLY FinePlan');
    await sleep(900);
    var st2 = await status();
    box.detailLevel = st2.detailLevel ?? null;
    box.visualStyle = st2.visualStyle ?? null;
    box.activeViewFilters = Array.isArray(st2.activeViewFilters) ? st2.activeViewFilters : null;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
