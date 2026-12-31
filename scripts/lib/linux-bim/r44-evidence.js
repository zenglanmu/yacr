/*
 * Round-44 UI evidence probe: Tool Palettes panel via command line.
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
  await waitFor(function (s) { return typeof s.documentLabel === 'string' && s.documentLabel.length > 0; }, 'document', 25000);
  await sleep(900);
  var input = document.querySelector('input.commandline__input');
  if (input) {
    input.focus();
    setInput(input, 'TOOLPALETTES');
    await sleep(500);
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    await sleep(1000);
  }
  var panel = document.querySelector('.tool-palettes, [class*="tool-palettes"]');
  box.panelPresent = panel !== null;
  box.role = panel ? panel.getAttribute('role') : null;
  box.tabs = panel ? Array.from(panel.querySelectorAll('[role="tab"]')).map(function (el) { return (el.textContent || '').trim(); }) : [];
  box.text = panel ? (panel.textContent || '').trim().slice(0, 260) : null;
  box.buttons = panel ? Array.from(panel.querySelectorAll('button')).map(function (el) { return (el.textContent || '').trim(); }).filter(Boolean).slice(0, 12) : [];
  reveal(panel);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
