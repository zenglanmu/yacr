(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1200);
    var internals = window.__TAURI_INTERNALS__;
    for (var i = 0; i < 20; i++) {
      await sleep(400);
      var s0 = await internals.invoke('cad_status');
      box.label = s0 ? s0.documentLabel : null;
      box.kind = s0 ? s0.documentKind : null;
      if (s0 && s0.documentLabel) break;
    }
    box.commands = [];
    async function run(command) {
      var entry = { command: command };
      try { var a = await internals.invoke('cad_command', { command: command }); entry.answer = JSON.stringify(a).slice(0, 80); }
      catch (e) { entry.answerError = String(e).slice(0, 160); }
      await sleep(160);
      try { var s = await internals.invoke('cad_status'); entry.error = s && s.error ? String(s.error).slice(0, 220) : 'no error'; }
      catch (e2) { entry.statusError = String(e2).slice(0, 120); }
      box.commands.push(entry);
    }
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return /Sheet|图纸/.test(t.textContent); })[0];
    box.layoutTab = layoutTab ? layoutTab.textContent.trim() : null;
    if (layoutTab) { layoutTab.click(); await sleep(700); }
    await run('REVISION ADD First issue DATE 2026-12-28 APPROVED QA');
    await run('SHEETLISTEXPORT /tmp/r227-sheet.csv');
    await run('MATLISTEXPORT /tmp/r227-mat.csv');
    await run('REVISIONTABLEEXPORT /tmp/r227-rev.csv');
    await run('WELDCUTLISTEXPORT /tmp/r227-cut.csv');
    await run('BOMEXPORT /tmp/r227-bom.csv');
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var drawingTab = tabs.filter(function (t) { return /工程图|Drawing/.test(t.textContent); })[0] || tabs[0];
    if (drawingTab) { drawingTab.click(); await sleep(500); }
    var ribbonButtons = Array.from(document.querySelectorAll('button.ribbon-button'));
    box.ribbonButtons = ribbonButtons.map(function (b) { return b.textContent.trim().slice(0, 24); }).slice(0, 40);
    var tablesButton = ribbonButtons.filter(function (b) { return /焊件切割清单|工程图表格|图纸表格/.test(b.textContent); })[0];
    box.tablesButton = tablesButton ? tablesButton.textContent.trim().slice(0, 24) : null;
    if (tablesButton) { tablesButton.click(); await sleep(800); }
    var allButtons = Array.from(document.querySelectorAll('button'));
    box.panelButtons = allButtons.map(function (b) { return b.textContent.trim().slice(0, 30); }).filter(function (t) { return /导出|CSV|材料清单|图纸清单|修订表|切割清单/.test(t); }).slice(0, 20);
    var status = await internals.invoke('cad_status');
    box.error = status && status.error ? String(status.error).slice(0, 160) : 'no error';
    box.activeSpace = status && status.activeSpace ? JSON.stringify(status.activeSpace) : null;
    box.documentKind = status ? status.documentKind : null;
    return 'r227-table-exports';
  })();
})();
