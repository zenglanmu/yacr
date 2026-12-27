(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    box.commands = [];
    async function run(command) {
      try { var a = await internals.invoke('cad_command', { command: command }); box.commands.push({ command: command, ok: true, answer: JSON.stringify(a).slice(0, 80) }); }
      catch (e) { box.commands.push({ command: command, ok: false, error: String(e).slice(0, 120) }); }
      await sleep(200);
    }
    await run('MAKEDRAWING');
    await run('BALLOON 60 215 1');
    await run('DATUMFEATURE 100 260 A');
    await run('GEOMTOL 75 245 Flatness 0.05');
    await run('SURFACEFINISH 130 230 Ra 3.2');
    await run('HOLECALLOUT 150 205 Ø10 H7');
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 160) : 'no error';
    box.entityCount = status ? status.entityCount : null;
    box.activeSpace = status && status.activeSpace ? JSON.stringify(status.activeSpace) : null;
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0];
    if (drawingTab) { drawingTab.click(); await sleep(500); }
    return 'r217-isolate';
  })();
})();
