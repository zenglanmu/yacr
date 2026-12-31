/*
 * Round-38 UI evidence probe: PROJECTINFO SET updates existing title block.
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
  await run('PROJECTINFO SET name Pump Station 2');
  await run('PROJECTINFO SET number PS-2026-001');
  await run('PROJECTINFO SET client Acme Engineering');
  await run('PROJECTINFO SET issue_date 2026-12-30');
  await run('PROJECTINFO SET author Jane Q. Public');
  await sleep(700);
  await run('MAKEDRAWING');
  await sleep(900);
  var before = await status();
  var sheetBefore = (before.layouts || []).find(function (l) { return l.titleFields && l.titleFields.length; });
  box.before = sheetBefore ? sheetBefore.titleFields : null;
  await run('PROJECTINFO SET number PS-2027-009');
  await run('PROJECTINFO SET client Harbor Works');
  await sleep(1000);
  var after = await status();
  var sheetAfter = (after.layouts || []).find(function (l) { return l.titleFields && l.titleFields.length; });
  box.after = sheetAfter ? sheetAfter.titleFields : null;
  box.revision = after.revision;
  clickTab('管理'); await sleep(600);
  clickButton('标题栏与尺寸'); await sleep(900);
  var panel = document.querySelector('.drawing-fields');
  var inputs = panel ? Array.from(panel.querySelectorAll('input')) : [];
  box.values = inputs.slice(0, 8).map(function (el) { return el.value; });
  reveal(panel);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
