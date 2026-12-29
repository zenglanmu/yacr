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
    var stackBtn = Array.from(document.querySelectorAll('button')).filter(function (b) { return /^成组序号$|^Stacked Balloons$/.test((b.textContent || '').trim()); })[0];
    box.stackButton = !!stackBtn;
    if (stackBtn) { stackBtn.click(); await sleep(900); }
    box.sections = Array.from(document.querySelectorAll('[data-symbol-tool]')).map(function (s) {
      var style = window.getComputedStyle(s);
      return { tool: s.getAttribute('data-symbol-tool'), display: style.display, hidden: s.hidden };
    });
    var visibleInputs = Array.from(document.querySelectorAll('input, select, button')).filter(function (el) {
      var r = el.getBoundingClientRect();
      return r.width > 0 && r.height > 0 && !el.disabled;
    }).map(function (el) {
      var label = (el.closest('label') && el.closest('label').textContent) || el.getAttribute('aria-label') || el.getAttribute('title') || '';
      return { tag: el.tagName.toLowerCase(), text: (label || el.textContent || '').trim().slice(0, 60), value: el.value === undefined ? '' : String(el.value) };
    });
    box.visibleInputs = visibleInputs.slice(0, 80);
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r305-balloon-stack';
  })();
})();
