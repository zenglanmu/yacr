(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    box.commands = [];
    async function run(command) {
      try { var a = await internals.invoke('cad_command', { command: command }); box.commands.push({ command: command, ok: true, answer: JSON.stringify(a).slice(0, 80) }); }
      catch (e) { box.commands.push({ command: command, ok: false, error: String(e).slice(0, 160) }); }
      await sleep(200);
      var s = await internals.invoke('cad_status');
      if (s && s.error) { box.commands[box.commands.length - 1].statusError = String(s.error).slice(0, 160); }
    }
    await run('MAKEDRAWING');
    await run('DRAWVIEW FRONT');
    await run('BALLOON 1 60 150');
    await run('DATUMFEATURE A 100 175');
    await run('GEOMTOL 75 125 Flatness 0.05');
    await run('SURFACEFINISH 140 160 Ra 3.2');
    await run('HOLECALLOUT 150 100 Ø10 H7');
    await run('DRAWNOTE 60 70 LEADER 150 135 Surface finish 3.2');
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 160) : 'no error';
    box.entityCount = status ? status.entityCount : null;
    box.activeSpace = status && status.activeSpace ? JSON.stringify(status.activeSpace) : null;
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0];
    if (drawingTab) { drawingTab.click(); await sleep(500); }
    return 'r219-inside-corrected';
  })();
})();
