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
    var tab = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '草图'; })[0];
    if (tab) { tab.click(); await sleep(500); }
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '草图倒角'; })[0];
    box.ribbonButton = !!btn;
    if (btn) btn.click();
    await sleep(800);
    var scope = Array.from(document.querySelectorAll('.drawing-fields'))
      .filter(function (s) { return s.textContent.indexOf('选中两条相连的直线') >= 0; })[0];
    box.panel = !!scope;
    if (!scope) return 'sketchchamfer-probe';
    var inputs = Array.from(scope.querySelectorAll('input'));
    box.inputs = inputs.length;
    if (inputs.length >= 2) { setInput(inputs[0], '2'); setInput(inputs[1], '3'); await sleep(200); }
    var apply = Array.from(scope.querySelectorAll('button')).filter(function (b) { return b.textContent.trim() === '倒角'; })[0];
    box.applyButton = !!apply;
    if (apply) apply.click();
    await sleep(900);
    var status = await window.__TAURI_INTERNALS__.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    var alert = scope.querySelector('[role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 160) : null;
    return 'sketchchamfer-probe';
  })();
})();
