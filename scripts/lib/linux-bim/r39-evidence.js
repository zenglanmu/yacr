/*
 * Round-39 UI evidence probe: QuickCalc dialog expression submit.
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
  var cmdInput = document.querySelector('input.commandline__input');
  if (cmdInput) {
    cmdInput.focus();
    setInput(cmdInput, 'QUICKCALC');
    await sleep(500);
    cmdInput.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    await sleep(900);
  }
  var win = document.querySelector('.quickcalc-window');
  box.windowPresent = win !== null;
  var input = win ? win.querySelector('.quickcalc__display') : null;
  if (input) {
    input.focus();
    setInput(input, '2+3*4');
    await sleep(400);
    box.preview = win.querySelector('.quickcalc__preview') ? (win.querySelector('.quickcalc__preview').textContent || '').trim() : null;
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    await sleep(600);
    box.displayAfter = input.value;
    box.history = Array.from(win.querySelectorAll('.quickcalc__history-entry, .quickcalc__history-item, [class*="history"]')).map(function (el) { return (el.textContent || '').trim(); }).filter(Boolean).slice(0, 6);
    box.historyCount = win.querySelectorAll('[class*="history"]').length;
    box.ariaInvalid = input.getAttribute('aria-invalid');
    box.errorText = win.querySelector('[role="alert"]') ? (win.querySelector('[role="alert"]').textContent || '').trim() : null;
  }
  reveal(win);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
