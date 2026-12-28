(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInputValue(input, value) {
    var proto = input.tagName === 'SELECT' ? window.HTMLSelectElement.prototype : (input.type === 'checkbox' ? window.HTMLInputElement.prototype : window.HTMLInputElement.prototype);
    var setter = Object.getOwnPropertyDescriptor(proto, 'value').set;
    setter.call(input, value);
    input.dispatchEvent(new Event('input', { bubbles: true }));
    if (input.tagName === 'SELECT') input.dispatchEvent(new Event('change', { bubbles: true }));
    else input.dispatchEvent(new Event('change', { bubbles: true }));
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
    box.markupTab = !!markupTab;
    if (markupTab) { markupTab.click(); await sleep(700); }
    var noteBtn = Array.from(document.querySelectorAll('button')).filter(function (b) { return /图纸注释|Note/.test((b.textContent || '') + ' ' + (b.getAttribute('title') || '')); })[0];
    box.noteButton = !!noteBtn;
    if (noteBtn) { noteBtn.click(); await sleep(900); }
    var labels = Array.from(document.querySelectorAll('label')).filter(function (l) { return l.querySelector('input, select'); }).map(function (l) {
      var input = l.querySelector('input, select');
      return { text: (l.textContent || '').trim().slice(0, 48), type: input.tagName + ':' + input.type, value: input.value };
    });
    box.fields = labels.slice(0, 30);
    var noteRoot = document.querySelector('.drawing-note');
    box.notePanel = !!noteRoot;
    if (noteRoot) {
      var justify = Array.from(noteRoot.querySelectorAll('select')).filter(function (s) { return /JUSTIFY|左|Left/.test(s.textContent || ''); })[0];
      if (justify) { setInputValue(justify, 'center'); }
      var pad = Array.from(noteRoot.querySelectorAll('input')).filter(function (inp) {
        var l = inp.closest('label');
        return l && /内边距|Padding/.test(l.textContent || '');
      })[0];
      if (pad) { setInputValue(pad, '2.5'); }
      var shape = Array.from(noteRoot.querySelectorAll('select')).filter(function (s) { return /边框样式|Border style/.test((s.closest('label') || {}).textContent || ''); })[0];
      if (shape) { setInputValue(shape, 'circle'); }
      await sleep(400);
      var border = Array.from(noteRoot.querySelectorAll('input[type=checkbox]'))[0];
      box.borderChecked = border ? border.checked : null;
      box.justifyValue = justify ? justify.value : null;
      box.paddingValue = pad ? pad.value : null;
      box.shapeValue = shape ? shape.value : null;
    }
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r281-note';
  })();
})();
