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
    function checkboxByText(text) {
      var label = labels.filter(function (l) { return l.textContent.indexOf(text) >= 0; })[0];
      var cb = label ? label.querySelector('input[type="checkbox"]') : null;
      return cb ? { cb: cb, label: label } : null;
    }
    var point = checkboxByText('使用选中的草图点');
    var face = checkboxByText('使用选中的面法向');
    box.pointBox = !!point;
    box.faceBox = !!face;
    if (face) {
      face.cb.click();
      await sleep(500);
    }
    var scope = (face ? face.cb : document.body).closest('.drawing-fields') || document;
    var numInputs = Array.from(scope.querySelectorAll('input[type="number"]'));
    box.xyDisabled = numInputs.slice(0, 2).map(function (i) { return i.disabled; });
    var cbore = checkboxByText('沉头孔（CBORE）');
    var csink = checkboxByText('锥形沉头（CSINK）');
    box.cboreDisabled = cbore ? cbore.cb.disabled : null;
    box.csinkDisabled = csink ? csink.cb.disabled : null;
    box.faceHint = Array.from(scope.querySelectorAll('.concept-panel__hint')).map(function (p) { return p.textContent.trim(); }).filter(function (t) { return t.indexOf('面法向模式') >= 0; }).slice(0, 1);
    return 'holeface-probe';
  })();
})();
