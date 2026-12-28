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
    if (layoutTab) { layoutTab.click(); await sleep(700); }
    var markupTab = Array.from(document.querySelectorAll('.ribbon-tab')).filter(function (t) { return /^Markup$|^标记$/.test((t.textContent || '').trim()); })[0];
    if (markupTab) { markupTab.click(); await sleep(800); }
    var symbols = Array.from(document.querySelectorAll('button')).filter(function (b) { return /工程图符号|Drawing symbols|Symbols/.test((b.textContent || '') + ' ' + (b.getAttribute('title') || '')); })[0];
    box.symbolsButton = !!symbols;
    if (symbols) { symbols.click(); await sleep(900); }
    var labels = Array.from(document.querySelectorAll('label')).filter(function (l) { return l.querySelector('input, select'); }).map(function (l) {
      var input = l.querySelector('input, select');
      return { text: (l.textContent || '').trim().slice(0, 40), type: input ? input.tagName + ':' + input.type : null, value: input ? input.value : null };
    });
    box.fields = labels.slice(0, 40);
    var sizeLabel = Array.from(document.querySelectorAll('label')).filter(function (l) { return /气泡大小|Balloon size/.test(l.textContent || ''); })[0];
    var sizeInput = sizeLabel ? sizeLabel.querySelector('input') : null;
    box.sizeInput = !!sizeInput;
    if (sizeInput) { setInputValue(sizeInput, 'TIGHT'); await sleep(400); box.sizeValue = sizeInput.value; }
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r277-symbols';
  })();
})();
