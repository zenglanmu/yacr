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
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    box.tabs = tabs.map(function (t) { return (t.textContent || '').trim().slice(0, 24); });
    function rowTexts() {
      return Array.from(document.querySelectorAll('.ribbon-button, button[data-command], .ribbon-item')).map(function (b) {
        return ((b.textContent || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('aria-label') || '')).trim().slice(0, 48);
      }).filter(Boolean).slice(0, 80);
    }
    var markupTab = tabs.filter(function (t) { return /^Markup$|^标记$/.test((t.textContent || '').trim()); })[0];
    box.markupTab = !!markupTab;
    if (markupTab) { markupTab.click(); await sleep(700); box.markupRows = rowTexts(); }
    var layoutTab2 = Array.from(document.querySelectorAll('.ribbon-tab')).filter(function (t) { return /^Layout$|^布局$/.test((t.textContent || '').trim()); })[0];
    box.layoutTab = !!layoutTab2;
    if (layoutTab2) { layoutTab2.click(); await sleep(700); box.layoutRows = rowTexts(); }
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r270-ribbon-tabs';
  })();
})();
