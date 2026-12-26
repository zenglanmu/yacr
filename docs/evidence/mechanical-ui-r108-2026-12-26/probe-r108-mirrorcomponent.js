(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    box.tabs = tabs.map(function (t) { return t.textContent.trim(); });
    var assemblyTab = tabs.filter(function (t) { return t.textContent.trim().indexOf('装配体') >= 0; })[0];
    if (assemblyTab) { assemblyTab.click(); await sleep(500); }
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '镜像零部件'; })[0];
    box.ribbonButton = !!btn;
    if (btn) btn.click();
    await sleep(900);
    var scope = Array.from(document.querySelectorAll('.drawing-fields'))
      .filter(function (s) { return s.textContent.indexOf('镜像选中的顶层零部件') >= 0; })[0];
    box.panel = !!scope;
    if (!scope) return 'mirrorcomponent-probe';
    box.radios = scope.querySelectorAll('input[type="radio"]').length;
    box.inputs = scope.querySelectorAll('input[type="text"], input:not([type])').length;
    var apply = Array.from(scope.querySelectorAll('button')).filter(function (b) { return b.textContent.trim() === '镜像零部件'; })[0];
    box.applyButton = !!apply;
    if (apply) apply.click();
    await sleep(900);
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 180) : null;
    var alert = scope.querySelector('[role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 180) : null;
    return 'mirrorcomponent-probe';
  })();
})();
