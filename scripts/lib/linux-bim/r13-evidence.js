/*
 * Round-13 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R13_MODE: main | templates | openingtools | placement.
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
  var mode = (typeof window.__YACR_R13_MODE === 'string') ? window.__YACR_R13_MODE : 'main';
  box.mode = mode;

  if (mode === 'main') {
    clickTab('建筑');
    await sleep(600);
    box.coloredInline = document.querySelectorAll('.ribbon-button svg [fill^="#"], .ribbon-button svg [stroke^="#"]').length;
    box.filterButtons = Array.from(document.querySelectorAll('.bim-dock__filter-button')).map(function (el) {
      return { label: el.getAttribute('aria-label'), pressed: el.getAttribute('aria-pressed'), icon: el.querySelector('svg') !== null };
    });
    box.viewcube = document.querySelector('.viewcube') !== null;
    box.navdock = document.querySelector('.navdock, .navrail') !== null;
    box.statusbarSelect = document.querySelector('.domain-statusbar__workset-select') !== null;
  } else if (mode === 'templates') {
    await run('VIEWTEMPLATE SAVE Plan');
    await sleep(700);
    clickTab('管理');
    await sleep(500);
    clickButton('视图样板');
    await sleep(900);
    var panel = document.querySelector('.bim-viewtemplates');
    box.panelPresent = panel !== null;
    box.panelText = panel ? (panel.textContent || '').slice(0, 260) : null;
    box.templates = (await status()).viewTemplates ?? null;
    reveal(panel);
    await sleep(300);
  } else if (mode === 'openingtools') {
    clickTab('建筑');
    await sleep(500);
    clickButton('洞口工具');
    await sleep(900);
    var panel2 = document.querySelector('.bim-openingtools');
    box.panelPresent = panel2 !== null;
    box.panelText = panel2 ? (panel2.textContent || '').slice(0, 260) : null;
    box.inputCount = document.querySelectorAll('.bim-openingtools__input').length;
    reveal(panel2);
    await sleep(300);
  } else {
    clickTab('分析');
    await sleep(500);
    clickButton('放置表格');
    await sleep(900);
    var panel3 = document.querySelector('.bim-placement-tables');
    box.panelPresent = panel3 !== null;
    box.panelText = panel3 ? (panel3.textContent || '').slice(0, 260) : null;
    reveal(panel3);
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
