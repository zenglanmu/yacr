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
    var more = Array.from(document.querySelectorAll('button')).filter(function (b) {
      var s = (b.textContent || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('aria-label') || '');
      return /更多管理器|More/.test(s);
    })[0];
    if (more) { more.click(); await sleep(400); }
    var item = Array.from(document.querySelectorAll('[role="menuitemradio"], [role="menuitem"]')).filter(function (b) {
      return /图纸|Drawing|Sheets/.test(b.textContent || '') || /图纸|Drawing/.test((b.getAttribute('title') || '') + (b.getAttribute('aria-label') || ''));
    })[0];
    if (item) { item.click(); await sleep(900); }
    var panel = document.querySelector('.drawing-note');
    box.notePanel = !!panel;
    if (panel) {
      var labels = Array.from(panel.querySelectorAll('label')).map(function (l) {
        var input = l.querySelector('input');
        return { text: l.textContent.trim().slice(0, 40), type: input ? input.type : null, value: input ? input.value : null };
      });
      box.fields = labels;
      var angleLabel = Array.from(panel.querySelectorAll('label')).filter(function (l) { return /旋转角度|Rotation angle/.test(l.textContent); })[0];
      var angleInput = angleLabel ? angleLabel.querySelector('input') : null;
      if (angleInput) { setInputValue(angleInput, '30'); await sleep(300); }
      box.angleValue = angleInput ? angleInput.value : null;
      var addButton = Array.from(panel.querySelectorAll('button')).filter(function (b) { return /添加|Add/.test(b.textContent); })[0];
      box.addButton = !!addButton;
      if (addButton) { addButton.click(); await sleep(900); }
      box.panelText = panel.innerText.slice(0, 320);
      panel.scrollIntoView({ block: 'center' });
      await sleep(500);
    }
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r257-note-angle';
  })();
})();
