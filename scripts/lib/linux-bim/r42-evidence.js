/*
 * Round-42 UI evidence probe: Edit Drawing Scales dialog via command line.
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
    setInput(input, 'SCALELISTEDIT');
    await sleep(500);
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    await sleep(1000);
  }
  var dialog = document.querySelector('.scale-list, [class*="scale-list"]');
  box.dialogPresent = dialog !== null;
  box.title = dialog ? (dialog.querySelector('h2,h3') ? (dialog.querySelector('h2,h3').textContent || '').trim() : '') : null;
  box.rows = dialog ? Array.from(dialog.querySelectorAll('.scale-list__row, [role="option"], li')).map(function (el) { return (el.textContent || '').trim(); }).filter(Boolean).slice(0, 8) : [];
  box.buttons = dialog ? Array.from(dialog.querySelectorAll('button')).map(function (el) { return (el.textContent || '').trim(); }).filter(Boolean).slice(0, 10) : [];
  box.activeClass = document.activeElement ? document.activeElement.className : null;
  reveal(dialog);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
