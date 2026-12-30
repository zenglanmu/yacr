/*
 * Round-21 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R21_MODE: propedit | schedule | sheets | tags.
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
  var mode = (typeof window.__YACR_R21_MODE === 'string') ? window.__YACR_R21_MODE : 'propedit';
  box.mode = mode;

  if (mode === 'propedit') {
    await run('SELECTALL'); await run('ERASE'); await sleep(700);
    await run('KEYNOTE 1 2 A1');
    await run('SELECTALL');
    await sleep(1200);
    var inputs = Array.from(document.querySelectorAll('input.bim-dock__row-edit-field'));
    box.editInputCount = inputs.length;
    box.editValues = inputs.map(function (el) { return el.value; }).slice(0, 8);
    var target = inputs.find(function (el) { return el.value === 'A1'; }) || inputs[0];
    if (target) {
      box.before = target.value;
      setInput(target, 'A2');
      target.focus();
      target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
      target.blur();
      target.dispatchEvent(new Event('blur', { bubbles: true }));
      await sleep(1500);
      var st = await status();
      var rows = st.selection && Array.isArray(st.selection.rows) ? st.selection.rows : [];
      box.afterRows = rows.filter(function (r) { return r.value === 'A2' || r.value === 'A1'; }).map(function (r) { return { key: r.key, value: r.value, editable: r.editable }; });
      var inputs2 = Array.from(document.querySelectorAll('input.bim-dock__row-edit-field'));
      box.afterInputValues = inputs2.map(function (el) { return el.value; }).slice(0, 8);
      var row = target.closest('.bim-dock__row') || target.closest('li');
      reveal(row);
      await sleep(300);
    }
  } else if (mode === 'schedule') {
    await run('SCOPEBOX 0 0 4 3 ZoneA');
    await run('SCHEDULE 5 5 Counts');
    await run('SCOPEBOX 6 0 8 2 ZoneB');
    await sleep(600);
    await run('SCHEDULEREFRESH Schedule 1');
    await run('FIT');
    await sleep(900);
    clickTab('分析'); await sleep(500);
    clickButton('放置表格'); await sleep(900);
    var panel = document.querySelector('.bim-placement-tables');
    box.panelPresent = panel !== null;
    box.panelText = panel ? (panel.textContent || '').slice(0, 260) : null;
    var st2 = await status();
    box.entityCount = st2.entityCount;
    reveal(panel);
    await sleep(300);
  } else if (mode === 'sheets') {
    clickTab('管理'); await sleep(600);
    clickButton('图纸'); await sleep(900);
    var sheet = document.querySelector('.drawing-sheets');
    box.sheetsPanelPresent = sheet !== null;
    box.sheetsText = sheet ? (sheet.textContent || '').slice(0, 240) : null;
    reveal(sheet);
    await sleep(300);
  } else {
    clickTab('注释'); await sleep(600);
    clickButton('注释工具'); await sleep(900);
    var panel2 = document.querySelector('.bim-annotationtools');
    box.panelPresent = panel2 !== null;
    box.groups = panel2 ? panel2.querySelectorAll('.bim-annotationtools__group').length : 0;
    if (panel2) {
      var groups = panel2.querySelectorAll('.bim-annotationtools__group');
      reveal(groups[groups.length - 1]);
    }
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
