(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '孔'; })[0];
    box.holeButton = !!btn;
    if (btn) btn.click();
    await sleep(800);
    var labels = Array.from(document.querySelectorAll('.drawing-fields label'));
    var usePointLabel = labels.filter(function (l) { return l.textContent.indexOf('使用选中的草图点') >= 0; })[0];
    box.usePointLabel = !!usePointLabel;
    var cb = usePointLabel ? usePointLabel.querySelector('input[type="checkbox"]') : null;
    box.checkbox = !!cb;
    if (cb) { cb.click(); await sleep(400); }
    var scope = cb ? cb.closest('.drawing-fields') : document;
    box.xyDisabled = Array.from(scope.querySelectorAll('input[type="number"]')).slice(0, 2).map(function (i) { return i.disabled; });
    box.pointHint = Array.from(scope.querySelectorAll('.concept-panel__hint')).map(function (p) { return p.textContent.trim(); }).filter(function (t) { return t.indexOf('点形式') >= 0; }).slice(0, 1);
    return 'holepoint-probe';
  })();
})();
