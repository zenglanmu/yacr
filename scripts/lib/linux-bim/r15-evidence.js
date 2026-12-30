/*
 * Round-15 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R15_MODE: main | viewfilters | annotations.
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
    box.ribbonButtons = buttons.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }
  function reveal(el) {
    if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' });
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R15_MODE === 'string') ? window.__YACR_R15_MODE : 'main';
  box.mode = mode;

  if (mode === 'main') {
    await run('DESIGNOPTIONS Main Model');
    await sleep(400);
    await run('DESIGNOPTIONS Architecture');
    await sleep(700);
    clickTab('建筑');
    await sleep(600);
    var sel = document.querySelector('.domain-statusbar__designoption-select');
    box.designOptionSelect = sel ? { value: sel.value, options: Array.from(sel.options).map(function (o) { return o.textContent; }) } : null;
    box.propertiesPalette = document.querySelector('.bim-dock__palette[data-palette="properties"]') !== null;
    box.propertiesText = (document.querySelector('.bim-dock__palette[data-palette="properties"]')?.textContent || '').slice(0, 180);
  } else if (mode === 'viewfilters') {
    await run('VIEWFILTER ADD Walls wall');
    await sleep(500);
    await run('VIEWFILTER APPLY Walls');
    await sleep(700);
    clickTab('管理');
    await sleep(500);
    clickButton('视图过滤器');
    await sleep(900);
    var panel = document.querySelector('.bim-viewfilters');
    box.panelPresent = panel !== null;
    box.panelText = panel ? (panel.textContent || '').slice(0, 260) : null;
    var st = await status();
    box.viewFilters = Array.isArray(st.viewFilters) ? st.viewFilters : null;
    reveal(panel);
    await sleep(300);
  } else {
    await run('ROOMSEPARATOR 0 0 3 2');
    await run('AREABOUNDARY 1 1 4 1');
    await run('PROPERTYLINE 5 5 4 3');
    await run('KEYNOTE 2 2 A1');
    await run('FIT');
    await sleep(900);
    var s2 = await status();
    box.entityCount = s2.entityCount;
    box.bimCount = Array.isArray(s2.bimElements) ? s2.bimElements.length : null;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
