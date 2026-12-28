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
    var holeBtn = Array.from(document.querySelectorAll('button')).filter(function (b) { return /^孔$|^Hole$/.test((b.textContent || '').trim()) || /draw\.kind\.hole/.test(b.getAttribute('title') || ''); })[0];
    box.holeButton = !!holeBtn;
    if (holeBtn) { holeBtn.click(); await sleep(900); }
    var panel = document.querySelector('.hole-panel') || Array.from(document.querySelectorAll('div')).filter(function (d) { return /孔类型|Hole type/.test(d.textContent || '') && d.querySelector('select'); })[0];
    box.panel = !!panel;
    var selects = Array.from(document.querySelectorAll('select')).map(function (s) { return s; });
    var threadSelect = selects.filter(function (s) { return /M10|M12|G1\/2|NPT1\/2|螺纹|Thread/.test(s.textContent || ''); })[0];
    box.threadSelect = !!threadSelect;
    if (threadSelect) {
      box.optgroups = Array.from(threadSelect.querySelectorAll('optgroup')).map(function (g) { return { label: g.label, options: g.querySelectorAll('option').length }; });
      box.optionCount = threadSelect.querySelectorAll('option').length;
      box.selected = threadSelect.value;
    }
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'r282-hole';
  })();
})();
