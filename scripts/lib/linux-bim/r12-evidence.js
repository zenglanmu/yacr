/*
 * Round-12 BIM UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R12_MODE:
 *   - `ui`: switch worksets (Main Model → Architecture), record active/list,
 *     status bar workset <select>, viewbar crop action, icon count, metrics;
 *   - `family`: LOADFAMILY synthetic fixture, expand the 族库 tray panel, pick
 *     a type to show the FAMILYTYPEEDIT editor fields.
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
  function setInput(el, value) {
    if (!el) return false;
    var setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
    return true;
  }
  function rect(selector) {
    var el = document.querySelector(selector);
    if (!el) return null;
    var r = el.getBoundingClientRect();
    var cs = getComputedStyle(el);
    return { h: Math.round(r.height), font: cs.fontSize, bg: cs.backgroundColor, color: cs.color };
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var mode = (typeof window.__YACR_R12_MODE === 'string') ? window.__YACR_R12_MODE : 'ui';
  box.mode = mode;

  if (mode === 'ui') {
    await run('WORKSETS Main Model');
    await sleep(500);
    await run('WORKSETS Architecture');
    await sleep(900);
    var s = await status();
    box.activeWorkset = s.activeWorkset ?? null;
    box.worksets = Array.isArray(s.worksets) ? s.worksets : null;
    var sel = document.querySelector('.domain-statusbar__workset-select');
    box.worksetSelect = sel ? { value: sel.value, options: Array.from(sel.options).map(function (o) { return o.textContent; }) } : null;
    box.coloredInline = document.querySelectorAll('.ribbon-button svg [fill^="#"], .ribbon-button svg [stroke^="#"]').length;
    box.metrics = { statusbar: rect('.domain-statusbar'), statusItem: rect('.domain-statusbar__item'), optionsBar: rect('.bim-optionsbar') };
    box.viewbarButtons = Array.from(document.querySelectorAll('.bim-viewbar button')).map(function (el) { return { title: el.getAttribute('title'), label: el.getAttribute('aria-label') }; });
  } else {
    await run('LOADFAMILY /home/zenglanmu/sources/rust/yacr/fixtures/rvt/synthetic-family.rfa');
    await sleep(900);
    function findFamilyDetails() {
      return Array.from(document.querySelectorAll('.bim-dock__more-panel')).find(function (el) {
        var summary = el.querySelector('.bim-dock__more-summary');
        var title = summary ? (summary.textContent || '').trim() : '';
        return title === '族' || title === 'Families' || title === '族库';
      });
    }
    var familyPalette = findFamilyDetails();
    if (familyPalette) {
      familyPalette.open = true;
      familyPalette.dispatchEvent(new Event('toggle'));
      await sleep(500);
      if (typeof familyPalette.scrollIntoView === 'function') familyPalette.scrollIntoView({ block: 'center' });
      await sleep(300);
      var pick = familyPalette.querySelector('.bim-families__pick');
      if (pick) { pick.click(); await sleep(300); }
    }
    var edit = document.querySelector('.bim-families__edit');
    box.familyPalettePresent = familyPalette !== null && familyPalette !== undefined;
    box.familyEditPresent = edit !== null;
    box.familyEditText = edit ? (edit.textContent || '').slice(0, 260) : null;
    box.familySelect = Array.from(document.querySelectorAll('.bim-families__edit input, .bim-families__edit select')).map(function (el) { return { value: el.value, name: el.getAttribute('aria-label') }; });
  }
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
