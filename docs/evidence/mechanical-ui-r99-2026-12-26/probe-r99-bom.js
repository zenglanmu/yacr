(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    var tableBtn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件切割清单'; })[0];
    box.tablesButton = !!tableBtn;
    if (tableBtn) tableBtn.click();
    await sleep(800);
    var summaries = Array.from(document.querySelectorAll('.concept-tray__summary'));
    box.summaries = summaries.map(function (s) { return s.textContent.trim(); }).slice(0, 20);
    var bomSummary = summaries.filter(function (s) { return s.textContent.trim() === '材料明细表'; })[0];
    box.bomSummary = !!bomSummary;
    if (bomSummary) {
      var details = bomSummary.parentElement;
      if (!details.hasAttribute('open')) bomSummary.click();
      await sleep(600);
      var panel = document.querySelector('.drawing-bom-panel') || details.querySelector('.concept-tray__body');
      box.panelFound = !!document.querySelector('.drawing-bom-panel');
      var scope = document.querySelector('.drawing-bom-panel') || details;
      box.emptyText = (function () { var e = scope.querySelector('.concept-panel__hint'); return e ? e.textContent.trim().slice(0, 80) : null; })();
      var buttons = Array.from(scope.querySelectorAll('button')).map(function (b) {
        return { t: b.textContent.trim().slice(0, 20), d: b.disabled, title: (b.getAttribute('title') || '').slice(0, 40) };
      });
      box.buttons = buttons.slice(0, 12);
      var exportPath = scope.querySelector('input[aria-label="CSV 路径"]') || scope.querySelector('input[placeholder]');
      box.exportInput = !!exportPath;
    }
    return 'bom-probe';
  })();
})();
