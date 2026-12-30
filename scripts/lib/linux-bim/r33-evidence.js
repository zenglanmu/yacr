/*
 * Round-33 UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R33_MODE: browser | instructor.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') { box.failed = 'no-tauri-internals'; return 'no-tauri-internals'; }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now(); var last = null;
    while (Date.now() - started < (timeout || 15000)) { last = await status(); if (predicate(last)) return last; await sleep(150); }
    return last;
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
    return false;
  }
  function clickButton(label) {
    var buttons = Array.from(document.querySelectorAll('.ribbon-button'));
    var target = buttons.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedButton = label; return true; }
    return false;
  }
  function reveal(el) { if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' }); }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R33_MODE === 'string') ? window.__YACR_R33_MODE : 'browser';

  if (mode === 'browser') {
    await run('MAKEDRAWING');
    await sleep(1200);
    var nodes = Array.from(document.querySelectorAll('.bim-dock__node-name.is-action'));
    box.nodeNames = nodes.map(function (el) { return (el.textContent || '').trim(); }).slice(0, 20);
    var layout = nodes.find(function (el) { return (el.textContent || '').trim() === 'Layout1'; });
    box.layoutRowFound = layout !== undefined;
    if (layout) { layout.click(); await sleep(900); }
    var st = await status();
    box.activeSpace = st.activeSpace || null;
    box.layouts = Array.isArray(st.layouts) ? st.layouts.length : null;
    reveal(layout || document.querySelector('.bim-dock'));
  } else {
    clickTab('建筑'); await sleep(600);
    clickButton('墙'); await sleep(900);
    var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
    var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '操作提示'; });
    if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
    await sleep(900);
    var panel = document.querySelector('.concept-utility, .concept-utility-panel, [class*="instructor"]');
    box.panelPresent = panel !== null;
    box.panelText = panel ? (panel.textContent || '').trim().slice(0, 260) : null;
    var st2 = await status();
    box.tool = st2.tool || null;
    reveal(panel);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
