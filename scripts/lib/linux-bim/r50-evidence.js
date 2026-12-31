/*
 * Round-50 UI evidence probe: create a curtain grid with panel material and group name.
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
  var target = details.find(function (el) { var s = el.querySelector('summary'); return s && (s.textContent || '').trim() === '幕墙网格'; });
  box.moreFound = target !== undefined;
  if (target) { var sm = target.querySelector('summary'); if (sm) sm.click(); }
  await sleep(900);
  var panel = document.querySelector('.bim-curtaingrid');
  box.panelPresent = panel !== null;
  var inputs = panel ? Array.from(panel.querySelectorAll('.bim-curtaingrid__input')) : [];
  box.inputCount = inputs.length;
  var values = ['0', '0', '0', '4', '3', '2', '0.1', '0.2', '0.04', '0,1.5,4', '0.5,2.5,3', 'Glass A', 'Corner A'];
  for (var i = 0; i < inputs.length && i < values.length; i++) setInput(inputs[i], values[i]);
  await sleep(500);
  var button = panel ? panel.querySelector('.concept-panel__action') : null;
  box.createDisabled = button ? button.disabled : null;
  if (button) { button.click(); await sleep(1800); }
  var st = await status();
  box.entityCount = st.entityCount;
  box.alertText = panel ? Array.from(panel.querySelectorAll('[role="alert"]')) .map(function (el) { return (el.textContent || '').trim(); }).join(' | ') : null;
  reveal(panel);
  await sleep(300);
  box.done = true;
  return JSON.stringify(box);
})();
