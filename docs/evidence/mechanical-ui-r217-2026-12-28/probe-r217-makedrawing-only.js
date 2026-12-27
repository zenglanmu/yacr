(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var answer = await internals.invoke('cad_command', { command: 'MAKEDRAWING' });
    box.answer = JSON.stringify(answer).slice(0, 120);
    await sleep(700);
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    box.documentKind = status ? status.documentKind : null;
    box.entityCount = status ? status.entityCount : null;
    box.activeSpace = status && status.activeSpace ? JSON.stringify(status.activeSpace) : null;
    box.names = status && status.layouts ? JSON.stringify(status.layouts.map(function (l) { return { id: l.id, name: l.name, titleFields: l.titleFields }; })).slice(0, 400) : null;
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0];
    if (drawingTab) { drawingTab.click(); await sleep(600); }
    return 'r217-makedrawing-only';
  })();
})();
