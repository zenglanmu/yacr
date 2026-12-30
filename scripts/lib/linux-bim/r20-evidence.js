/*
 * Round-20 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R20_MODE: style | typeedit | datum | areatag.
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
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R20_MODE === 'string') ? window.__YACR_R20_MODE : 'style';
  box.mode = mode;

  if (mode === 'style') {
    await run('DETAIL FINE');
    await run('VSCURRENT WIREFRAME');
    await sleep(900);
    var styleSel = document.querySelector('.bim-viewbar__style-select');
    var detailSel = document.querySelector('.bim-viewbar__detail-select');
    box.styleSelect = styleSel ? { value: styleSel.value, disabled: styleSel.disabled, options: Array.from(styleSel.options).map(function (o) { return o.textContent; }) } : null;
    box.detailSelect = detailSel ? { value: detailSel.value, disabled: detailSel.disabled, options: Array.from(detailSel.options).map(function (o) { return o.textContent; }) } : null;
    var st = await status();
    box.detailLevel = st.detailLevel ?? null;
    box.visualStyle = st.visualStyle ?? null;
  } else if (mode === 'typeedit') {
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
    var row = document.querySelector('.bim-dock__type-param');
    box.paramRowPresent = row !== null;
    var input = row ? row.querySelector('input') : null;
    var button = row ? row.querySelector('button') : null;
    box.initial = input ? { value: input.value, buttonDisabled: button ? button.disabled : null } : null;
    if (input && button) {
      setInput(input, '900.00');
      await sleep(400);
      box.afterEdit = { value: input.value, buttonDisabled: button.disabled };
      button.click();
      await sleep(1600);
      var rows = document.querySelectorAll('.bim-dock__type-param');
      box.paramText = rows.length ? (rows[0].textContent || '').slice(0, 160) : null;
      var rows2 = document.querySelectorAll('.bim-dock__type-param input');
      box.afterApplyValue = rows2.length ? rows2[0].value : null;
      var st3 = await status();
      var fam = Array.isArray(st3.bimFamilies) ? st3.bimFamilies.find(function (f) { return f.name === 'Family A'; }) : null;
      var typ = fam && Array.isArray(fam.types) ? fam.types.find(function (t) { return t.name === 'Type A'; }) : null;
      var wp = typ && Array.isArray(typ.parameters) ? typ.parameters.find(function (p) { return p.name === 'W'; }) : null;
      box.hostW = wp ? wp.value : null;
      var sec = document.querySelector('.bim-dock__type-section');
      if (sec) reveal(sec);
      await sleep(400);
    }
  } else if (mode === 'datum') {
    clickTab('管理');
    await sleep(600);
    clickButton('基准与范围');
    await sleep(900);
    var panel = document.querySelector('.bim-datumtools');
    box.panelPresent = panel !== null;
    box.groups = panel ? panel.querySelectorAll('.bim-datumtools__group').length : 0;
    box.panelText = panel ? (panel.textContent || '').slice(0, 260) : null;
    reveal(panel);
    await sleep(300);
  } else {
    await run('AREATAG 2 2 Office');
    await run('SPACETAG 4 2 Lobby');
    await run('FIT');
    await sleep(900);
    var s2 = await status();
    box.entityCount = s2.entityCount;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
