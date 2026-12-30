/*
 * Round-11 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R11_MODE:
 *   - `ui`: WORKSETS Main Model, record activeWorkset/status bar text, single
 *     project-browser tree, live view scale control;
 *   - `objects`: LEVEL + LOADFAMILY + SCHEDULE + LEGEND, then FIT, record acks
 *     and entity count.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  box.steps = [];
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') {
    box.failed = 'no-tauri-internals';
    return 'no-tauri-internals';
  }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now();
    var last = null;
    while (Date.now() - started < (timeout || 15000)) {
      last = await status();
      if (predicate(last)) return last;
      await sleep(150);
    }
    box.steps.push({ step: label, timeout: true });
    return last;
  }
  box.commands = [];
  async function run(command) {
    try {
      var ack = await invoke('cad_command', { command: command });
      box.commands.push({ command: command, ack: String(JSON.stringify(ack)).slice(0, 120) });
    } catch (error) {
      box.commands.push({ command: command, error: String(error).slice(0, 200) });
    }
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R11_MODE === 'string') ? window.__YACR_R11_MODE : 'ui';
  box.mode = mode;

  if (mode === 'ui') {
    await run('WORKSETS Main Model');
    await sleep(800);
    var s = await status();
    box.activeWorkset = s.activeWorkset ?? null;
    box.statusbarText = (document.querySelector('.domain-statusbar')?.textContent || '').slice(0, 300);
    box.tablistCount = document.querySelectorAll('[role="tablist"]').length;
    box.treeItemCount = document.querySelectorAll('[role="treeitem"]').length;
    box.treeGroups = Array.from(document.querySelectorAll('.bim-dock__browser-group-label, [data-browser-group]'))
      .map(function (el) { return (el.textContent || '').trim(); }).slice(0, 10);
    box.projectBrowserText = (document.querySelector('.bim-dock__browser')?.textContent || '').slice(0, 240);
    var scaleSelect = document.querySelector('.bim-viewbar__scale-select');
    var scaleReadout = document.querySelector('.bim-viewbar__scale-readout');
    box.scaleSelect = scaleSelect ? { value: scaleSelect.value, options: Array.from(scaleSelect.options).map(function (o) { return o.textContent; }) } : null;
    box.scaleReadout = scaleReadout ? (scaleReadout.textContent || '').trim() : null;
    box.viewbarText = (document.querySelector('.bim-viewbar')?.textContent || '').slice(0, 200);
  } else {
    await run('LEVEL 0 "Level 1"');
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await run('SCHEDULE 0 0');
    await run('LEGEND 20 0');
    await run('FIT');
    await sleep(900);
    var s2 = await status();
    box.entityCount = s2.entityCount;
    box.families = Array.isArray(s2.bimFamilies) ? s2.bimFamilies.length : null;
    box.commandLogTail = Array.isArray(s2.commandLog) ? s2.commandLog.slice(-5) : null;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
