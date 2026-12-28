(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1200);
    var internals = window.__TAURI_INTERNALS__;
    for (var i = 0; i < 20; i++) {
      await sleep(400);
      var s0 = await internals.invoke('cad_status');
      if (s0 && s0.documentLabel) { box.label = s0.documentLabel; break; }
    }
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return /Sheet|图纸/.test(t.textContent); })[0];
    if (layoutTab) { layoutTab.click(); await sleep(600); }
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0] || tabs[0];
    if (drawingTab) { drawingTab.click(); await sleep(600); }
    var ribbonButtons = Array.from(document.querySelectorAll('button.ribbon-button'));
    box.ribbon = ribbonButtons.map(function (b) { return b.textContent.trim().slice(0, 20); });
    var palette = ribbonButtons.filter(function (b) { return /视图调色板/.test(b.textContent); })[0];
    box.paletteButton = !!palette;
    if (palette) { palette.click(); await sleep(900); }
    var allButtons = Array.from(document.querySelectorAll('button'));
    box.panelButtons = allButtons.map(function (b) { return b.textContent.trim().slice(0, 24); }).filter(function (t) { return /等轴测|二轴测|三轴测|前视|后视|左视|右视|俯视|仰视|标准视图|视图调色板|导入/.test(t); }).slice(0, 30);
    var status = await internals.invoke('cad_status');
    box.activeSpace = status && status.activeSpace ? JSON.stringify(status.activeSpace) : null;
    box.error = status && status.error ? String(status.error).slice(0, 160) : 'no error';
    return 'r237-viewpalette';
  })();
})();
