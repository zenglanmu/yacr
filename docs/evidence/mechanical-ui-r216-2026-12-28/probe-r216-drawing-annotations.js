(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    box.commands = [];
    async function run(command) {
      try {
        var answer = await internals.invoke('cad_command', { command: command });
        box.commands.push({ command: command, ok: true, answer: JSON.stringify(answer).slice(0, 120) });
      } catch (error) {
        box.commands.push({ command: command, ok: false, error: String(error).slice(0, 160) });
      }
      await sleep(150);
    }
    await run('MAKEDRAWING');
    await run('DRAWVIEW FRONT');
    await run('DRAWBOM');
    await run('BALLOON 60 215 1');
    await run('DATUMFEATURE 100 260 A');
    await run('GEOMTOL 75 245 Flatness 0.05');
    await run('SURFACEFINISH 130 230 Ra 3.2');
    await run('HOLECALLOUT 150 205 Ø10 H7');
    await run('DRAWNOTE 60 180 LEADER 95 205 Surface finish 3.2');
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 200) : 'no error';
    box.documentKind = status ? status.documentKind : null;
    box.entityCount = status ? status.entityCount : null;
    box.layouts = status && status.layouts ? JSON.stringify(status.layouts).slice(0, 240) : null;
    box.activeSpaceBefore = status && status.activeSpace ? JSON.stringify(status.activeSpace) : null;
    var layouts = status && status.layouts ? status.layouts : [];
    var paper = layouts.filter(function (l) { return l && l.id !== null && l.supported !== false; })[0];
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!layoutTab;
    if (layoutTab) { layoutTab.click(); await sleep(900); }
    var after = await internals.invoke('cad_status');
    box.activeSpaceAfter = after && after.activeSpace ? JSON.stringify(after.activeSpace) : null;
    box.errorAfter = after && after.error ? String(after.error).slice(0, 200) : 'no error';
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    box.tabs = tabs.map(function (t) { return t.textContent.trim(); }).slice(0, 8);
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0];
    if (drawingTab) { drawingTab.click(); await sleep(600); }
    var buttons = Array.from(document.querySelectorAll('button.ribbon-button'));
    box.buttons = buttons.map(function (b) { return b.textContent.trim().slice(0, 24); }).slice(0, 60);
    return 'r216-drawing-annotations';
  })();
})();
