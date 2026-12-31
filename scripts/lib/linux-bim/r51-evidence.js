/*
 * Round-51 UI evidence probe: Curtain by Face tools panel.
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
  await invoke('cad_set_application_domain', { domain: 'bim' });
  await waitFor(function (s) { return s.applicationDomain === 'bim'; }, 'bim domain', 10000);
  await sleep(900);
  var details = Array.from(document.querySelectorAll('details.bim-dock__more-panel'));
  var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '按面幕墙'; });
  box.moreFound = target !== undefined;
  if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
  await sleep(900);
  var panel = document.querySelector('.bim-curtainbyface');
  box.panelPresent = panel !== null;
  var inputs = panel ? Array.from(panel.querySelectorAll('.bim-curtainbyface__input')) : [];
  box.inputCount = inputs.length;
  var labels = panel ? Array.from(panel.querySelectorAll('.bim-curtainbyface__field > span:first-child')).map(function (el) { return (el.textContent || '').trim(); }) : [];
  box.labels = labels;
  var values = ['1', '0.1', '0.2', '0.05', 'Lobby'];
  for (var i = 0; i < inputs.length && i < values.length; i++) setInput(inputs[i], values[i]);
  await sleep(500);
  var button = panel ? panel.querySelector('.concept-panel__action') : null;
  box.createDisabled = button ? button.disabled : null;
  box.buttonText = button ? (button.textContent || '').trim() : null;
  box.hint = panel ? (panel.querySelector('.concept-panel__hint') ? (panel.querySelector('.concept-panel__hint').textContent || '').trim() : null) : null;
  reveal(panel);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
