/*
 * Round-28 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R28_MODE: rename | worksets.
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
  var mode = (typeof window.__YACR_R28_MODE === 'string') ? window.__YACR_R28_MODE : 'rename';
  box.mode = mode;

  if (mode === 'rename') {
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
    var rename = panel ? panel.querySelector('.bim-assembly__rename') : null;
    box.renameButtonPresent = rename !== null;
    if (rename) { rename.click(); await sleep(500); }
    var renameInput = panel ? panel.querySelector('.bim-assembly__rename-input') : null;
    box.prefill = renameInput ? renameInput.value : null;
    if (renameInput) setInput(renameInput, 'Tower B');
    await sleep(400);
    var apply = panel ? panel.querySelector('.bim-assembly__rename-apply') : null;
    box.applyDisabled = apply ? apply.disabled : null;
    if (apply) { apply.click(); await sleep(1400); }
    var st = await status();
    box.assemblies = Array.isArray(st.assemblies) ? st.assemblies : null;
    box.rows = panel ? Array.from(panel.querySelectorAll('.bim-assembly__item')).map(function (el) { return (el.textContent || '').trim(); }) : null;
    reveal(panel);
    await sleep(300);
  } else {
    clickTab('协作'); await sleep(600);
    clickButton('工作集'); await sleep(900);
    var panel2 = document.querySelector('.bim-worksets');
    box.panelPresent = panel2 !== null;
    var nameInput = panel2 ? panel2.querySelector('.bim-worksets__name') : null;
    if (nameInput) setInput(nameInput, 'Team ASSIGN');
    await sleep(500);
    var actions = panel2 ? Array.from(panel2.querySelectorAll('.bim-worksets__actions .concept-panel__action')) : [];
    box.actionDisabled = actions.map(function (b) { return b.disabled; });
    box.actionTitles = actions.map(function (b) { return b.getAttribute('title') || ''; });
    var alerts = panel2 ? Array.from(panel2.querySelectorAll('[role="alert"]')).map(function (el) { return (el.textContent || '').trim(); }) : [];
    box.alerts = alerts;
    reveal(panel2);
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
