(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件'; })[0];
    if (btn) btn.click();
    await sleep(900);
    var panel = document.querySelector('.weldment-panel');
    var legend = panel ? Array.from(panel.querySelectorAll('legend')).filter(function (l) { return l.textContent.indexOf('导出切割清单') >= 0; })[0] : null;
    box.section = !!legend;
    var section = legend ? legend.closest('fieldset') : null;
    var input = section ? section.querySelector('input') : null;
    box.input = !!input;
    box.placeholder = input ? input.placeholder : null;
    if (input) { setInput(input, '/tmp/r107-cutlist.csv'); await sleep(250); }
    var apply = section ? Array.from(section.querySelectorAll('button')).filter(function (b) { return b.textContent.trim() === '导出切割清单'; })[0] : null;
    box.applyButton = !!apply;
    if (apply) apply.click();
    await sleep(1000);
    var status = await window.__TAURI_INTERNALS__.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 180) : null;
    var alert = panel ? panel.querySelector('[role="alert"]') : null;
    box.alert = alert ? alert.textContent.trim().slice(0, 180) : null;
    return 'weldcutexport-probe';
  })();
})();
