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
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    if (tab) { tab.click(); await sleep(900); }
    var sym = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '工程图符号'; })[0];
    box.symbolsButton = !!sym;
    if (sym) sym.click();
    await sleep(900);
    var labels = Array.from(document.querySelectorAll('.drawing-fields label'));
    var leaderX = labels.filter(function (l) { return l.textContent.indexOf('引线目标 X') >= 0; })[0];
    var leaderY = labels.filter(function (l) { return l.textContent.indexOf('引线目标 Y') >= 0; })[0];
    box.leaderInputs = { x: !!leaderX, y: !!leaderY };
    if (leaderX && leaderY) {
      setInput(leaderX.querySelector('input'), '120');
      setInput(leaderY.querySelector('input'), '100');
      await sleep(250);
    }
    var weldBtn = Array.from(document.querySelectorAll('button'))
      .filter(function (b) { return b.textContent.trim() === '插入焊缝符号'; })[0];
    box.weldButton = !!weldBtn;
    if (weldBtn) weldBtn.click();
    await sleep(900);
    var status = await window.__TAURI_INTERNALS__.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 180) : null;
    var alert = document.querySelector('.drawing-fields [role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 180) : null;
    box.inputs = Array.from(document.querySelectorAll('.drawing-fields input')).map(function (i) { return i.value; }).slice(0, 8);
    return 'weldleader-probe';
  })();
})();
