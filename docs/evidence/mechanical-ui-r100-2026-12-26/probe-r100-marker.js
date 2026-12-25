(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    box.results = [];
    for (var cmd of ['DETAILVIEW 60 0 10']) {
      try {
        box.results.push(cmd + ' => ' + JSON.stringify(await internals.invoke('cad_command', { command: cmd })).slice(0, 100));
      } catch (e) {
        box.results.push(cmd + ' => ERR ' + String(e).slice(0, 140));
      }
      await sleep(400);
    }
    var s = await internals.invoke('cad_status');
    box.entityCount = s.entityCount;
    box.error = s.error;
    return 'marker-probe';
  })();
})();
