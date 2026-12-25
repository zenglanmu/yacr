(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '草图'; })[0];
    box.sketchTab = !!tab;
    if (tab) { tab.click(); await sleep(500); }
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '构造几何线'; })[0];
    box.ribbonButton = !!btn;
    try {
      box.ack = JSON.stringify(await internals.invoke('cad_command', { command: 'CONSTRUCTION' })).slice(0, 160);
    } catch (e) { box.refusal = String(e).slice(0, 200); }
    if (btn) { btn.click(); await sleep(700); }
    var alert = document.querySelector('[role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 200) : null;
    return 'construction-probe';
  })();
})();
