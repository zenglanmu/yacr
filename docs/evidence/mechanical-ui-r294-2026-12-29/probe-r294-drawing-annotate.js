(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1200);
    var internals = window.__TAURI_INTERNALS__;
    for (var i = 0; i < 20; i++) {
      await sleep(400);
      var s0 = await internals.invoke('cad_status');
      if (s0 && s0.documentLabel && s0.documentReady) { box.label = s0.documentLabel; break; }
    }
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return /Sheet|图纸/.test(t.textContent || ''); })[0];
    if (layoutTab) { layoutTab.click(); await sleep(700); }
    var drawingTab = Array.from(document.querySelectorAll('.ribbon-tab')).filter(function (t) { return /^Drawing$|^工程图$/.test((t.textContent || '').trim()); })[0];
    if (drawingTab) { drawingTab.click(); await sleep(800); }
    var buttons = Array.from(document.querySelectorAll('button')).map(function (b) { return (b.textContent || '').trim(); }).filter(function (t) { return t.length > 0 && t.length < 20; });
    box.buttons = buttons.slice(0, 80);
    box.hasNote = buttons.some(function (t) { return t === '图纸注释' || t === 'Note'; });
    box.hasBalloon = buttons.some(function (t) { return t === '零件序号' || t === 'Balloon'; });
    box.hasDatum = buttons.some(function (t) { return /基准要素|Datum Feature/.test(t); });
    box.hasGeomTol = buttons.some(function (t) { return /几何公差|Geometric Tolerance/.test(t); });
    box.hasSurface = buttons.some(function (t) { return /表面粗糙度|Surface Finish/.test(t); });
    box.hasHole = buttons.some(function (t) { return /孔标注|Hole Callout/.test(t); });
    box.hasWeld = buttons.some(function (t) { return /焊接符号|Weld Symbol/.test(t); });
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r294-drawing-annotate';
  })();
})();
