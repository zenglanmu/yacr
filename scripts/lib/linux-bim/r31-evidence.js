/*
 * Round-31 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R31_MODE: mullion | massing.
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
  var mode = (typeof window.__YACR_R31_MODE === 'string') ? window.__YACR_R31_MODE : 'mullion';
  box.mode = mode;

  if (mode === 'mullion') {
    var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
    var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '竖梃'; });
    if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
    await sleep(900);
    var panel = document.querySelector('.bim-mullion');
    box.panelPresent = panel !== null;
    var inputs = panel ? Array.from(panel.querySelectorAll('.bim-mullion__input')) : [];
    box.inputCount = inputs.length;
    var values = ['0', '0', '0', '3', '1', '0.5', 'Post'];
    for (var i = 0; i < inputs.length && i < values.length; i++) setInput(inputs[i], values[i]);
    await sleep(500);
    var button = panel ? panel.querySelector('.concept-panel__action') : null;
    box.createDisabled = button ? button.disabled : null;
    if (button) { button.click(); await sleep(1700); }
    var st = await status();
    box.entityCount = st.entityCount;
    box.errorBanner = st.error || null;
    box.alertText = panel ? Array.from(panel.querySelectorAll('[role="alert"]')).map(function (el) { return (el.textContent || '').trim(); }).join(' | ') : null;
    box.panelText = panel ? (panel.textContent || '').trim().slice(0, 200) : null;
    await run('FIT');
    await sleep(700);
    reveal(panel);
    await sleep(300);
  } else {
    clickTab('体量和场地'); await sleep(700);
    box.buttons = Array.from(document.querySelectorAll('.ribbon-button')).map(function (el) { return (el.textContent || '').trim(); }).filter(Boolean);
    box.truncated = Array.from(document.querySelectorAll('.ribbon-button__label')).filter(function (el) { return el.scrollWidth > el.clientWidth + 1; }).map(function (el) { return (el.textContent || '').trim(); });
    var row = Array.from(document.querySelectorAll('.ribbon-button')).find(function (el) { return (el.textContent || '').trim() === '竖梃'; });
    box.mullionRowFound = row !== undefined;
    if (row) box.mullionRowTitle = row.getAttribute('title') || '';
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
