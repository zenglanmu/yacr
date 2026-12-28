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
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return /Sheet|图纸/.test(t.textContent); })[0];
    if (layoutTab) { layoutTab.click(); await sleep(700); }
    var drawingTab = Array.from(document.querySelectorAll('.ribbon-tab')).filter(function (t) { return /^Drawing$|^工程图$/.test((t.textContent || '').trim()); })[0];
    if (drawingTab) { drawingTab.click(); await sleep(700); }
    var detailBtn = Array.from(document.querySelectorAll('button')).filter(function (b) { return /^局部视图$|^Detail View$/.test((b.textContent || '').trim()); })[0];
    box.detailButton = !!detailBtn;
    if (detailBtn) { detailBtn.click(); await sleep(900); }
    var labels = Array.from(document.querySelectorAll('label')).filter(function (l) { return l.querySelector('input, select'); }).map(function (l) {
      var input = l.querySelector('input, select');
      return { text: (l.textContent || '').trim().slice(0, 48), type: input.tagName + ':' + input.type, value: input.value };
    });
    box.fields = labels.slice(0, 40);
    var selects = Array.from(document.querySelectorAll('select')).map(function (s) { return Array.from(s.options).map(function (o) { return o.value + ':' + o.textContent; }); });
    box.selects = selects.slice(0, 6);
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r291-detail-panel';
  })();
})();
