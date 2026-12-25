(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function sheet(s) {
    return (s.layouts || []).filter(function (l) { return l.name === 'Sheet1'; })[0] || null;
  }
  return (async function () {
    await sleep(1300);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!tab;
    if (tab) { tab.click(); await sleep(800); }
    var s1 = await internals.invoke('cad_status');
    box.kind = s1.documentKind;
    var sh1 = sheet(s1);
    box.before = sh1 ? sh1.viewportCount : null;
    try {
      box.ack = JSON.stringify(await internals.invoke('cad_command', { command: 'DRAWVIEW FRONT SCALE 2' })).slice(0, 120);
    } catch (e) { box.err = String(e).slice(0, 200); }
    await sleep(800);
    var s2 = await internals.invoke('cad_status');
    var sh2 = sheet(s2);
    box.after = sh2 ? sh2.viewportCount : null;
    box.error = s2.error;
    return 'scale-probe';
  })();
})();
