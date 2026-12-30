/*
 * Round-25 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R25_MODE: projectinfo | architecture | viewbar | dock.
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
  function setSelect(el, value) {
    var setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('change', { bubbles: true }));
  }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R25_MODE === 'string') ? window.__YACR_R25_MODE : 'projectinfo';
  box.mode = mode;

  if (mode === 'projectinfo') {
    clickTab('管理'); await sleep(600);
    clickButton('项目信息'); await sleep(900);
    var panel = document.querySelector('.bim-projectinfo');
    box.panelPresent = panel !== null;
    var select = panel ? panel.querySelector('.bim-projectinfo__field') : null;
    var input = panel ? panel.querySelector('.bim-projectinfo__input') : null;
    var apply = panel ? panel.querySelector('.bim-projectinfo__apply') : null;
    if (select && input && apply) {
      setSelect(select, 'name'); await sleep(300);
      setInput(input, 'Demo Project'); await sleep(300);
      apply.click(); await sleep(1000);
      setSelect(select, 'number'); await sleep(300);
      setInput(input, 'A-101'); await sleep(300);
      apply.click(); await sleep(1000);
      setSelect(select, 'issue_date'); await sleep(300);
      setInput(input, '2026-12-30'); await sleep(300);
      apply.click(); await sleep(1000);
    }
    var st = await status();
    box.projectInfo = st.projectInfo || null;
    box.rows = panel ? Array.from(panel.querySelectorAll('.bim-projectinfo__row')).map(function (el) { return (el.textContent || '').trim(); }).slice(0, 7) : null;
    reveal(panel);
    await sleep(300);
  } else if (mode === 'architecture') {
    clickTab('建筑'); await sleep(700);
    box.ribbonButtons = Array.from(document.querySelectorAll('.ribbon-button')).map(function (el) { return (el.textContent || '').trim(); }).filter(Boolean);
    box.truncated = Array.from(document.querySelectorAll('.ribbon-button__label')).filter(function (el) { return el.scrollWidth > el.clientWidth + 1; }).map(function (el) { return (el.textContent || '').trim(); });
  } else if (mode === 'viewbar') {
    await run('SCOPEBOX 0 0 4 3 Zone');
    await run('VSCURRENT WIREFRAME');
    await sleep(600);
    var bar = document.querySelector('.bim-viewbar');
    box.viewbarPresent = bar !== null;
    box.controls = bar ? Array.from(bar.querySelectorAll('button,select,input')).map(function (el) {
      return { tag: el.tagName.toLowerCase(), cls: el.className, aria: el.getAttribute('aria-label'), title: el.getAttribute('title'), disabled: el.disabled === true };
    }).slice(0, 14) : null;
    if (bar) reveal(bar);
    await sleep(300);
  } else {
    clickTab('管理'); await sleep(600);
    clickButton('基准与范围'); await sleep(1000);
    var more = document.querySelector('.bim-dock__more');
    box.morePresent = more !== null;
    box.moreScroll = more ? { scrollTop: more.scrollTop, scrollHeight: more.scrollHeight, clientHeight: more.clientHeight } : null;
    box.openSummaries = Array.from(document.querySelectorAll('details.bim-dock__more-panel[open] > summary')).map(function (el) { return (el.textContent || '').trim(); });
    var openBody = document.querySelector('details.bim-dock__more-panel[open] .bim-dock__more-body');
    box.openBodyPresent = openBody !== null;
    if (openBody) reveal(openBody);
    await sleep(300);
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
