(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInputValue(input, value) {
    var setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value').set;
    setter.call(input, value);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1200);
    var internals = window.__TAURI_INTERNALS__;
    for (var i = 0; i < 20; i++) {
      await sleep(400);
      var s0 = await internals.invoke('cad_status');
      if (s0 && s0.documentLabel && s0.documentReady) { box.label = s0.documentLabel; break; }
    }
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return /Sheet|图纸/.test(t.textContent); })[0];
    if (layoutTab) { layoutTab.click(); await sleep(600); }
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0] || tabs[0];
    if (drawingTab) { drawingTab.click(); await sleep(600); }
    var ribbonButtons = Array.from(document.querySelectorAll('button.ribbon-button'));
    var palette = ribbonButtons.filter(function (b) { return /视图调色板/.test(b.textContent); })[0];
    box.paletteButton = !!palette;
    if (palette) { palette.click(); await sleep(900); }
    var fields = Array.from(document.querySelectorAll('.drawing-view-palette__scale'));
    box.fields = fields.map(function (f) {
      var input = f.querySelector('input');
      return { text: f.textContent.trim(), value: input ? input.value : null };
    });
    var rotationField = fields.filter(function (f) { return /旋转角度|Rotation angle/.test(f.textContent); })[0];
    var rotationInput = rotationField ? rotationField.querySelector('input') : null;
    if (rotationInput) {
      setInputValue(rotationInput, '90');
      await sleep(300);
    }
    box.rotationValueAfterEdit = rotationInput ? rotationInput.value : null;
    var frontTile = Array.from(document.querySelectorAll('.drawing-view-palette button')).filter(function (b) { return /^\s*前视\s*$/.test(b.textContent); })[0];
    box.frontTile = !!frontTile;
    if (frontTile) { frontTile.click(); await sleep(900); }
    var status = await internals.invoke('cad_status');
    box.statusKeys = status ? Object.keys(status).slice(0, 40) : [];
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    box.revision = status && status.revision != null ? status.revision : null;
    box.panelText = document.querySelector('.drawing-view-palette') ? document.querySelector('.drawing-view-palette').innerText.slice(0, 260) : null;
    return 'r245-viewpalette-rotate';
  })();
})();
