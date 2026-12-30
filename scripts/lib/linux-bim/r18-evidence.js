/*
 * Round-18 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R18_MODE: keynotelib | typeselector | spotcoordinate.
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
  function setSelect(el, value) {
    var setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('change', { bubbles: true }));
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R18_MODE === 'string') ? window.__YACR_R18_MODE : 'keynotelib';
  box.mode = mode;

  if (mode === 'keynotelib') {
    await run('KEYNOTEKEY ADD A1 Wall');
    await run('KEYNOTEKEY ADD A2 Load Bearing Wall');
    await run('KEYNOTE 1 2 A1');
    await sleep(800);
    clickTab('注释');
    await sleep(500);
    clickButton('注释标记库');
    await sleep(900);
    var panel = document.querySelector('.bim-keynotelib');
    box.panelPresent = panel !== null;
    var st = await status();
    box.keynoteLibrary = Array.isArray(st.keynoteLibrary) ? st.keynoteLibrary : null;
    box.entityCount = st.entityCount;
    reveal(panel);
    await sleep(300);
  } else if (mode === 'typeselector') {
    await run('SELECTALL');
    await run('ERASE');
    await sleep(900);
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(2600);
    await run('KEYNOTE 1 2 A1');
    await run('SELECTALL');
    await sleep(1400);
    var stDbg = await status();
    box.bimFamilies = Array.isArray(stDbg.bimFamilies) ? stDbg.bimFamilies.map(function (f) { return { family: f.family ?? f.name, types: Array.isArray(f.types) ? f.types.map(function (t) { return t.name ?? t; }) : null }; }) : stDbg.bimFamilies;
    box.selectionDbg = stDbg.selection ? { count: stDbg.selection.count, empty: stDbg.selection.empty, rows: Array.isArray(stDbg.selection.rows) ? stDbg.selection.rows.filter(function (r) { return r.key === 'bim_type'; }).map(function (r) { return r.value; }) : null } : null;
    var moreDetails = Array.from(document.querySelectorAll('.bim-dock__more-panel')).find(function (el) { var s = el.querySelector('.bim-dock__more-summary'); return s && (s.textContent || '').trim() === '族'; });
    if (moreDetails) { moreDetails.open = true; moreDetails.dispatchEvent(new Event('toggle')); await sleep(500); }
    box.familyPanelText = (document.querySelector('.bim-families')?.textContent || '').slice(0, 160);
    var sel = document.querySelector('#bim-dock-type-selector');
    box.typeSelectPresent = sel !== null;
    box.typeSelect = sel ? { disabled: sel.disabled, value: sel.value, options: Array.from(sel.options).map(function (o) { return { text: o.textContent, value: o.value, disabled: o.disabled }; }) } : null;
    if (sel && !sel.disabled) {
      var target = Array.from(sel.options).find(function (o) { return !o.disabled && o.value !== ''; });
      if (target) {
        setSelect(sel, target.value);
        await sleep(1500);
        box.changedTo = target.textContent;
        var st2 = await status();
        if (st2.selection && Array.isArray(st2.selection.rows)) {
          box.bimTypeRows = st2.selection.rows.filter(function (r) { return r.key === 'bim_type'; }).map(function (r) { return r.value; });
        }
      }
    }
  } else {
    await run('SPOTCOORDINATE 1 2');
    await run('FIT');
    await sleep(900);
    var s2 = await status();
    box.entityCount = s2.entityCount;
  }
  await sleep(400);
  box.done = true;
  return JSON.stringify(box);
})();
