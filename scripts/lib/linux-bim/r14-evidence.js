/*
 * Round-14 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R14_MODE: main | designoptions | datum | start.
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
  var mode = (typeof window.__YACR_R14_MODE === 'string') ? window.__YACR_R14_MODE : 'main';
  box.mode = mode;
  if (mode === 'start') {
    var started = Date.now();
    while (Date.now() - started < 15000 && !document.querySelector('.start-panel')) {
      await sleep(200);
    }
    var start = document.querySelector('.start-panel');
    box.startPanel = start !== null;
    box.startText = start ? (start.textContent || '').slice(0, 260) : null;
    box.done = true;
    return JSON.stringify(box);
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);

  if (mode === 'main') {
    clickTab('建筑');
    await sleep(700);
    var btns = Array.from(document.querySelectorAll('.ribbon-button')).map(function (el) { return (el.textContent || '').trim(); });
    box.matchPropertiesVisible = btns.indexOf('特性匹配') >= 0;
    box.modifyTail = btns.slice(-12);
    box.coloredInline = document.querySelectorAll('.ribbon-button svg [fill^="#"], .ribbon-button svg [stroke^="#"]').length;
    var strip = document.querySelector('.ribbon__panels');
    box.scroll = strip ? { clientWidth: strip.clientWidth, scrollWidth: strip.scrollWidth } : null;
    box.cues = document.querySelectorAll('[class*="ribbon__overflow"], [class*="overflow-cue"]').length;
  } else if (mode === 'designoptions') {
    await run('DESIGNOPTIONS Main Model');
    await sleep(500);
    await run('DESIGNOPTIONS Architecture');
    await sleep(700);
    clickTab('管理');
    await sleep(500);
    clickButton('设计选项');
    await sleep(900);
    var panel = document.querySelector('.bim-designoptions');
    box.panelPresent = panel !== null;
    box.panelText = panel ? (panel.textContent || '').slice(0, 260) : null;
    var st = await status();
    box.activeDesignOption = st.activeDesignOption ?? null;
    box.designOptions = Array.isArray(st.designOptions) ? st.designOptions : null;
    reveal(panel);
    await sleep(300);
  } else {
    await run('PROJECTBASEPOINT 1 2 0');
    await run('SURVEYPOINT 5 6 0');
    await run('SCOPEBOX 0 0 4 3 Zone A');
    await run('FIT');
    await sleep(900);
    var s2 = await status();
    box.entityCount = s2.entityCount;
    box.commandLogTail = Array.isArray(s2.commandLog) ? s2.commandLog.slice(-5) : null;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
