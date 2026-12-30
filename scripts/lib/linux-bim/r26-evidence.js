/*
 * Round-26 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R26_MODE: assembly | psetcollapse | backstage.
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
  var mode = (typeof window.__YACR_R26_MODE === 'string') ? window.__YACR_R26_MODE : 'assembly';
  box.mode = mode;

  if (mode === 'assembly' || mode === 'psetcollapse') {
    await run('SELECTALL'); await run('ERASE'); await sleep(700);
    await run('KEYNOTE 1 2 A1');
    await run('SELECTALL');
    await sleep(800);
    if (mode === 'assembly') {
      var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
      var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '装配'; });
      box.moreSummaries = details.map(function (el) { var s = el.querySelector('summary'); return s ? (s.textContent || '').trim() : ''; }).slice(0, 20);
      if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
      await sleep(900);
      var panel = document.querySelector('.bim-assembly');
      box.panelPresent = panel !== null;
      var input = panel ? panel.querySelector('.bim-assembly__name') : null;
      var create = panel ? panel.querySelector('.bim-assembly__create') : null;
      if (input) setInput(input, 'Tower A');
      await sleep(400);
      box.createDisabled = create ? create.disabled : null;
      if (create) { create.click(); await sleep(1400); }
      var st = await status();
      box.entityCount = st.entityCount;
      box.selectionCount = st.selection && typeof st.selection.count === 'number' ? st.selection.count : null;
      await run('FIT');
      await sleep(700);
      reveal(panel);
    } else {
      var heads = Array.from(document.querySelectorAll('.bim-dock__pset-title'));
      box.psetTitles = heads.map(function (el) { return (el.textContent || '').trim(); });
      var buttons = Array.from(document.querySelectorAll('.bim-dock__pset-toggle'));
      box.toggleCount = buttons.length;
      box.expandedBefore = buttons.map(function (b) { return b.getAttribute('aria-expanded'); });
      if (buttons.length > 0) {
        buttons[0].click();
        await sleep(500);
        box.expandedAfter = Array.from(document.querySelectorAll('.bim-dock__pset-toggle')).map(function (b) { return b.getAttribute('aria-expanded'); });
        box.visibleRowsAfter = document.querySelectorAll('.bim-dock__row').length;
        reveal(buttons[0]);
      }
    }
  } else {
    var fileTab = Array.from(document.querySelectorAll('.ribbon-tab')).find(function (el) { return (el.textContent || '').trim() === '文件'; });
    if (fileTab) fileTab.click();
    await sleep(700);
    var bs = document.querySelector('.backstage');
    box.backstagePresent = bs !== null;
    box.navCount = bs ? bs.querySelectorAll('.backstage__nav-item, .backstage__nav button, nav button').length : 0;
    var pages = bs ? Array.from(bs.querySelectorAll('button')).map(function (b) { return (b.textContent || '').trim(); }).filter(Boolean).slice(0, 20) : [];
    box.buttons = pages;
    var h2 = bs ? bs.querySelector('h2') : null;
    box.heading = h2 ? (h2.textContent || '').trim() : null;
    var recent = bs ? Array.from(bs.querySelectorAll('button')).find(function (b) { return (b.textContent || '').trim() === '最近打开'; }) : null;
    if (recent) { recent.click(); await sleep(700); }
    box.headingAfterRecent = bs && bs.querySelector('h2') ? (bs.querySelector('h2').textContent || '').trim() : null;
    reveal(bs);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
