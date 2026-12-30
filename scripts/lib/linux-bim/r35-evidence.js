/*
 * Round-35 UI evidence probe (synthetic IPC/DOM in the real WebView).
 * Mode from window.__YACR_R35_MODE: commandline | startpanel.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') { box.failed = 'no-tauri-internals'; return 'no-tauri-internals'; }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function status() { return invoke('cad_status'); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now(); var last = null;
    while (Date.now() - started < (timeout || 15000)) { last = await status(); if (predicate(last)) return last; await sleep(150); }
    return last;
  }
  function reveal(el) { if (el && typeof el.scrollIntoView === 'function') el.scrollIntoView({ block: 'center' }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  await waitFor(function (s) { return typeof s.documentLabel === 'string' || s.documentLabel === null; }, 'boot', 25000);
  await sleep(1200);
  var mode = (typeof window.__YACR_R35_MODE === 'string') ? window.__YACR_R35_MODE : 'commandline';
  box.mode = mode;
  if (mode === 'commandline') {
    await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
    await invoke('cad_set_application_domain', { domain: 'bim' });
    await sleep(900);
    var input = document.querySelector('input.commandline__input');
    box.inputPresent = input !== null;
    if (input) {
      input.focus();
      setInput(input, 'lin');
      await sleep(700);
      box.role = input.getAttribute('role');
      box.ariaExpanded = input.getAttribute('aria-expanded');
      box.ariaControls = input.getAttribute('aria-controls');
      box.ariaActive = input.getAttribute('aria-activedescendant');
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
      await sleep(300);
      box.ariaActiveAfterDown = input.getAttribute('aria-activedescendant');
      box.options = Array.from(document.querySelectorAll('.completion')).map(function (el) { return (el.textContent || '').trim(); }).slice(0, 8);
      box.listboxPresent = document.querySelector('[role="listbox"]') !== null;
      reveal(document.querySelector('.completions') || input);
    }
  } else {
    var panel = document.querySelector('.start-panel');
    box.panelPresent = panel !== null;
    box.headings = panel ? Array.from(panel.querySelectorAll('h1,h2,h3')).map(function (el) { return (el.textContent || '').trim(); }).slice(0, 8) : [];
    box.recentRows = panel ? panel.querySelectorAll('.recent-files__row').length : 0;
    box.buttons = panel ? Array.from(panel.querySelectorAll('button')).map(function (el) { return (el.textContent || '').trim(); }).slice(0, 12) : [];
    box.recentKeys = panel ? Array.from(panel.querySelectorAll('.recent-files__row')).map(function (el) { return el.getAttribute('data-opaque') || ''; }).slice(0, 4) : [];
    box.text = panel ? (panel.textContent || '').trim().slice(0, 240) : null;
    reveal(panel);
  }
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
