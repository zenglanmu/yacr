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
    if (layoutTab) { layoutTab.click(); await sleep(500); }
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0] || tabs[0];
    if (drawingTab) { drawingTab.click(); await sleep(500); }
    var symbols = Array.from(document.querySelectorAll('button.ribbon-button')).filter(function (b) { return /工程图符号/.test(b.textContent); })[0];
    box.symbolsButton = !!symbols;
    if (symbols) { symbols.click(); await sleep(900); }
    var selects = Array.from(document.querySelectorAll('select'));
    box.selects = selects.map(function (s) {
      var label = s.closest('label') ? s.closest('label').textContent.trim().slice(0, 24) : '';
      return { label: label, options: Array.from(s.options).map(function (o) { return o.textContent.trim().slice(0, 20); }).slice(0, 12) };
    }).slice(0, 8);
    box.shapeOptions = selects.map(function (s) { return Array.from(s.options).map(function (o) { return o.textContent.trim(); }); }).filter(function (a) { return a.indexOf('圆形') >= 0 || a.indexOf('旗形') >= 0; });
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 160) : 'no error';
    return 'r237-symbols';
  })();
})();
