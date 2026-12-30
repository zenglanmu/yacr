/*
 * Round-19 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R19_MODE: detail | propertiestype | annotationtools | backstagerecent.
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
      box.commands.push({ command: command, ack: String(JSON.stringify(ack)).slice(0, 100) });
    } catch (error) {
      box.commands.push({ command: command, error: String(error).slice(0, 200) });
    }
  }
  function clickTab(label) {
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var target = tabs.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedTab = label; return true; }
    box.tabLabels = tabs.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }
  function clickButton(label) {
    var buttons = Array.from(document.querySelectorAll('.ribbon-button'));
    var target = buttons.find(function (el) { return (el.textContent || '').trim() === label; });
    if (target) { target.click(); box.clickedButton = label; return true; }
    box.ribbonButtons = buttons.map(function (el) { return (el.textContent || '').trim(); });
    return false;
  }
  function reveal(el) { if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' }); }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R19_MODE === 'string') ? window.__YACR_R19_MODE : 'detail';
  box.mode = mode;

  if (mode === 'detail') {
    await run('DETAIL COARSE');
    await sleep(900);
    var sel = document.querySelector('.bim-viewbar__detail-select');
    box.detailSelect = sel ? { value: sel.value, disabled: sel.disabled, options: Array.from(sel.options).map(function (o) { return o.textContent; }) } : null;
    var st = await status();
    box.detailLevel = st.detailLevel ?? null;
  } else if (mode === 'propertiestype') {
    await run('SELECTALL');
    await run('ERASE');
    await sleep(900);
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(2600);
    await run('KEYNOTE 1 2 A1');
    await run('SELECTALL');
    await sleep(1000);
    await run('SETTYPE "Family A" "Type A"');
    await sleep(1400);
    var params = document.querySelector('.bim-dock__type-params');
    box.typeParamsPresent = params !== null;
    box.typeParamsText = params ? (params.textContent || '').slice(0, 260) : null;
    reveal(params);
    await sleep(300);
  } else if (mode === 'annotationtools') {
    clickTab('注释');
    await sleep(600);
    clickButton('注释工具');
    await sleep(900);
    var panel = document.querySelector('.bim-annotationtools');
    box.panelPresent = panel !== null;
    box.groups = panel ? panel.querySelectorAll('.bim-annotationtools__group').length : 0;
    if (panel) {
      var groups = panel.querySelectorAll('.bim-annotationtools__group');
      var lastGroup = groups[groups.length - 1];
      reveal(lastGroup);
    }
    await sleep(300);
  } else {
    clickTab('文件');
    await sleep(800);
    var overlay = document.querySelector('.backstage');
    box.backstagePresent = overlay !== null;
    var navButtons = Array.from(overlay ? overlay.querySelectorAll('.backstage__nav-item') : []).map(function (el) { return (el.textContent || '').trim(); });
    box.navItems = navButtons;
    var recentButton = Array.from(overlay ? overlay.querySelectorAll('.backstage__nav-item') : []).find(function (el) { return (el.textContent || '').trim() === '最近打开' || (el.textContent || '').trim() === 'Recent Files' || (el.textContent || '').trim() === '最近文件'; });
    if (recentButton) { recentButton.click(); box.clickedNav = (recentButton.textContent || '').trim(); }
    await sleep(900);
    var recent = document.querySelector('.backstage__recent');
    box.recentPresent = recent !== null;
    box.recentText = recent ? (recent.textContent || '').slice(0, 200) : null;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
