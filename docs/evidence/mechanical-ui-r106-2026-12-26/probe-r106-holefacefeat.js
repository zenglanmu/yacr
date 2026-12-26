(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '孔'; })[0];
    box.holeButton = !!btn;
    if (btn) btn.click();
    await sleep(800);
    function boxByText(text) {
      var labels = Array.from(document.querySelectorAll('.drawing-fields label'));
      var label = labels.filter(function (l) { return l.textContent.indexOf(text) >= 0; })[0];
      return label ? label.querySelector('input[type="checkbox"]') : null;
    }
    var face = boxByText('使用选中的面法向');
    box.faceBox = !!face;
    if (face) { face.click(); await sleep(500); }
    var cbore = boxByText('沉头孔（CBORE）');
    var csink = boxByText('锥形沉头（CSINK）');
    box.cboreDisabled = cbore ? cbore.disabled : null;
    box.csinkDisabled = csink ? csink.disabled : null;
    if (cbore) { cbore.click(); await sleep(500); }
    box.cboreChecked = cbore ? cbore.checked : null;
    box.alert = null;
    try {
      await internals.invoke('cad_command', { command: 'HOLE FACE 4 5 CBORE 8 2' });
    } catch (e) { box.alert = String(e).slice(0, 160); }
    await sleep(900);
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 180) : null;
    return 'holefacefeat-probe';
  })();
})();
