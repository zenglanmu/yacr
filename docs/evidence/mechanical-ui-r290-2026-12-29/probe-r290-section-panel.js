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
    var sectionBtn = Array.from(document.querySelectorAll('button')).filter(function (b) { return /^剖面视图$|^Section View$/.test((b.textContent || '').trim()); })[0];
    box.sectionButton = !!sectionBtn;
    if (sectionBtn) { sectionBtn.click(); await sleep(900); }
    var labels = Array.from(document.querySelectorAll('label')).filter(function (l) { return l.querySelector('input, select'); }).map(function (l) {
      var input = l.querySelector('input, select');
      return { text: (l.textContent || '').trim().slice(0, 48), type: input.tagName + ':' + input.type, value: input.value };
    });
    box.fields = labels.slice(0, 40);
    var patternLabel = Array.from(document.querySelectorAll('label')).filter(function (l) { return /剖面线图案|Hatch pattern/.test(l.textContent || ''); })[0];
    var patternSelect = patternLabel ? patternLabel.querySelector('select') : null;
    box.patternSelect = !!patternSelect;
    if (patternSelect) {
      box.patternOptions = Array.from(patternSelect.querySelectorAll('option')).map(function (o) { return { value: o.value, text: o.textContent }; });
      var setter = Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype, 'value').set;
      setter.call(patternSelect, 'ANSI32');
      patternSelect.dispatchEvent(new Event('change', { bubbles: true }));
      await sleep(300);
      box.patternValue = patternSelect.value;
    }
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r290-section-panel';
  })();
})();
