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
    var markupTab = Array.from(document.querySelectorAll('.ribbon-tab')).filter(function (t) { return /^Markup$|^标记$/.test((t.textContent || '').trim()); })[0];
    if (markupTab) { markupTab.click(); await sleep(700); }
    var balloonBtn = Array.from(document.querySelectorAll('button')).filter(function (b) { return /^零件序号$|^Balloon$/.test((b.textContent || '').trim()); })[0];
    box.balloonButton = !!balloonBtn;
    if (balloonBtn) { balloonBtn.click(); await sleep(900); }
    var sections = Array.from(document.querySelectorAll('.drawing-symbols__tool'));
    box.sections = sections.map(function (s) { return { tool: s.getAttribute('data-symbol-tool'), hidden: s.hidden }; });
    var visibleLabels = Array.from(document.querySelectorAll('.drawing-symbols__tool:not([hidden]) label')).map(function (l) { return (l.textContent || '').trim().slice(0, 40); });
    box.visibleLabels = visibleLabels;
    var allLabels = Array.from(document.querySelectorAll('label')).map(function (l) { return (l.textContent || '').trim().slice(0, 40); });
    box.hasDatumControl = allLabels.some(function (t) { return /基准字母/.test(t); });
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r284-balloon-tool';
  })();
})();
